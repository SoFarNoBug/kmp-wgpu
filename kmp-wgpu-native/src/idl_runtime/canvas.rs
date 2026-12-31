use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

#[cfg(target_os = "ios")]
pub(crate) fn register_canvas_from_metal_layer(
    metal_layer: *mut std::ffi::c_void,
    width: u32,
    height: u32,
) -> Result<u64, String> {
    if metal_layer.is_null() {
        return Err("metal_layer is null".into());
    }
    let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(metal_layer);
    let surface = unsafe { idl_instance().create_surface_unsafe(target) }
        .map_err(|e| format!("create_surface: {e}"))?;
    let canvas = IdlCanvas {
        surface,
        width: width.max(1),
        height: height.max(1),
        device: None,
        format: None,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        current: None,
        window_ptr: 0,
    };
    Ok(register(Box::new(canvas), Kind::Canvas))
}

#[cfg(target_env = "ohos")]
pub(crate) fn register_canvas_from_ohos_window(
    native_window: *mut std::ffi::c_void,
    width: u32,
    height: u32,
) -> Result<u64, String> {
    use raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, OhosDisplayHandle,
        OhosNdkWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
    };
    struct OhosTarget(*mut std::ffi::c_void);
    unsafe impl Send for OhosTarget {}
    unsafe impl Sync for OhosTarget {}
    impl HasDisplayHandle for OhosTarget {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            Ok(unsafe {
                DisplayHandle::borrow_raw(RawDisplayHandle::Ohos(OhosDisplayHandle::new()))
            })
        }
    }
    impl HasWindowHandle for OhosTarget {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let ptr = std::ptr::NonNull::new(self.0).ok_or(HandleError::Unavailable)?;
            let handle = OhosNdkWindowHandle::new(ptr);
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::OhosNdk(handle)) })
        }
    }
    if native_window.is_null() {
        return Err("native_window is null".into());
    }
    let target = OhosTarget(native_window);
    let target_unsafe = unsafe { wgpu::SurfaceTargetUnsafe::from_display_and_window(&target, &target) }
        .map_err(|e| format!("surface_target: {e}"))?;
    let surface = unsafe { idl_instance().create_surface_unsafe(target_unsafe) }
        .map_err(|e| format!("create_surface: {e}"))?;
    let canvas = IdlCanvas {
        surface,
        width: width.max(1),
        height: height.max(1),
        device: None,
        format: None,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        current: None,
        window_ptr: 0,
    };
    Ok(register(Box::new(canvas), Kind::Canvas))
}

#[cfg(target_os = "android")]
pub(crate) fn register_canvas_from_android_window(
    native_window: *mut std::ffi::c_void,
    width: u32,
    height: u32,
) -> Result<u64, String> {
    use raw_window_handle::{
        AndroidDisplayHandle, AndroidNdkWindowHandle, DisplayHandle, HandleError, HasDisplayHandle,
        HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
    };
    struct AndroidTarget(*mut std::ffi::c_void);
    unsafe impl Send for AndroidTarget {}
    unsafe impl Sync for AndroidTarget {}
    impl HasDisplayHandle for AndroidTarget {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            let handle = AndroidDisplayHandle::new();
            Ok(unsafe { DisplayHandle::borrow_raw(RawDisplayHandle::Android(handle)) })
        }
    }
    impl HasWindowHandle for AndroidTarget {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let ptr = std::ptr::NonNull::new(self.0).ok_or(HandleError::Unavailable)?;
            let handle = AndroidNdkWindowHandle::new(ptr);
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::AndroidNdk(handle)) })
        }
    }
    if native_window.is_null() {
        return Err("native_window is null".into());
    }
    let target = AndroidTarget(native_window);
    let target_unsafe = unsafe { wgpu::SurfaceTargetUnsafe::from_display_and_window(&target, &target) }
        .map_err(|e| format!("surface_target: {e}"))?;
    let surface = unsafe { idl_instance().create_surface_unsafe(target_unsafe) }
        .map_err(|e| format!("create_surface: {e}"))?;
    let canvas = IdlCanvas {
        surface,
        width: width.max(1),
        height: height.max(1),
        device: None,
        format: None,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        current: None,
        window_ptr: native_window as usize,
    };
    Ok(register(Box::new(canvas), Kind::Canvas))
}

#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn kmp_wgpu_idl_canvas_create_metal(
    metal_layer: *mut std::ffi::c_void,
    width: u32,
    height: u32,
) -> u64 {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        register_canvas_from_metal_layer(metal_layer, width, height)
    }));
    match r {
        Ok(Ok(h)) => h,
        _ => 0,
    }
}

#[cfg(target_env = "ohos")]
#[no_mangle]
pub extern "C" fn kmp_wgpu_idl_canvas_create_ohos(
    native_window: *mut std::ffi::c_void,
    width: u32,
    height: u32,
) -> u64 {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        register_canvas_from_ohos_window(native_window, width, height)
    }));
    match r {
        Ok(Ok(h)) => h,
        _ => 0,
    }
}

pub(super) fn op_canvas_resize(args: &Val) -> Result<Vec<u8>, String> {
    let canvas_h = args.handle_field("canvas").ok_or("canvas.resize: missing canvas")?;
    let w = args.u32_field("width").unwrap_or(1).max(1);
    let h = args.u32_field("height").unwrap_or(1).max(1);
    let canvas = unsafe { get_mut::<IdlCanvas>(canvas_h, Kind::Canvas)? };
    canvas.width = w;
    canvas.height = h;
    if let (Some(dev_h), Some(fmt)) = (canvas.device, canvas.format) {
        let dev = unsafe { get::<IdlDevice>(dev_h, Kind::Device)? };
        let desc = wgpu::SurfaceConfiguration {
            usage: canvas.usage,
            format: fmt,
            width: w,
            height: h,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Opaque,
            view_formats: Vec::new(),
            color_space: wgpu::SurfaceColorSpace::Srgb,
        };
        canvas.surface.configure(&dev.device, &desc);
        canvas.current = None;
    }
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_canvas_preferred_format(args: &Val) -> Result<Vec<u8>, String> {
    let canvas_h = args.handle_field("canvas").ok_or("canvas.preferredFormat: missing canvas")?;
    let dev_h = args.handle_field("device").ok_or("canvas.preferredFormat: missing device")?;
    let canvas = unsafe { get::<IdlCanvas>(canvas_h, Kind::Canvas)? };
    let dev = unsafe { get::<IdlDevice>(dev_h, Kind::Device)? };
    let caps = canvas.surface.get_capabilities(&dev.adapter);
    let names: Vec<&str> = caps.formats.iter().map(|f| texture_format_idl_name(*f)).collect();
    let preferred = names.first().copied().unwrap_or("bgra8unorm");
    Ok(ok_response(|w| {
        w.begin_dict(2);
        w.kv_str("format", preferred);
        w.key("formats");
        w.begin_list(names.len());
        for n in &names {
            w.str(n);
        }
    }))
}

fn texture_format_idl_name(f: wgpu::TextureFormat) -> &'static str {
    match f {
        wgpu::TextureFormat::Bgra8Unorm => "bgra8unorm",
        wgpu::TextureFormat::Bgra8UnormSrgb => "bgra8unorm-srgb",
        wgpu::TextureFormat::Rgba8Unorm => "rgba8unorm",
        wgpu::TextureFormat::Rgba8UnormSrgb => "rgba8unorm-srgb",
        wgpu::TextureFormat::Rgb10a2Unorm => "rgb10a2unorm",
        wgpu::TextureFormat::Rgba16Float => "rgba16float",
        _ => "bgra8unorm",
    }
}

pub(super) fn op_canvas_configure(args: &Val) -> Result<Vec<u8>, String> {
    let canvas_h = args.handle_field("canvas").ok_or("canvas.configure: missing canvas")?;
    let cfg = args.field("configuration").ok_or("canvas.configure: missing configuration")?;
    let device_h = cfg.handle_field("device").ok_or("canvas.configure: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let format = cv::texture_format(cfg.str_field("format").ok_or("canvas.configure: missing format")?)?;
    let usage = cv::texture_usage(cfg.u32_field("usage").unwrap_or(0x10));
    let alpha_mode = match cfg.str_field("alphaMode").unwrap_or("opaque") {
        "premultiplied" => wgpu::CompositeAlphaMode::PreMultiplied,
        "opaque" => wgpu::CompositeAlphaMode::Opaque,
        other => return Err(format!("unsupported canvas alphaMode: {other}")),
    };
    let color_space = match cfg.str_field("colorSpace").unwrap_or("srgb") {
        "display-p3" => wgpu::SurfaceColorSpace::DisplayP3,
        _ => wgpu::SurfaceColorSpace::Srgb,
    };
    let mut view_formats = Vec::new();
    if let Some(list) = cfg.field("viewFormats").and_then(|v| v.as_list()) {
        for item in list {
            if let Some(s) = item.as_str() {
                view_formats.push(cv::texture_format(s)?);
            }
        }
    }
    let canvas = unsafe { get_mut::<IdlCanvas>(canvas_h, Kind::Canvas)? };
    let present_mode = wgpu::PresentMode::AutoVsync;
    let caps = canvas.surface.get_capabilities(&dev.adapter);
    if !caps.formats.contains(&format) {
        return Err(format!("canvas.configure: 不支持的格式 {format:?}（可用: {:?}）", caps.formats));
    }
    // Some Android surfaces only support Inherit; fall back to the first supported mode.
    let alpha_mode = if caps.alpha_modes.contains(&alpha_mode) {
        alpha_mode
    } else {
        caps.alpha_modes.first().copied().unwrap_or(alpha_mode)
    };
    let present_mode = if caps.present_modes.contains(&present_mode) {
        present_mode
    } else {
        caps.present_modes.first().copied().unwrap_or(wgpu::PresentMode::Fifo)
    };
    let desc = wgpu::SurfaceConfiguration {
        usage,
        format,
        width: canvas.width,
        height: canvas.height,
        present_mode,
        desired_maximum_frame_latency: 2,
        alpha_mode,
        view_formats,
        color_space,
    };
    canvas.surface.configure(&dev.device, &desc);
    canvas.device = Some(device_h);
    canvas.format = Some(format);
    canvas.usage = usage;
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_canvas_unconfigure(args: &Val) -> Result<Vec<u8>, String> {
    let canvas_h = args.handle_field("canvas").ok_or("canvas.unconfigure: missing canvas")?;
    let canvas = unsafe { get_mut::<IdlCanvas>(canvas_h, Kind::Canvas)? };
    canvas.device = None;
    canvas.format = None;
    canvas.current = None;
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_canvas_get_current_texture(args: &Val) -> Result<Vec<u8>, String> {
    let canvas_h = args.handle_field("canvas").ok_or("getCurrentTexture: missing canvas")?;
    let canvas = unsafe { get_mut::<IdlCanvas>(canvas_h, Kind::Canvas)? };
    let device_h = canvas.device.ok_or("getCurrentTexture: canvas is not configured")?;
    let _ = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    if canvas.current.is_some() {
        return Err("getCurrentTexture: previous frame not presented yet".into());
    }
    match canvas.surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(st) | wgpu::CurrentSurfaceTexture::Suboptimal(st) => {
            let tex = IdlCanvasTexture { st, device: device_h };
            let id = register(Box::new(tex), Kind::CanvasTexture);
            canvas.current = Some(id);
            Ok(ok_response(|w| {
                w.begin_dict(1);
                w.kv_handle("texture", id);
            }))
        }
        wgpu::CurrentSurfaceTexture::Timeout => Err("getCurrentTexture: timeout".into()),
        wgpu::CurrentSurfaceTexture::Occluded => Err("getCurrentTexture: occluded".into()),
        wgpu::CurrentSurfaceTexture::Outdated => Err("getCurrentTexture: outdated (reconfigure)".into()),
        wgpu::CurrentSurfaceTexture::Lost => Err("getCurrentTexture: surface lost".into()),
        wgpu::CurrentSurfaceTexture::Validation => Err("getCurrentTexture: validation error".into()),
    }
}

pub(super) fn op_canvas_present(args: &Val) -> Result<Vec<u8>, String> {
    let canvas_h = args.handle_field("canvas").ok_or("present: missing canvas")?;
    let canvas = unsafe { get_mut::<IdlCanvas>(canvas_h, Kind::Canvas)? };
    let cur = canvas.current.take().ok_or("present: no current texture")?;
    let tex = unsafe { take::<IdlCanvasTexture>(cur, Kind::CanvasTexture)? };
    let dev = unsafe { get::<IdlDevice>(tex.device, Kind::Device)? };
    dev.queue.present(tex.st);
    Ok(ok_response(|w| w.begin_dict(0)))
}
