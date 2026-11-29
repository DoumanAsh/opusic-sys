#![doc = include_str!("../README.md")]
#![no_std]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

#[cfg(not(feature = "build-bindgen"))]
mod vendored;
#[cfg(not(feature = "build-bindgen"))]
pub use vendored::*;
#[cfg(feature = "build-bindgen")]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
