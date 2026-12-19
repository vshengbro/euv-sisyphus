#[cfg(target_arch = "wasm32")]
use super::*;

#[cfg(target_arch = "wasm32")]
thread_local! {
    /// Active browser `App` instance mounted onto `<canvas>`.
    pub(crate) static WEB_APP_RUNTIME: RefCell<Option<App>> = const { RefCell::new(None) };
    /// Retained `requestAnimationFrame` closure driven at native VSync cadence.
    pub(crate) static WEB_RAF_CLOSURE: RefCell<Option<Closure<dyn FnMut(f64)>>> = const { RefCell::new(None) };
    /// Cached `(left, top, css_width, css_height, dpr)` canvas viewport metrics.
    pub(crate) static WEB_VIEWPORT_CACHE: Cell<(f64, f64, f64, f64, f32)> = const { Cell::new((0.0, 0.0, 1360.0, 820.0, 1.0)) };
    /// Previous `requestAnimationFrame` high-resolution timestamp in milliseconds.
    pub(crate) static WEB_PREV_RAF_MS: Cell<f64> = const { Cell::new(0.0) };
    /// Coalesced resize flag set by browser `resize` and `orientationchange` events.
    pub(crate) static WEB_RESIZE_DIRTY: Cell<bool> = const { Cell::new(true) };
}
