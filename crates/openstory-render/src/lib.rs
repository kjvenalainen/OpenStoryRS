#![forbid(unsafe_code)]

//! Cross-platform rendering foundation.

mod dither;

pub use dither::soften_dither_bgra;

#[cfg(not(target_arch = "wasm32"))]
mod native;

#[cfg(not(target_arch = "wasm32"))]
pub use native::{BgraImage, BlendMode, GpuRenderer, GpuTexture, RendererError, SpriteDraw};
