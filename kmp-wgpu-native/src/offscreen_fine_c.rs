//! iOS / Ohos：细 API C ABI（P1）。与 Present Session 分表。

use crate::compute_readback::{FineGpu, HeadlessCompute};
use std::ffi::{c_char, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn set_err(msg: impl Into<String>) {
    #[cfg(target_os = "ios")]
    crate::ios_c_api::set_last_create_error(msg);
    #[cfg(target_env = "ohos")]
    crate::ohos_c_api::set_last_create_error(msg);
}

fn clear_err() {
    #[cfg(target_os = "ios")]
    crate::ios_c_api::clear_last_create_error();
    #[cfg(target_env = "ohos")]
    crate::ohos_c_api::clear_last_create_error();
}

/// # Safety
/// `handle` must be 0, or a live registered Offscreen/Present handle.
unsafe fn fine<'a>(handle: u64) -> Option<FineGpu<'a>> {
    match crate::handle_kind::kind_of(handle) {
        Some(crate::handle_kind::HandleKind::Offscreen) => {
            if handle == 0 {
                return None;
            }
            Some((&mut *(handle as *mut HeadlessCompute)).fine())
        }
        Some(crate::handle_kind::HandleKind::Present) => {
            #[cfg(target_os = "ios")]
            {
                crate::ios_c_api::from_handle(handle).map(|s| s.core.fine())
            }
            #[cfg(target_env = "ohos")]
            {
                crate::ohos_c_api::from_handle(handle).map(|s| s.core.fine())
            }
            #[cfg(not(any(target_os = "ios", target_env = "ohos")))]
            {
                let _ = handle;
                None
            }
        }
        None => None,
    }
}

/// Offscreen-only (compute / map / sampler paths).
unsafe fn session<'a>(handle: u64) -> Option<&'a mut HeadlessCompute> {
    if crate::handle_kind::kind_of(handle) != Some(crate::handle_kind::HandleKind::Offscreen) {
        return None;
    }
    if handle == 0 {
        return None;
    }
    Some(&mut *(handle as *mut HeadlessCompute))
}

/// # Safety
/// `ptr` must be valid for `len` bytes for the duration of the returned borrow (or null when
/// `len == 0`, which yields an error).
unsafe fn blob<'a>(ptr: *const u8, len: u32) -> Result<&'a [u8], String> {
    if ptr.is_null() || len == 0 {
        return Err("empty blob".into());
    }
    Ok(std::slice::from_raw_parts(ptr, len as usize))
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_shader_module(device: u64, wgsl: *const c_char) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_shader_module: bad device");
            return 0u64;
        };
        if wgsl.is_null() {
            set_err("create_shader_module: null wgsl");
            return 0;
        }
        let Ok(src) = (unsafe { CStr::from_ptr(wgsl) }).to_str() else {
            set_err("create_shader_module: bad utf8");
            return 0;
        };
        match s.create_shader_module(src) {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_shader_module(_device: u64, module: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_shader_module(module as *mut wgpu::ShaderModule);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_bind_group_layout(
    device: u64,
    blob_ptr: *const u8,
    len: u32,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_bind_group_layout: bad device");
            return 0u64;
        };
        let Ok(bytes) = (unsafe { blob(blob_ptr, len) }) else {
            set_err("create_bind_group_layout: empty blob");
            return 0;
        };
        match s.create_bind_group_layout(bytes) {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_bind_group_layout(_device: u64, layout: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_bind_group_layout(layout as *mut wgpu::BindGroupLayout);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_pipeline_layout(
    device: u64,
    blob_ptr: *const u8,
    len: u32,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_pipeline_layout: bad device");
            return 0u64;
        };
        let Ok(bytes) = (unsafe { blob(blob_ptr, len) }) else {
            set_err("create_pipeline_layout: empty blob");
            return 0;
        };
        match unsafe { s.create_pipeline_layout(bytes) } {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_pipeline_layout(_device: u64, layout: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_pipeline_layout(layout as *mut wgpu::PipelineLayout);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_compute_pipeline(
    device: u64,
    layout: u64,
    module: u64,
    entry: *const c_char,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // Compute pipeline 仅 Offscreen（HeadlessCompute）；Present 走 FineGpu 无此方法。
        let Some(s) = (unsafe { session(device) }) else {
            set_err("create_compute_pipeline: bad device");
            return 0u64;
        };
        let entry_point = if entry.is_null() {
            "main"
        } else {
            unsafe { CStr::from_ptr(entry) }.to_str().unwrap_or("main")
        };
        match unsafe {
            s.create_compute_pipeline(
                layout as *mut wgpu::PipelineLayout,
                module as *mut wgpu::ShaderModule,
                entry_point,
            )
        } {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_compute_pipeline(_device: u64, pipeline: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_compute_pipeline(pipeline as *mut wgpu::ComputePipeline);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_bind_group(
    device: u64,
    layout: u64,
    blob_ptr: *const u8,
    len: u32,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_bind_group: bad device");
            return 0u64;
        };
        let Ok(bytes) = (unsafe { blob(blob_ptr, len) }) else {
            set_err("create_bind_group: empty blob");
            return 0;
        };
        match unsafe { s.create_bind_group(layout as *mut wgpu::BindGroupLayout, bytes) } {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_bind_group(_device: u64, group: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_bind_group(group as *mut wgpu::BindGroup);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_submit_ops(device: u64, ops: *const u8, len: u32) -> u32 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("submit_ops: bad device");
            return 0u32;
        };
        let Ok(bytes) = (unsafe { blob(ops, len) }) else {
            set_err("submit_ops: empty ops");
            return 0;
        };
        match unsafe { crate::compute_readback::submit_ops_on(s.device, s.queue, bytes) } {
            Ok(()) => {
                clear_err();
                1
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_map_read(
    device: u64,
    buffer: u64,
    out: *mut u8,
    out_cap: u32,
) -> u32 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { session(device) }) else {
            set_err("map_read: bad device");
            return 0u32;
        };
        if out.is_null() || out_cap == 0 || buffer == 0 {
            set_err("map_read: bad args");
            return 0;
        }
        let out_slice = unsafe { std::slice::from_raw_parts_mut(out, out_cap as usize) };
        match pollster::block_on(unsafe { s.map_read(buffer as *mut wgpu::Buffer, out_slice) }) {
            Ok(n) => {
                clear_err();
                n as u32
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_texture(
    device: u64,
    width: u32,
    height: u32,
    format: u32,
    usage: u32,
    mip_level_count: u32,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_texture: bad device");
            return 0u64;
        };
        match unsafe { s.create_texture(width, height, format, usage, mip_level_count) } {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

/// ADR 0010：带 depth_or_array_layers + view_dimension（0=2D, 1=CUBE, 2=2D_ARRAY）。
#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_texture_ex(
    device: u64,
    width: u32,
    height: u32,
    format: u32,
    usage: u32,
    mip_level_count: u32,
    depth_or_array_layers: u32,
    view_dimension: u32,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_texture_ex: bad device");
            return 0u64;
        };
        match unsafe {
            s.create_texture_ex(
                width,
                height,
                format,
                usage,
                mip_level_count,
                depth_or_array_layers,
                view_dimension,
            )
        } {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_texture(_device: u64, texture: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_texture(texture as *mut wgpu::Texture);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_texture_view(
    device: u64,
    texture: u64,
    base_mip_level: u32,
    mip_level_count: u32,
) -> u64 {
    kmp_wgpu_device_create_texture_view_ex(
        device,
        texture,
        base_mip_level,
        mip_level_count,
        0,
        0,
        crate::fine_api_ops::TEX_DIM_2D,
    )
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_texture_view_ex(
    device: u64,
    texture: u64,
    base_mip_level: u32,
    mip_level_count: u32,
    base_array_layer: u32,
    array_layer_count: u32,
    dimension: u32,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_texture_view_ex: bad device");
            return 0u64;
        };
        match unsafe {
            s.create_texture_view_ex(
                texture as *mut wgpu::Texture,
                base_mip_level,
                mip_level_count,
                base_array_layer,
                array_layer_count,
                dimension,
            )
        } {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_query_set(device: u64, ty: u32, count: u32) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_query_set: bad device");
            return 0u64;
        };
        match unsafe { s.create_query_set(ty, count) } {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_query_set(_device: u64, query_set: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        crate::compute_readback::FineGpu::destroy_query_set(query_set as *mut wgpu::QuerySet);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_timestamp_period(device: u64) -> f32 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            return 0f32;
        };
        s.timestamp_period_ns()
    }));
    result.unwrap_or(0f32)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_resolve_query_set(
    device: u64,
    query_set: u64,
    first_query: u32,
    query_count: u32,
    destination: u64,
    destination_offset: u64,
) -> u32 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("resolve_query_set: bad device");
            return 0u32;
        };
        match unsafe {
            s.resolve_query_set(
                query_set as *mut wgpu::QuerySet,
                first_query,
                query_count,
                destination as *mut wgpu::Buffer,
                destination_offset,
            )
        } {
            Ok(()) => {
                clear_err();
                1
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_write_texture(
    device: u64,
    texture: u64,
    mip_level: u32,
    origin_x: u32,
    origin_y: u32,
    width: u32,
    height: u32,
    depth: u32,
    data: *const u8,
    data_len: u32,
    data_offset: u32,
    bytes_per_row: u32,
    rows_per_image: u32,
) -> u32 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("write_texture: bad device");
            return 0u32;
        };
        if data.is_null() || data_len == 0 {
            set_err("write_texture: empty data");
            return 0;
        }
        let bytes = unsafe { std::slice::from_raw_parts(data, data_len as usize) };
        let off = data_offset as usize;
        if off > bytes.len() {
            set_err("write_texture: data_offset out of range");
            return 0;
        }
        match unsafe {
            s.write_texture(
                texture as *mut wgpu::Texture,
                mip_level,
                origin_x,
                origin_y,
                width,
                height,
                depth,
                &bytes[off..],
                bytes_per_row,
                rows_per_image,
            )
        } {
            Ok(()) => {
                clear_err();
                1
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_sampler(
    device: u64,
    blob_ptr: *const u8,
    len: u32,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_sampler: bad device");
            return 0u64;
        };
        let Ok(bytes) = (unsafe { blob(blob_ptr, len) }) else {
            set_err("create_sampler: empty blob");
            return 0;
        };
        match s.create_sampler(bytes) {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_sampler(_device: u64, sampler: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_sampler(sampler as *mut wgpu::Sampler);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_texture_view(_device: u64, view: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_texture_view(view as *mut wgpu::TextureView);
    }));
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_create_render_pipeline(
    device: u64,
    layout: u64,
    vs: u64,
    vs_entry: *const c_char,
    fs: u64,
    fs_entry: *const c_char,
    color_format: u32,
    vertex_blob: *const u8,
    vertex_len: u32,
) -> u64 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Some(s) = (unsafe { fine(device) }) else {
            set_err("create_render_pipeline: bad device");
            return 0u64;
        };
        let vs_e = if vs_entry.is_null() {
            "vs_main"
        } else {
            unsafe { CStr::from_ptr(vs_entry) }.to_str().unwrap_or("vs_main")
        };
        let fs_e = if fs_entry.is_null() {
            "fs_main"
        } else {
            unsafe { CStr::from_ptr(fs_entry) }.to_str().unwrap_or("fs_main")
        };
        let Ok(vblob) = (unsafe { blob(vertex_blob, vertex_len) }) else {
            set_err("create_render_pipeline: empty vertex layouts");
            return 0;
        };
        match unsafe {
            s.create_render_pipeline(
                layout as *mut wgpu::PipelineLayout,
                vs as *mut wgpu::ShaderModule,
                vs_e,
                fs as *mut wgpu::ShaderModule,
                fs_e,
                color_format,
                vblob,
            )
        } {
            Ok(p) => {
                clear_err();
                p as u64
            }
            Err(e) => {
                set_err(e);
                0
            }
        }
    }));
    result.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn kmp_wgpu_device_destroy_render_pipeline(_device: u64, pipeline: u64) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_render_pipeline(pipeline as *mut wgpu::RenderPipeline);
    }));
}
