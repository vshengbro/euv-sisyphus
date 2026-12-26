//! euv-sisyphus
//!
//! Hyper-addictive psychology, philosophy, and economics game built with euv.

mod app;
mod audio;
mod economy;
mod persistence;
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
pub use persistence::*;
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
    collections::VecDeque,
    env::args,
    f32::consts::TAU,
    path::PathBuf,
    process::exit,
    sync::{Arc, Mutex},
};
#[cfg(test)]
use std::{
    env::{temp_dir, var},
    fs::{remove_dir_all, write},
    io,
    time::Instant,
};
#[cfg(target_os = "macos")]
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    slice::from_raw_parts_mut,
};

use euv::{
    self, App, AppConfig, AppMode, Color, FlexFactor, FrameStats, GameEngineHost,
    GameRenderContext, GameScene, HeadlessPlatform, ImageBuffer, InputState, KeyCode,
    KeyValueStore, Length, PlatformBackend, PlatformError, PlatformKind, Point, PointerButton,
    PresentMode, Rect, RenderConfig, RenderMode, SafeAreaInsets, Signal, Size, SpriteSheet, Style,
    SystemFontInfo, TextStyle, style,
};
#[cfg(test)]
use euv::{
    DecodedRgbaImage, Framebuffer, Modifiers, PointerDevice, PointerEvent, WindowEvent, WindowId,
};
#[cfg(target_arch = "wasm32")]
use euv::{
    KeyEvent, Modifiers, PanicForensicsRecord, PointerDevice, ViewportMetrics, WebPlatform,
    WindowEvent, WindowId, WindowState,
};
#[cfg(target_arch = "wasm32")]
use js_sys::{Function, Reflect};
use lombok_macros::*;
use serde::{Deserialize, Serialize};
use serde_json::{Error, from_str, to_string};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    Document, DomRect, Element, Event, EventTarget, HtmlCanvasElement, KeyboardEvent, PointerEvent,
    Window, window,
};
