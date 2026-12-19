mod r#const;
#[cfg(target_arch = "wasm32")]
mod r#fn;
mod r#impl;
mod r#static;
mod r#struct;

#[cfg(target_arch = "wasm32")]
pub use r#fn::*;
pub use r#struct::*;

pub(crate) use r#const::*;
#[cfg(target_arch = "wasm32")]
pub(crate) use r#static::*;

use super::*;
