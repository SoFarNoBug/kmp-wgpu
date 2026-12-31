use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn op_request_adapter(args: &Val) -> Result<Vec<u8>, String> {
    #[cfg(target_arch = "wasm32")]
    { return Err("requestAdapter: use kmp_wgpu_idl_call_async on wasm32".into()); }
    let instance = idl_instance();
    let power = match args.str_field("powerPreference") {
        Some(p) => cv::power_preference(p)?,
        None => wgpu::PowerPreference::HighPerformance,
    };
    let fallback = args.bool_field("forceFallbackAdapter").unwrap_or(false);
    let adapter = block_on_native(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: power,
        compatible_surface: None,
        force_fallback_adapter: fallback,
        apply_limit_buckets: false,
    }))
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

pub(super) fn apply_required_limits(limits: &mut wgpu::Limits, val: Option<&Val>) -> Result<(), String> {
    let Some(v) = val else { return Ok(()) };
    if let Val::Null = v {
        return Ok(());
    }
    let entries = match v {
        Val::Dict(d) => d,
        _ => return Err("requiredLimits must be a dictionary".into()),
    };
    for (key, val) in entries {
        let Some(n) = val.as_u64() else { continue };
        match key.as_str() {
            "maxTextureDimension1D" => limits.max_texture_dimension_1d = n as u32,
            "maxTextureDimension2D" => limits.max_texture_dimension_2d = n as u32,
            "maxTextureDimension3D" => limits.max_texture_dimension_3d = n as u32,
            "maxTextureArrayLayers" => limits.max_texture_array_layers = n as u32,
            "maxBindGroups" => limits.max_bind_groups = n as u32,
            "maxBindGroupsPlusVertexBuffers" => limits.max_bind_groups_plus_vertex_buffers = n as u32,
            "maxImmediateSize" => limits.max_immediate_size = n as u32,
            "maxBindingsPerBindGroup" => limits.max_bindings_per_bind_group = n as u32,
            "maxDynamicUniformBuffersPerPipelineLayout" => limits.max_dynamic_uniform_buffers_per_pipeline_layout = n as u32,
            "maxDynamicStorageBuffersPerPipelineLayout" => limits.max_dynamic_storage_buffers_per_pipeline_layout = n as u32,
            "maxSampledTexturesPerShaderStage" => limits.max_sampled_textures_per_shader_stage = n as u32,
            "maxSamplersPerShaderStage" => limits.max_samplers_per_shader_stage = n as u32,
            "maxStorageBuffersPerShaderStage" => limits.max_storage_buffers_per_shader_stage = n as u32,
            "maxStorageTexturesPerShaderStage" => limits.max_storage_textures_per_shader_stage = n as u32,
            "maxUniformBuffersPerShaderStage" => limits.max_uniform_buffers_per_shader_stage = n as u32,
            "maxUniformBufferBindingSize" => limits.max_uniform_buffer_binding_size = n,
            "maxStorageBufferBindingSize" => limits.max_storage_buffer_binding_size = n,
            "maxVertexBuffers" => limits.max_vertex_buffers = n as u32,
            "maxBufferSize" => limits.max_buffer_size = n,
            "maxVertexAttributes" => limits.max_vertex_attributes = n as u32,
            "maxVertexBufferArrayStride" => limits.max_vertex_buffer_array_stride = n as u32,
            "maxInterStageShaderVariables" => limits.max_inter_stage_shader_variables = n as u32,
            "maxColorAttachments" => limits.max_color_attachments = n as u32,
            "maxColorAttachmentBytesPerSample" => limits.max_color_attachment_bytes_per_sample = n as u32,
            "maxComputeWorkgroupStorageSize" => limits.max_compute_workgroup_storage_size = n as u32,
            "maxComputeInvocationsPerWorkgroup" => limits.max_compute_invocations_per_workgroup = n as u32,
            "maxComputeWorkgroupSizeX" => limits.max_compute_workgroup_size_x = n as u32,
            "maxComputeWorkgroupSizeY" => limits.max_compute_workgroup_size_y = n as u32,
            "maxComputeWorkgroupSizeZ" => limits.max_compute_workgroup_size_z = n as u32,
            "maxComputeWorkgroupsPerDimension" => limits.max_compute_workgroups_per_dimension = n as u32,
            _ => return Err(format!("unsupported required limit: {key}")),
        }
    }
    Ok(())
}

pub(super) fn op_adapter_request_device(args: &Val) -> Result<Vec<u8>, String> {
    #[cfg(target_arch = "wasm32")]
    { return Err("requestDevice: use kmp_wgpu_idl_call_async on wasm32".into()); }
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
    let (device, queue) = block_on_native(adapter.adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("kmp-wgpu-idl-device"),
        required_features: required,
        required_limits: limits.clone(),
        memory_hints: Default::default(),
        trace: Default::default(),
        experimental_features: Default::default(),
    }))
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

pub(super) fn op_device_caps(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("deviceCaps: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    Ok(ok_response(|w| {
        write_caps(w, dev.features, &dev.limits, &dev.info, dev.backend, dev.queue.get_timestamp_period())
    }))
}
