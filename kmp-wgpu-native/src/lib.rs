//! **kmp_wgpu_native** — wgpu 0.9 IDL runtime (ADR 0011 / 0012).
//!
//! 产物 / 符号：`kmp_wgpu_native` / `kmp_wgpu_*`。
//! 内部仅保留 0.9 IDL 运行时（[`idl_runtime`]）与 TLV 编解码（[`idl_codec`]）；
//! 旧 0.8 primitives / session / C API / JNI 已在 0.9 收口时删除。

#![allow(dead_code)]

mod idl_codec;

#[cfg(feature = "wgpu_backend")]
mod idl_convert;

#[cfg(feature = "wgpu_backend")]
mod idl_features;

#[cfg(all(feature = "wgpu_backend", not(target_arch = "wasm32")))]
mod idl_runtime;

#[cfg(all(target_os = "android", feature = "wgpu_backend"))]
mod android_jni;

pub const BACKEND_ID: &str = "wgpu-m0";

pub(crate) fn abi_version_inner() -> u32 {
    // 4: 0.9 WebGPU 1.0 IDL alignment (ops v7)
    4
}

pub(crate) fn has_wgpu_inner() -> u32 {
    #[cfg(feature = "wgpu_backend")]
    {
        1
    }
    #[cfg(not(feature = "wgpu_backend"))]
    {
        0
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn kmp_wgpu_abi_version() -> u32 {
    abi_version_inner()
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn kmp_wgpu_has_wgpu() -> u32 {
    has_wgpu_inner()
}

#[cfg(target_arch = "wasm32")]
mod wasm_exports {
    use super::{abi_version_inner, has_wgpu_inner};
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn kmp_wgpu_abi_version() -> u32 {
        abi_version_inner()
    }

    #[wasm_bindgen]
    pub fn kmp_wgpu_has_wgpu() -> u32 {
        has_wgpu_inner()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_is_four() {
        assert_eq!(abi_version_inner(), 4);
    }
}
