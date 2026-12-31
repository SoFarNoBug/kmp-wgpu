//! wasm32 async facade for WebGPU Promise operations (ADR 0011/0012, H5 support).
//!
//! On wasm we cannot block on futures; the JS bridge awaits `kmp_wgpu_idl_call_async`
//! for ops that need a Promise. All other ops go through the synchronous `dispatch`.

use super::*;
use crate::idl_codec::decode;
use std::cell::RefCell;

thread_local! {
    static MAP_RESOLVER: RefCell<Option<js_sys::Function>> = const { RefCell::new(None) };
    static MAP_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
    static DONE_RESOLVER: RefCell<Option<js_sys::Function>> = const { RefCell::new(None) };
}

pub(crate) async fn call_async(op: u32, args: Vec<u8>) -> Vec<u8> {
    let is_async = matches!(
        op,
        OP_REQUEST_ADAPTER
            | OP_ADAPTER_REQUEST_DEVICE
            | OP_BUFFER_MAP_READ
            | OP_SHADER_GET_COMPILATION_INFO
            | OP_POP_ERROR_SCOPE
            | OP_QUEUE_ON_SUBMITTED_WORK_DONE
    );
    if !is_async {
        return dispatch(op, &args);
    }
    let res: Result<Vec<u8>, String> = async {
        let val = if args.is_empty() {
            Val::Null
        } else {
            decode(&args)?
        };
        match op {
            OP_REQUEST_ADAPTER => op_request_adapter_async(&val).await,
            OP_ADAPTER_REQUEST_DEVICE => op_adapter_request_device_async(&val).await,
            OP_BUFFER_MAP_READ => op_buffer_map_read_async(&val).await,
            OP_SHADER_GET_COMPILATION_INFO => op_shader_get_compilation_info_async(&val).await,
            OP_POP_ERROR_SCOPE => op_pop_error_scope_async(&val).await,
            OP_QUEUE_ON_SUBMITTED_WORK_DONE => op_queue_on_submitted_work_done_async(&val).await,
            other => Err(format!("unknown async IDL op {other}")),
        }
    }
    .await;
    match res {
        Ok(bytes) => bytes,
        Err(e) => err_response(&e),
    }
}

async fn op_request_adapter_async(args: &Val) -> Result<Vec<u8>, String> {
    let instance = idl_instance();
    let power = match args.str_field("powerPreference") {
        Some(p) => cv::power_preference(p)?,
        None => wgpu::PowerPreference::HighPerformance,
    };
    let fallback = args.bool_field("forceFallbackAdapter").unwrap_or(false);
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: power,
            compatible_surface: None,
            force_fallback_adapter: fallback,
            apply_limit_buckets: false,
        })
        .await
        .map_err(|e| format!("request_adapter failed: {e}"))?;
    let backend_static: &'static str = match adapter.get_info().backend {
        wgpu::Backend::Vulkan => "wgpu-vulkan",
        wgpu::Backend::Metal => "wgpu-metal",
        wgpu::Backend::Gl => "wgpu-gl",
        wgpu::Backend::BrowserWebGpu => "wgpu-webgpu",
        wgpu::Backend::Dx12 => "wgpu-dx12",
        _ => "wgpu-other",
    };
    let features = adapter.features();
    let limits = adapter.limits();
    let info = adapter.get_info();
    let id = register(Box::new(IdlAdapter { adapter, backend: backend_static }), Kind::Adapter);
    Ok(ok_response(|w| {
        w.begin_dict(4);
        w.kv_handle("adapter", id);
        w.key("features");
        let names = idl_features::available_feature_names(features);
        w.begin_list(names.len());
        for n in &names {
            w.str(n);
        }
        w.key("limits");
        write_limits(w, &limits);
        w.key("info");
        write_info(w, &info, backend_static);
    }))
}

async fn op_adapter_request_device_async(args: &Val) -> Result<Vec<u8>, String> {
    let adapter_h = args.handle_field("adapter").ok_or("requestDevice: missing adapter")?;
    let adapter = unsafe { get::<IdlAdapter>(adapter_h, Kind::Adapter)? };
    let mut required_names: Vec<String> = Vec::new();
    if let Some(list) = args.field("requiredFeatures").and_then(|v| v.as_list()) {
        for f in list {
            if let Some(s) = f.as_str() {
                required_names.push(s.to_string());
            }
        }
    }
    let required = idl_features::resolve_required_features(adapter.adapter.features(), &required_names)?;
    let mut limits = adapter.adapter.limits();
    apply_required_limits(&mut limits, args.field("requiredLimits"))?;
    let (device, queue) = adapter
        .adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("kmp-wgpu-idl-device"),
            required_features: required,
            required_limits: limits.clone(),
            memory_hints: Default::default(),
            trace: Default::default(),
            experimental_features: Default::default(),
        })
        .await
        .map_err(|e| format!("requestDevice failed: {e}"))?;
    let lost_info: std::sync::Arc<Mutex<Option<(String, String)>>> = std::sync::Arc::new(Mutex::new(None));
    let uncaptured: std::sync::Arc<Mutex<Vec<(String, String)>>> = std::sync::Arc::new(Mutex::new(Vec::new()));
    {
        let l = lost_info.clone();
        device.set_device_lost_callback(move |reason, msg| {
            let r = match reason {
                wgpu::DeviceLostReason::Destroyed => "destroyed",
                _ => "unknown",
            };
            *l.lock().unwrap_or_else(|e| e.into_inner()) = Some((r.to_string(), msg));
        });
        let u = uncaptured.clone();
        let handler: std::sync::Arc<dyn wgpu::UncapturedErrorHandler> = std::sync::Arc::new(move |err: wgpu::Error| {
            let (ty, msg) = wgpu_error_parts(&err);
            u.lock().unwrap_or_else(|e| e.into_inner()).push((ty.to_string(), msg));
        });
        device.on_uncaptured_error(handler);
    }
    let info = adapter.adapter.get_info();
    let actual_limits = device.limits();
    let actual_features = device.features();
    let backend = adapter.backend;
    let timestamp_period_ns = queue.get_timestamp_period();
    let id = register(
        Box::new(IdlDevice {
            adapter: adapter.adapter.clone(),
            device,
            queue,
            backend,
            info: info.clone(),
            adapter_features: adapter.adapter.features(),
            features: actual_features,
            limits: actual_limits.clone(),
            error_scopes: RefCell::new(Vec::new()),
            lost_info,
            uncaptured,
        }),
        Kind::Device,
    );
    Ok(ok_response(|w| {
        w.begin_dict(2);
        w.kv_handle("device", id);
        w.key("caps");
        write_caps(w, actual_features, &actual_limits, &info, backend, timestamp_period_ns);
    }))
}

async fn op_buffer_map_read_async(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("mapRead: missing device")?;
    let _dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let buf_h = args.handle_field("buffer").ok_or("mapRead: missing buffer")?;
    let buf = unsafe { get::<wgpu::Buffer>(buf_h, Kind::Buffer)? };
    let mode = cv::map_mode(args.u32_field("mode").unwrap_or(1))?;
    let offset = args.u64_field("offset").unwrap_or(0);
    let size = args.u64_field("size");
    let end = size.map(|s| offset + s).unwrap_or(buf.size());
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        MAP_RESOLVER.with(|c| *c.borrow_mut() = Some(resolve));
    });
    buf.slice(offset..end).map_async(mode, move |res| {
        if let Err(e) = res {
            MAP_ERROR.with(|c| *c.borrow_mut() = Some(format!("mapAsync failed: {e}")));
        }
        MAP_RESOLVER.with(|c| {
            if let Some(f) = c.borrow_mut().take() {
                let _ = f.call0(&wasm_bindgen::JsValue::UNDEFINED);
            }
        });
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    if let Some(err) = MAP_ERROR.with(|c| c.borrow_mut().take()) {
        return Err(err);
    }
    let view = buf
        .slice(offset..end)
        .get_mapped_range()
        .map_err(|e| format!("getMappedRange failed: {e}"))?;
    let bytes = view.to_vec();
    drop(view);
    buf.unmap();
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.key("bytes");
        w.bytes(&bytes);
    }))
}

async fn op_shader_get_compilation_info_async(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("module").ok_or("getCompilationInfo: missing module")?;
    let module = unsafe { get::<wgpu::ShaderModule>(h, Kind::ShaderModule)? };
    let info = module.get_compilation_info().await;
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.key("messages");
        w.begin_list(info.messages.len());
        for m in &info.messages {
            w.begin_dict(6);
            w.kv_str("message", &m.message);
            let ty = match m.message_type {
                wgpu::CompilationMessageType::Error => "error",
                wgpu::CompilationMessageType::Warning => "warning",
                wgpu::CompilationMessageType::Info => "info",
            };
            w.kv_str("type", ty);
            let (ln, lp, off, len) = match &m.location {
                Some(loc) => (loc.line_number as u64, loc.line_position as u64, loc.offset as u64, loc.length as u64),
                None => (0, 0, 0, 0),
            };
            w.kv_u64("lineNum", ln);
            w.kv_u64("linePos", lp);
            w.kv_u64("offset", off);
            w.kv_u64("length", len);
        }
    }))
}

async fn op_pop_error_scope_async(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("device").ok_or("popErrorScope: missing device")?;
    let dev = unsafe { get::<IdlDevice>(h, Kind::Device)? };
    let guard = {
        let mut stack = dev.error_scopes.borrow_mut();
        stack.pop().ok_or("popErrorScope: error scope stack is empty")?
    };
    let err = guard.pop().await;
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.key("error");
        match err {
            None => w.null(),
            Some(e) => {
                let (ty, msg) = match &e {
                    wgpu::Error::Validation { description, .. } => ("validation", description.clone()),
                    wgpu::Error::OutOfMemory { .. } => ("out-of-memory", "out of memory".to_string()),
                    wgpu::Error::Internal { description, .. } => ("internal", description.clone()),
                };
                w.begin_dict(2);
                w.kv_str("type", ty);
                w.kv_str("message", &msg);
            }
        }
    }))
}

async fn op_queue_on_submitted_work_done_async(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("onSubmittedWorkDone: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        DONE_RESOLVER.with(|c| *c.borrow_mut() = Some(resolve));
    });
    dev.queue.on_submitted_work_done(|| {
        DONE_RESOLVER.with(|c| {
            if let Some(f) = c.borrow_mut().take() {
                let _ = f.call0(&wasm_bindgen::JsValue::UNDEFINED);
            }
        });
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn register_canvas_from_web(
    canvas: web_sys::HtmlCanvasElement,
    width: u32,
    height: u32,
) -> Result<u64, String> {
    let target = wgpu::SurfaceTarget::Canvas(canvas);
    let surface = idl_instance()
        .create_surface(target)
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
