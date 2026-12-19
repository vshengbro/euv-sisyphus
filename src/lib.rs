//! euv-sisyphus
//!
//! Hyper-addictive psychology, philosophy, and economics game built with euv.

mod app;
mod audio;
mod economy;
mod philosophy;
mod psychology;
mod scene;
mod ui;
mod vfx;
mod web;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use app::*;
pub use economy::*;
pub use philosophy::*;
pub use psychology::*;
pub use scene::*;
pub use ui::*;
pub use vfx::*;
pub use web::*;

pub(crate) use audio::*;

#[cfg(target_arch = "wasm32")]
use std::cell::{Cell, RefCell};
use std::{
    env::args,
    f32::consts::TAU,
    process::exit,
    sync::{Arc, Mutex},
};
#[cfg(target_os = "macos")]
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    slice::from_raw_parts_mut,
};

#[cfg(test)]
use euv::Framebuffer;
use euv::{
    App, AppConfig, Color, FlexFactor, FrameStats, GameEngineHost, GameRenderContext, GameScene,
    HeadlessPlatform, ImageBuffer, InputState, KeyCode, Length, PlatformBackend, PlatformError,
    PlatformKind, Point, PointerButton, PresentMode, Rect, RenderConfig, RenderMode,
    SafeAreaInsets, Signal, Size, Style, style,
};
#[cfg(target_arch = "wasm32")]
use euv::{
    KeyEvent, Modifiers, PanicForensicsRecord, PointerDevice, PointerEvent, ViewportMetrics,
    WebPlatform, WindowEvent, WindowId, WindowState,
};
#[cfg(target_arch = "wasm32")]
use js_sys::Function;
use lombok_macros::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::{Document, Element, HtmlCanvasElement, KeyboardEvent, MouseEvent, Window, window};
