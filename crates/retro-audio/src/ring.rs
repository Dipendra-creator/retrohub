//! Lock-free single-producer / single-consumer ring buffer of `f32` samples.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

struct Ring {
    buf: Box<[UnsafeCell<f32>]>,
    mask: usize,
    /// Total samples written (monotonic, wraps via mask).
    head: AtomicUsize,
    /// Total samples read.
    tail: AtomicUsize,
    /// Producer asks the consumer to drop everything.
    clear: AtomicBool,
}

// SAFETY: the producer only writes slots in [head, tail + cap) and the
// consumer only reads slots in [tail, head); the atomics publish the indices
// with acquire/release ordering, so no slot is accessed concurrently.
unsafe impl Sync for Ring {}
unsafe impl Send for Ring {}

pub struct Producer {
    ring: Arc<Ring>,
}

pub struct Consumer {
    ring: Arc<Ring>,
}

/// Create a ring with room for `capacity` samples (rounded up to a power of two).
pub fn ring_buffer(capacity: usize) -> (Producer, Consumer) {
    let cap = capacity.max(2).next_power_of_two();
    let buf: Vec<UnsafeCell<f32>> = (0..cap).map(|_| UnsafeCell::new(0.0)).collect();
    let ring = Arc::new(Ring {
        buf: buf.into_boxed_slice(),
        mask: cap - 1,
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
        clear: AtomicBool::new(false),
    });
    (Producer { ring: ring.clone() }, Consumer { ring })
}

impl Producer {
    /// Samples currently queued.
    pub fn len(&self) -> usize {
        let h = self.ring.head.load(Ordering::Acquire);
        let t = self.ring.tail.load(Ordering::Acquire);
        h.wrapping_sub(t)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn capacity(&self) -> usize {
        self.ring.mask + 1
    }

    /// Write as many samples as fit; returns the number written.
    pub fn push(&mut self, data: &[f32]) -> usize {
        let r = &*self.ring;
        let h = r.head.load(Ordering::Relaxed);
        let t = r.tail.load(Ordering::Acquire);
        let free = (r.mask + 1) - h.wrapping_sub(t);
        let n = data.len().min(free);
        for (i, &s) in data[..n].iter().enumerate() {
            // SAFETY: slot is in the free region owned by the producer.
            unsafe { *r.buf[(h.wrapping_add(i)) & r.mask].get() = s };
        }
        r.head.store(h.wrapping_add(n), Ordering::Release);
        n
    }

    /// Ask the consumer to discard queued audio at its next callback.
    pub fn request_clear(&mut self) {
        self.ring.clear.store(true, Ordering::Release);
    }
}

impl Consumer {
    /// Read up to `out.len()` samples; returns the number read.
    pub fn pop(&mut self, out: &mut [f32]) -> usize {
        let r = &*self.ring;
        let h = r.head.load(Ordering::Acquire);
        let mut t = r.tail.load(Ordering::Relaxed);
        if r.clear.swap(false, Ordering::AcqRel) {
            t = h;
            r.tail.store(t, Ordering::Release);
        }
        let avail = h.wrapping_sub(t);
        let n = out.len().min(avail);
        for (i, o) in out[..n].iter_mut().enumerate() {
            // SAFETY: slot is in the filled region owned by the consumer.
            *o = unsafe { *r.buf[(t.wrapping_add(i)) & r.mask].get() };
        }
        r.tail.store(t.wrapping_add(n), Ordering::Release);
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifo_order_and_wrap() {
        let (mut p, mut c) = ring_buffer(8);
        assert_eq!(p.push(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]), 6);
        let mut out = [0.0; 4];
        assert_eq!(c.pop(&mut out), 4);
        assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(p.push(&[7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0]), 6);
        let mut out = [0.0; 8];
        assert_eq!(c.pop(&mut out), 8);
        assert_eq!(out, [5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
    }

    #[test]
    fn threaded() {
        let (mut p, mut c) = ring_buffer(1024);
        let t = std::thread::spawn(move || {
            let mut next = 0.0f32;
            let mut buf = [0.0; 64];
            while next < 10_000.0 {
                let n = c.pop(&mut buf);
                for &v in &buf[..n] {
                    assert_eq!(v, next);
                    next += 1.0;
                }
            }
        });
        let mut v = 0.0f32;
        while v < 10_000.0 {
            let chunk: Vec<f32> = (0..50).map(|i| v + i as f32).filter(|x| *x < 10_000.0).collect();
            let mut off = 0;
            while off < chunk.len() {
                off += p.push(&chunk[off..]);
            }
            v += chunk.len() as f32;
        }
        t.join().unwrap();
    }
}
