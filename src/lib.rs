#![doc = include_str!("../README.md")]

#[macro_use]
mod macros;

pub mod core;
pub mod html5;
pub mod svg;
pub mod xml;

#[cfg(feature = "htmx")]
pub mod htmx;

#[cfg(feature = "alpine")]
pub mod alpine;

#[cfg(feature = "datastar")]
pub mod datastar;

#[cfg(feature = "axum")]
pub mod axum;

pub mod prelude {
    pub use crate::core::*;
    pub use crate::html5::*;

    #[cfg(feature = "htmx")]
    pub use crate::htmx::{HxPartial, HxSwap, HxTarget, hx_partial};

    #[cfg(feature = "datastar")]
    pub use crate::datastar::{ElementNamespace, PatchElements, PatchMode, PatchSignals};

    #[cfg(feature = "axum")]
    pub use crate::axum::HtmlResponse;

    #[cfg(all(feature = "axum", feature = "htmx"))]
    pub use crate::axum::{HxRequest, HxRequestType, HxResponse};

    #[cfg(all(feature = "axum", feature = "datastar"))]
    pub use crate::axum::{DatastarRequest, Events, ReadSignals};
}
