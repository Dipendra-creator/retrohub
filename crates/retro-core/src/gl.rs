//! OpenGL bridge for hardware-rendered cores (`RETRO_ENVIRONMENT_SET_HW_RENDER`).
//!
//! macOS still ships OpenGL (4.1 core / 2.1 legacy) through CGL. RetroHub
//! creates an offscreen CGL context on the emulator thread, gives the core a
//! framebuffer object to render into, and after every `retro_run` reads the
//! frame back (`glReadPixels` in BGRA, the native fast path) so it can travel
//! through the same Metal presentation path as software frames.

use libloading::Library;
use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

type GLenum = u32;
type GLuint = u32;
type GLint = i32;
type GLsizei = i32;

const GL_FRAMEBUFFER: GLenum = 0x8D40;
const GL_READ_FRAMEBUFFER: GLenum = 0x8CA8;
const GL_RENDERBUFFER: GLenum = 0x8D41;
const GL_COLOR_ATTACHMENT0: GLenum = 0x8CE0;
const GL_DEPTH_ATTACHMENT: GLenum = 0x8D00;
const GL_DEPTH_STENCIL_ATTACHMENT: GLenum = 0x821A;
const GL_DEPTH24_STENCIL8: GLenum = 0x88F0;
const GL_DEPTH_COMPONENT24: GLenum = 0x81A6;
const GL_TEXTURE_2D: GLenum = 0x0DE1;
const GL_RGBA: GLenum = 0x1908;
const GL_RGBA8: GLenum = 0x8058;
const GL_READ_FRAMEBUFFER_BINDING: GLenum = 0x8CAA;
const GL_PIXEL_PACK_BUFFER_BINDING: GLenum = 0x88ED;
const GL_BGRA: GLenum = 0x80E1;
const GL_UNSIGNED_BYTE: GLenum = 0x1401;
const GL_UNSIGNED_INT_8_8_8_8_REV: GLenum = 0x8367;
const GL_FRAMEBUFFER_COMPLETE: GLenum = 0x8CD5;
const GL_TEXTURE_MIN_FILTER: GLenum = 0x2801;
const GL_TEXTURE_MAG_FILTER: GLenum = 0x2800;
const GL_NEAREST: GLint = 0x2600;
const GL_PIXEL_PACK_BUFFER: GLenum = 0x88EB;
const GL_PACK_ALIGNMENT: GLenum = 0x0D05;
const GL_PACK_ROW_LENGTH: GLenum = 0x0D02;
const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
const GL_DEPTH_BUFFER_BIT: u32 = 0x0100;
const GL_STENCIL_BUFFER_BIT: u32 = 0x0400;

// CGL
type CGLPixelFormatObj = *mut c_void;
type CGLContextObj = *mut c_void;
const K_CGLPFA_ACCELERATED: u32 = 73;
const K_CGLPFA_OPENGL_PROFILE: u32 = 99;
const K_CGLPFA_COLOR_SIZE: u32 = 8;
const K_CGLPFA_ALPHA_SIZE: u32 = 11;
const K_CGLPFA_DEPTH_SIZE: u32 = 12;
const K_CGLPFA_STENCIL_SIZE: u32 = 13;
const K_CGLPFA_ALLOW_OFFLINE_RENDERERS: u32 = 96;
const K_CGLOGLP_VERSION_LEGACY: u32 = 0x1000;
const K_CGLOGLP_VERSION_3_2_CORE: u32 = 0x3200;

const GL_FRAMEWORK: &str = "/System/Library/Frameworks/OpenGL.framework/OpenGL";

/// The framework handle, shared by `get_proc_address`.
fn gl_lib() -> Option<&'static Library> {
    static LIB: OnceLock<Option<Library>> = OnceLock::new();
    LIB.get_or_init(|| {
        // SAFETY: loading a system framework with no initialisers of concern.
        match unsafe { Library::new(GL_FRAMEWORK) } {
            Ok(l) => Some(l),
            Err(e) => {
                log::error!("OpenGL framework unavailable: {e}");
                None
            }
        }
    })
    .as_ref()
}

/// Resolve a GL entry point for the core (`retro_hw_get_proc_address_t`).
///
/// # Safety
/// `sym` must be null or a valid NUL-terminated symbol name.
pub unsafe extern "C" fn get_proc_address(sym: *const c_char) -> Option<unsafe extern "C" fn()> {
    if sym.is_null() {
        return None;
    }
    let lib = gl_lib()?;
    let name = CStr::from_ptr(sym).to_bytes_with_nul();
    let found = lib.get::<unsafe extern "C" fn()>(name).ok().map(|s| *s);
    if found.is_none() {
        log::debug!("GL symbol not available: {}", CStr::from_ptr(sym).to_string_lossy());
    }
    if trace_enabled() {
        if let Some(real) = found {
            extern "C" {
                fn retrohub_gltrace_wrap(
                    name: *const c_char,
                    real: *mut c_void,
                    getiv: *mut c_void,
                    geterr: *mut c_void,
                ) -> *mut c_void;
            }
            let getiv = lib.get::<unsafe extern "C" fn()>(b"glGetIntegerv\0").ok().map(|s| *s as *mut c_void);
            let geterr = lib.get::<unsafe extern "C" fn()>(b"glGetError\0").ok().map(|s| *s as *mut c_void);
            let w = retrohub_gltrace_wrap(
                sym,
                real as *mut c_void,
                getiv.unwrap_or(std::ptr::null_mut()),
                geterr.unwrap_or(std::ptr::null_mut()),
            );
            return Some(std::mem::transmute::<*mut c_void, unsafe extern "C" fn()>(w));
        }
    }
    found
}

/// `RETROHUB_GL_DEBUG=1` logs GL state for every hardware frame.
pub fn debug_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RETROHUB_GL_DEBUG").is_some())
}

/// `RETROHUB_GL_TRACE=1` wraps a few GL entry points handed to the core and
/// logs their calls to stderr.
fn trace_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RETROHUB_GL_TRACE").is_some())
}

/// FBO the core should render into (`retro_hw_get_current_framebuffer_t`).
static CURRENT_FBO: AtomicUsize = AtomicUsize::new(0);

/// `retro_hw_get_current_framebuffer_t`.
///
/// # Safety
/// Always safe to call; `unsafe` only to match the libretro callback type.
pub unsafe extern "C" fn get_current_framebuffer() -> usize {
    CURRENT_FBO.load(Ordering::Relaxed)
}

macro_rules! gl_fns {
    ($($name:ident : fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case)]
        struct GlFns { $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }
        impl GlFns {
            fn load(lib: &Library) -> Result<Self, String> {
                // SAFETY: the signatures match the OpenGL specification.
                unsafe {
                    Ok(Self { $($name: *lib.get(concat!(stringify!($name), "\0").as_bytes()).map_err(|e| format!("{}: {e}", stringify!($name)))?,)* })
                }
            }
        }
    };
}

gl_fns! {
    glGenFramebuffers: fn(GLsizei, *mut GLuint);
    glDeleteFramebuffers: fn(GLsizei, *const GLuint);
    glBindFramebuffer: fn(GLenum, GLuint);
    glFramebufferTexture2D: fn(GLenum, GLenum, GLenum, GLuint, GLint);
    glFramebufferRenderbuffer: fn(GLenum, GLenum, GLenum, GLuint);
    glCheckFramebufferStatus: fn(GLenum) -> GLenum;
    glGenRenderbuffers: fn(GLsizei, *mut GLuint);
    glDeleteRenderbuffers: fn(GLsizei, *const GLuint);
    glBindRenderbuffer: fn(GLenum, GLuint);
    glRenderbufferStorage: fn(GLenum, GLenum, GLsizei, GLsizei);
    glGenTextures: fn(GLsizei, *mut GLuint);
    glDeleteTextures: fn(GLsizei, *const GLuint);
    glBindTexture: fn(GLenum, GLuint);
    glTexImage2D: fn(GLenum, GLint, GLint, GLsizei, GLsizei, GLint, GLenum, GLenum, *const c_void);
    glTexParameteri: fn(GLenum, GLenum, GLint);
    glReadPixels: fn(GLint, GLint, GLsizei, GLsizei, GLenum, GLenum, *mut c_void);
    glBindBuffer: fn(GLenum, GLuint);
    glPixelStorei: fn(GLenum, GLint);
    glViewport: fn(GLint, GLint, GLsizei, GLsizei);
    glClearColor: fn(f32, f32, f32, f32);
    glClear: fn(u32);
    glGetError: fn() -> GLenum;
    glGetIntegerv: fn(GLenum, *mut GLint);
    glGetString: fn(GLenum) -> *const u8;
}

#[allow(non_snake_case)]
struct CglFns {
    CGLChoosePixelFormat: unsafe extern "C" fn(*const u32, *mut CGLPixelFormatObj, *mut GLint) -> i32,
    CGLCreateContext: unsafe extern "C" fn(CGLPixelFormatObj, CGLContextObj, *mut CGLContextObj) -> i32,
    CGLDestroyPixelFormat: unsafe extern "C" fn(CGLPixelFormatObj) -> i32,
    CGLSetCurrentContext: unsafe extern "C" fn(CGLContextObj) -> i32,
    CGLDestroyContext: unsafe extern "C" fn(CGLContextObj) -> i32,
}

impl CglFns {
    fn load(lib: &Library) -> Result<Self, String> {
        // SAFETY: signatures match <OpenGL/OpenGL.h>.
        unsafe {
            Ok(Self {
                CGLChoosePixelFormat: *lib.get(b"CGLChoosePixelFormat\0").map_err(|e| e.to_string())?,
                CGLCreateContext: *lib.get(b"CGLCreateContext\0").map_err(|e| e.to_string())?,
                CGLDestroyPixelFormat: *lib.get(b"CGLDestroyPixelFormat\0").map_err(|e| e.to_string())?,
                CGLSetCurrentContext: *lib.get(b"CGLSetCurrentContext\0").map_err(|e| e.to_string())?,
                CGLDestroyContext: *lib.get(b"CGLDestroyContext\0").map_err(|e| e.to_string())?,
            })
        }
    }
}

/// Offscreen GL context + render target.
pub struct GlContext {
    cgl: CglFns,
    gl: GlFns,
    ctx: CGLContextObj,
    fbo: GLuint,
    color_tex: GLuint,
    depth_rb: GLuint,
    width: u32,
    height: u32,
    depth: bool,
    stencil: bool,
    pub core_profile: bool,
    readback: Vec<u8>,
}

// SAFETY: the context is only made current and used on the emulator thread;
// the struct is moved there once and never shared.
unsafe impl Send for GlContext {}

impl GlContext {
    /// Create a context. `core_profile` selects the 3.2+ core profile (4.1 on
    /// current macOS); otherwise the 2.1 legacy profile.
    pub fn new(core_profile: bool, depth: bool, stencil: bool) -> Result<Self, String> {
        let lib = gl_lib().ok_or("OpenGL framework not found")?;
        let cgl = CglFns::load(lib)?;
        let gl = GlFns::load(lib)?;
        let profile = if core_profile { K_CGLOGLP_VERSION_3_2_CORE } else { K_CGLOGLP_VERSION_LEGACY };
        let attrs = [
            K_CGLPFA_ACCELERATED,
            K_CGLPFA_OPENGL_PROFILE,
            profile,
            K_CGLPFA_COLOR_SIZE,
            24,
            K_CGLPFA_ALPHA_SIZE,
            8,
            K_CGLPFA_DEPTH_SIZE,
            24,
            K_CGLPFA_STENCIL_SIZE,
            8,
            K_CGLPFA_ALLOW_OFFLINE_RENDERERS,
            0,
        ];
        let mut pix: CGLPixelFormatObj = std::ptr::null_mut();
        let mut npix: GLint = 0;
        let mut ctx: CGLContextObj = std::ptr::null_mut();
        // SAFETY: valid, zero-terminated attribute list and out-pointers.
        unsafe {
            let err = (cgl.CGLChoosePixelFormat)(attrs.as_ptr(), &mut pix, &mut npix);
            if err != 0 || pix.is_null() {
                return Err(format!("CGLChoosePixelFormat failed ({err})"));
            }
            let err = (cgl.CGLCreateContext)(pix, std::ptr::null_mut(), &mut ctx);
            (cgl.CGLDestroyPixelFormat)(pix);
            if err != 0 || ctx.is_null() {
                return Err(format!("CGLCreateContext failed ({err})"));
            }
            (cgl.CGLSetCurrentContext)(ctx);
        }
        let mut this = Self {
            cgl,
            gl,
            ctx,
            fbo: 0,
            color_tex: 0,
            depth_rb: 0,
            width: 0,
            height: 0,
            depth,
            stencil,
            core_profile,
            readback: Vec::new(),
        };
        // SAFETY: context is current.
        unsafe {
            let ver = (this.gl.glGetString)(0x1F02);
            let ren = (this.gl.glGetString)(0x1F01);
            if !ver.is_null() && !ren.is_null() {
                log::info!(
                    "OpenGL {} on {}",
                    CStr::from_ptr(ver as *const c_char).to_string_lossy(),
                    CStr::from_ptr(ren as *const c_char).to_string_lossy()
                );
            }
            (this.gl.glGenFramebuffers)(1, &mut this.fbo);
            (this.gl.glGenTextures)(1, &mut this.color_tex);
            (this.gl.glGenRenderbuffers)(1, &mut this.depth_rb);
        }
        CURRENT_FBO.store(this.fbo as usize, Ordering::Relaxed);
        this.resize(640, 480)?;
        Ok(this)
    }

    pub fn make_current(&self) {
        // SAFETY: ctx is a live context owned by self.
        unsafe {
            (self.cgl.CGLSetCurrentContext)(self.ctx);
        }
    }

    /// (Re)allocate the render target storage, keeping the same object ids so
    /// the core does not need a context reset.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), String> {
        let width = width.clamp(64, 8192);
        let height = height.clamp(64, 8192);
        if width <= self.width && height <= self.height {
            return Ok(());
        }
        let width = width.max(self.width);
        let height = height.max(self.height);
        self.make_current();
        let gl = &self.gl;
        // SAFETY: context current; ids were generated by this context.
        unsafe {
            (gl.glBindTexture)(GL_TEXTURE_2D, self.color_tex);
            (gl.glTexParameteri)(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
            (gl.glTexParameteri)(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
            (gl.glTexImage2D)(
                GL_TEXTURE_2D,
                0,
                GL_RGBA8 as GLint,
                width as i32,
                height as i32,
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                std::ptr::null(),
            );
            (gl.glBindTexture)(GL_TEXTURE_2D, 0);

            (gl.glBindFramebuffer)(GL_FRAMEBUFFER, self.fbo);
            (gl.glFramebufferTexture2D)(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, self.color_tex, 0);
            if self.depth || self.stencil {
                (gl.glBindRenderbuffer)(GL_RENDERBUFFER, self.depth_rb);
                if self.stencil {
                    (gl.glRenderbufferStorage)(GL_RENDERBUFFER, GL_DEPTH24_STENCIL8, width as i32, height as i32);
                    (gl.glFramebufferRenderbuffer)(
                        GL_FRAMEBUFFER,
                        GL_DEPTH_STENCIL_ATTACHMENT,
                        GL_RENDERBUFFER,
                        self.depth_rb,
                    );
                } else {
                    (gl.glRenderbufferStorage)(GL_RENDERBUFFER, GL_DEPTH_COMPONENT24, width as i32, height as i32);
                    (gl.glFramebufferRenderbuffer)(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_RENDERBUFFER, self.depth_rb);
                }
                (gl.glBindRenderbuffer)(GL_RENDERBUFFER, 0);
            }
            let status = (gl.glCheckFramebufferStatus)(GL_FRAMEBUFFER);
            (gl.glViewport)(0, 0, width as i32, height as i32);
            (gl.glClearColor)(0.0, 0.0, 0.0, 1.0);
            (gl.glClear)(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT | GL_STENCIL_BUFFER_BIT);
            (gl.glBindFramebuffer)(GL_FRAMEBUFFER, 0);
            if status != GL_FRAMEBUFFER_COMPLETE {
                return Err(format!("framebuffer incomplete (0x{status:x})"));
            }
        }
        self.width = width;
        self.height = height;
        log::info!("HW render target {width}x{height}");
        Ok(())
    }

    /// Read `width` × `height` pixels from the bottom-left of the render target.
    /// Returns BGRA rows, bottom row first (GL order).
    pub fn read_frame(&mut self, width: u32, height: u32) -> &[u8] {
        let (w, h) = (width.min(self.width), height.min(self.height));
        self.readback.resize(w as usize * h as usize * 4, 0);
        let gl = &self.gl;
        // SAFETY: context current on this thread; buffer sized for w*h BGRA.
        unsafe {
            // Cores (glsm in particular) cache GL bindings: put back every
            // piece of state we touch, or their next draw goes to the wrong place.
            let get = |pname: GLenum| {
                let mut v: GLint = 0;
                (gl.glGetIntegerv)(pname, &mut v);
                v
            };
            let prev_read_fb = get(GL_READ_FRAMEBUFFER_BINDING);
            let prev_pack_buf = get(GL_PIXEL_PACK_BUFFER_BINDING);
            let prev_align = get(GL_PACK_ALIGNMENT);
            let prev_row = get(GL_PACK_ROW_LENGTH);
            (gl.glBindBuffer)(GL_PIXEL_PACK_BUFFER, 0);
            (gl.glPixelStorei)(GL_PACK_ALIGNMENT, 4);
            (gl.glPixelStorei)(GL_PACK_ROW_LENGTH, 0);
            (gl.glBindFramebuffer)(GL_READ_FRAMEBUFFER, self.fbo);
            (gl.glReadPixels)(
                0,
                0,
                w as i32,
                h as i32,
                GL_BGRA,
                GL_UNSIGNED_INT_8_8_8_8_REV,
                self.readback.as_mut_ptr() as *mut c_void,
            );
            (gl.glBindFramebuffer)(GL_READ_FRAMEBUFFER, prev_read_fb as GLuint);
            (gl.glBindBuffer)(GL_PIXEL_PACK_BUFFER, prev_pack_buf as GLuint);
            (gl.glPixelStorei)(GL_PACK_ALIGNMENT, prev_align);
            (gl.glPixelStorei)(GL_PACK_ROW_LENGTH, prev_row);
            let _ = (gl.glGetError)();
        }
        &self.readback
    }

    /// Diagnostics for `RETROHUB_GL_DEBUG=1`: bindings, viewport, errors.
    pub fn debug_state(&self) -> String {
        let gl = &self.gl;
        // SAFETY: context current; plain queries.
        unsafe {
            let get = |pname: GLenum| {
                let mut v = [0 as GLint; 4];
                (gl.glGetIntegerv)(pname, v.as_mut_ptr());
                v
            };
            let err = (gl.glGetError)();
            let draw = get(0x8CA6)[0];
            let read = get(GL_READ_FRAMEBUFFER_BINDING)[0];
            let vp = get(0x0BA2);
            format!(
                "err=0x{err:x} draw_fb={draw} read_fb={read} our_fb={} viewport={vp:?} target={}x{}",
                self.fbo, self.width, self.height
            )
        }
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

impl Drop for GlContext {
    fn drop(&mut self) {
        self.make_current();
        // SAFETY: objects belong to this context, which is current.
        unsafe {
            (self.gl.glDeleteFramebuffers)(1, &self.fbo);
            (self.gl.glDeleteTextures)(1, &self.color_tex);
            (self.gl.glDeleteRenderbuffers)(1, &self.depth_rb);
            (self.cgl.CGLSetCurrentContext)(std::ptr::null_mut());
            (self.cgl.CGLDestroyContext)(self.ctx);
        }
        CURRENT_FBO.store(0, Ordering::Relaxed);
    }
}
