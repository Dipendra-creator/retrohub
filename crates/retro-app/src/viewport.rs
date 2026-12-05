//! The game picture: a custom GPUI element that paints the newest emulator
//! frame with the chosen scaling mode.
//!
//! Frames arrive from the emulator thread as BGRA [`VideoFrame`]s (already
//! pre-scaled / CRT-filtered for the on-screen size). Each one becomes a GPUI
//! [`RenderImage`] uploaded to the sprite atlas. Replaced images are dropped
//! from the atlas a few frames later, once the GPU is surely done with them.

use gpui_kit::*;
use retro_common::config::ScaleMode;
use retro_core::SessionStats;
use retro_video::VideoFrame;
use smallvec::SmallVec;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// Frames to wait before evicting a replaced image from the atlas.
const DROP_DELAY: u32 = 3;

#[derive(Default)]
pub struct ViewportState {
    pub image: Option<Arc<RenderImage>>,
    /// Unscaled core resolution of `image`.
    pub source: (u32, u32),
    pub aspect: f32,
    pub seq: u64,
    retired: VecDeque<(Arc<RenderImage>, u32)>,
    pub stats: Option<Arc<SessionStats>>,
    pub scale: ScaleMode,
    /// Last on-screen rectangle (logical pixels), for overlays.
    pub rect: Option<Bounds<Pixels>>,
}

impl ViewportState {
    /// Replace the displayed frame.
    pub fn set_frame(&mut self, frame: VideoFrame) {
        if frame.is_empty() {
            return;
        }
        let (w, h) = (frame.width, frame.height);
        self.source = frame.source_size();
        self.aspect = if frame.aspect > 0.0 { frame.aspect } else { w as f32 / h as f32 };
        self.seq = frame.seq;
        // GPUI's RenderImage stores BGRA, which is exactly what we have.
        let Some(buf) = image::RgbaImage::from_raw(w, h, frame.data) else {
            return;
        };
        let img = Arc::new(RenderImage::new(SmallVec::from_elem(image::Frame::new(buf), 1)));
        if let Some(old) = self.image.replace(img) {
            self.retired.push_back((old, 0));
        }
    }

    /// Forget the picture (game stopped). Images are released on the next paint.
    pub fn clear(&mut self) {
        if let Some(old) = self.image.take() {
            self.retired.push_back((old, 0));
        }
        self.stats = None;
        self.rect = None;
        self.seq = 0;
    }

    /// Release atlas space for images that were retired long enough ago.
    pub fn collect(&mut self, window: &mut Window) {
        for entry in self.retired.iter_mut() {
            entry.1 += 1;
        }
        while let Some((_, age)) = self.retired.front() {
            if *age < DROP_DELAY {
                break;
            }
            let (img, _) = self.retired.pop_front().expect("front exists");
            let _ = window.drop_image(img);
        }
    }
}

/// Where the picture goes inside `bounds` (logical pixels).
pub fn fit_rect(
    bounds: Bounds<Pixels>,
    source: (u32, u32),
    aspect: f32,
    mode: ScaleMode,
    scale_factor: f32,
) -> Bounds<Pixels> {
    let bw = f32::from(bounds.size.width);
    let bh = f32::from(bounds.size.height);
    if bw <= 0.0 || bh <= 0.0 || source.0 == 0 || source.1 == 0 {
        return bounds;
    }
    let aspect = if aspect > 0.0 { aspect } else { source.0 as f32 / source.1 as f32 };
    let (w, h) = match mode {
        ScaleMode::Stretch => (bw, bh),
        ScaleMode::Aspect => fit_aspect(bw, bh, aspect),
        ScaleMode::Integer => {
            // Whole-number multiple of the core's height, in device pixels,
            // with the width following the display aspect.
            let dev_h = bh * scale_factor;
            let dev_w = bw * scale_factor;
            let sh = source.1 as f32;
            let k = (dev_h / sh).min(dev_w / (sh * aspect)).floor();
            if k >= 1.0 {
                let h = k * sh / scale_factor;
                (h * aspect, h)
            } else {
                fit_aspect(bw, bh, aspect)
            }
        }
    };
    let x = f32::from(bounds.origin.x) + ((bw - w) / 2.0).round();
    let y = f32::from(bounds.origin.y) + ((bh - h) / 2.0).round();
    Bounds::new(point(px(x), px(y)), size(px(w.round()), px(h.round())))
}

fn fit_aspect(bw: f32, bh: f32, aspect: f32) -> (f32, f32) {
    if bw / bh > aspect {
        (bh * aspect, bh)
    } else {
        (bw, bw / aspect)
    }
}

/// The element. Cheap to create every frame; all state lives in [`ViewportState`].
pub struct GameViewport {
    state: Rc<RefCell<ViewportState>>,
}

pub fn game_viewport(state: Rc<RefCell<ViewportState>>) -> GameViewport {
    GameViewport { state }
}

impl IntoElement for GameViewport {
    type Element = Self;
    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for GameViewport {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        style.flex_grow = 1.0;
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _rl: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _rl: &mut (),
        _pp: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        window.paint_quad(fill(bounds, rgb(0x000000)));
        let mut st = self.state.borrow_mut();
        st.collect(window);
        let scale_factor = window.scale_factor();
        let Some(img) = st.image.clone() else {
            st.rect = None;
            return;
        };
        let rect = fit_rect(bounds, st.source, st.aspect, st.scale, scale_factor);
        st.rect = Some(rect);
        if let Some(stats) = &st.stats {
            // Tell the emulator thread how big to pre-scale (device pixels).
            let w = (f32::from(rect.size.width) * scale_factor).round().max(1.0) as u32;
            let h = (f32::from(rect.size.height) * scale_factor).round().max(1.0) as u32;
            stats.target_w.store(w, Ordering::Relaxed);
            stats.target_h.store(h, Ordering::Relaxed);
        }
        if let Err(e) = window.paint_image(rect, rect, Corners::default(), img, 0, false) {
            log::warn!("paint_image failed: {e:#}");
        }
    }
}

#[cfg(test)]
mod tests {
    // Not `use super::*`: gpui's glob exports its own `test` attribute macro,
    // which would shadow the standard one.
    use super::fit_rect;
    use gpui_kit::{point, px, size, Bounds, Pixels};
    use retro_common::config::ScaleMode;

    fn b(w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(0.)), size(px(w), px(h)))
    }

    #[test]
    fn aspect_fit_letterboxes() {
        let r = fit_rect(b(1280., 720.), (256, 224), 4.0 / 3.0, ScaleMode::Aspect, 1.0);
        assert_eq!(f32::from(r.size.height), 720.);
        assert_eq!(f32::from(r.size.width), 960.);
        assert_eq!(f32::from(r.origin.x), 160.);
    }

    #[test]
    fn integer_scale_is_whole_multiple() {
        let r = fit_rect(b(1280., 720.), (256, 224), 4.0 / 3.0, ScaleMode::Integer, 2.0);
        // 1440 device px tall / 224 = 6.4 → 6x = 1344 device px = 672 logical.
        assert_eq!(f32::from(r.size.height), 672.);
    }

    #[test]
    fn stretch_fills() {
        let r = fit_rect(b(800., 600.), (160, 144), 10.0 / 9.0, ScaleMode::Stretch, 1.0);
        assert_eq!(r, b(800., 600.));
    }
}
