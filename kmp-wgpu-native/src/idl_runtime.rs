//! 0.9 IDL runtime dispatcher (ADR 0011): generic TLV op dispatch onto wgpu 30.
//!
//! Vertical slice implemented here: adapter/device, buffers, textures, samplers,
//! shader modules, bind group layouts/groups, pipeline layouts, compute pipelines,
//! command encoder with compute pass / copies, queue submit/write/map.
//! Render pipeline/pass and render bundles are layered on the same registry next.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub const OP_REQUEST_ADAPTER: u32 = 1;
pub const OP_ADAPTER_REQUEST_DEVICE: u32 = 2;
pub const OP_DEVICE_CAPS: u32 = 4;

pub const OP_CREATE_BUFFER: u32 = 10;
pub const OP_DESTROY_BUFFER: u32 = 11;
pub const OP_BUFFER_MAP_READ: u32 = 12;
pub const OP_BUFFER_UNMAP: u32 = 13;

pub const OP_CREATE_TEXTURE: u32 = 20;
pub const OP_DESTROY_TEXTURE: u32 = 21;
pub const OP_CREATE_TEXTURE_VIEW: u32 = 22;
pub const OP_DESTROY_TEXTURE_VIEW: u32 = 23;
pub const OP_CREATE_SAMPLER: u32 = 24;
pub const OP_DESTROY_SAMPLER: u32 = 25;

pub const OP_CREATE_SHADER_MODULE: u32 = 26;
pub const OP_DESTROY_SHADER_MODULE: u32 = 27;
pub const OP_SHADER_GET_COMPILATION_INFO: u32 = 28;

pub const OP_CREATE_BGL: u32 = 30;
pub const OP_DESTROY_BGL: u32 = 31;
pub const OP_CREATE_PIPELINE_LAYOUT: u32 = 32;
pub const OP_DESTROY_PIPELINE_LAYOUT: u32 = 33;
pub const OP_CREATE_BIND_GROUP: u32 = 34;
pub const OP_DESTROY_BIND_GROUP: u32 = 35;
pub const OP_CREATE_COMPUTE_PIPELINE: u32 = 36;
pub const OP_DESTROY_COMPUTE_PIPELINE: u32 = 37;
pub const OP_CREATE_QUERY_SET: u32 = 40;
pub const OP_DESTROY_QUERY_SET: u32 = 41;
pub const OP_IMPORT_EXTERNAL_TEXTURE: u32 = 42;

pub const OP_QUEUE_WRITE_BUFFER: u32 = 60;
pub const OP_QUEUE_WRITE_TEXTURE: u32 = 61;
pub const OP_QUEUE_SUBMIT: u32 = 62;
pub const OP_QUEUE_ON_SUBMITTED_WORK_DONE: u32 = 63;

pub const OP_ENCODER_CREATE: u32 = 70;
pub const OP_ENCODER_FINISH: u32 = 71;
pub const OP_ENCODER_BEGIN_COMPUTE_PASS: u32 = 72;
pub const OP_ENCODER_BEGIN_RENDER_PASS: u32 = 73;
pub const OP_ENCODER_COPY_BUFFER_TO_BUFFER: u32 = 74;
pub const OP_ENCODER_COPY_BUFFER_TO_TEXTURE: u32 = 75;
pub const OP_ENCODER_COPY_TEXTURE_TO_BUFFER: u32 = 76;
pub const OP_ENCODER_COPY_TEXTURE_TO_TEXTURE: u32 = 77;
pub const OP_ENCODER_CLEAR_BUFFER: u32 = 78;
pub const OP_ENCODER_RESOLVE_QUERY_SET: u32 = 79;

pub const OP_PASS_SET_PIPELINE: u32 = 80;
pub const OP_PASS_SET_BIND_GROUP: u32 = 81;
pub const OP_PASS_DISPATCH: u32 = 82;
pub const OP_PASS_DISPATCH_INDIRECT: u32 = 83;
pub const OP_PASS_END: u32 = 84;
pub const OP_PASS_PUSH_DEBUG_GROUP: u32 = 85;
pub const OP_PASS_POP_DEBUG_GROUP: u32 = 86;
pub const OP_PASS_INSERT_DEBUG_MARKER: u32 = 87;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Adapter,
    Device,
    Buffer,
    Texture,
    TextureView,
    Sampler,
    ShaderModule,
    Bgl,
    PipelineLayout,
    BindGroup,
    ComputePipeline,
    QuerySet,
    Encoder,
    CommandBuffer,
}

static KINDS: Mutex<Option<HashMap<u64, Kind>>> = Mutex::new(None);

fn with_kinds<R>(f: impl FnOnce(&mut HashMap<u64, Kind>) -> R) -> R {
    let mut g = KINDS.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = Some(HashMap::new());
    }
    f(g.as_mut().unwrap())
}

fn register<T>(boxed: Box<T>, kind: Kind) -> u64 {
    let h = Box::into_raw(boxed) as u64;
    with_kinds(|m| {
        m.insert(h, kind);
    });
    h
}

unsafe fn get<'a, T>(h: u64, kind: Kind) -> Result<&'a T, String> {
    let k = with_kinds(|m| m.get(&h).copied());
    if k != Some(kind) {
        return Err(format!("bad {:?} handle {h}", kind));
    }
    Ok(&*(h as *const T))
}

unsafe fn take<T>(h: u64, kind: Kind) -> Result<Box<T>, String> {
    let k = with_kinds(|m| m.remove(&h));
    if k != Some(kind) {
        return Err(format!("bad {:?} handle {h}", kind));
    }
    Ok(Box::from_raw(h as *mut T))
}

struct IdlAdapter {
    adapter: wgpu::Adapter,
    backend: &'static str,
}

struct IdlDevice {
    device: wgpu::Device,
    queue: wgpu::Queue,
    backend: &'static str,
    info: wgpu::AdapterInfo,
    adapter_features: wgpu::Features,
    features: wgpu::Features,
    limits: wgpu::Limits,
}

struct IdlEncoder {
    device: u64,
    cmds: Vec<EncCmd>,
    open_compute: Option<ComputePassData>,
}

#[derive(Default)]
struct ComputePassData {
    timestamp_writes: Option<TimestampWritesData>,
    cmds: Vec<ComputeCmd>,
}

#[derive(Clone, Default)]
struct TimestampWritesData {
    query_set: u64,
    begin: Option<u32>,
    end: Option<u32>,
}

enum EncCmd {
    BeginComputePass(ComputePassData),
    BeginRenderPass(RenderPassData),
    CopyBufferToBuffer {
        src: u64,
        src_offset: u64,
        dst: u64,
        dst_offset: u64,
        size: Option<u64>,
    },
    CopyBufferToTexture {
        src: TexelCopyBufferInfoData,
        dst: TexelCopyTextureInfoData,
        size: [u32; 3],
    },
    CopyTextureToBuffer {
        src: TexelCopyTextureInfoData,
        dst: TexelCopyBufferInfoData,
        size: [u32; 3],
    },
    CopyTextureToTexture {
        src: TexelCopyTextureInfoData,
        dst: TexelCopyTextureInfoData,
        size: [u32; 3],
    },
    ClearBuffer {
        buffer: u64,
        offset: u64,
        size: Option<u64>,
    },
    ResolveQuerySet {
        query_set: u64,
        first_query: u32,
        query_count: u32,
        destination: u64,
        destination_offset: u64,
    },
}

enum ComputeCmd {
    SetPipeline(u64),
    SetBindGroup {
        index: u32,
        group: Option<u64>,
        dynamic_offsets: Vec<u32>,
    },
    Dispatch(u32, u32, u32),
    DispatchIndirect { buffer: u64, offset: u64 },
    PushDebugGroup(String),
    PopDebugGroup,
    InsertDebugMarker(String),
    End,
}

struct RenderCmd {
    kind: u8,
}

struct RenderPassData {
    desc: Val,
    cmds: Vec<RenderCmd>,
}

#[derive(Clone)]
struct TexelCopyBufferInfoData {
    buffer: u64,
    offset: u64,
    bytes_per_row: Option<u32>,
    rows_per_image: Option<u32>,
}

#[derive(Clone)]
struct TexelCopyTextureInfoData {
    texture: u64,
    mip_level: u32,
    origin: [u32; 3],
    aspect: wgpu::TextureAspect,
}

fn parse_vec3_u32(v: Option<&Val>, default: [u32; 3]) -> [u32; 3] {
    match v {
        None => default,
        Some(Val::Null) => default,
        Some(val) => {
            if let Some(list) = val.as_list() {
                let mut out = default;
                for (i, item) in list.iter().take(3).enumerate() {
                    out[i] = item.as_u32().unwrap_or(default[i]);
                }
                out
            } else {
                [
                    val.u32_field("width").or_else(|| val.u32_field("x")).unwrap_or(default[0]),
                    val.u32_field("height").or_else(|| val.u32_field("y")).unwrap_or(default[1]),
                    val.u32_field("depthOrArrayLayers").or_else(|| val.u32_field("z")).unwrap_or(default[2]),
                ]
            }
        }
    }
}

fn parse_texel_copy_buffer(v: &Val) -> Result<TexelCopyBufferInfoData, String> {
    Ok(TexelCopyBufferInfoData {
        buffer: v.handle_field("buffer").ok_or("copy buffer: missing buffer")?,
        offset: v.u64_field("offset").unwrap_or(0),
        bytes_per_row: v.u32_field("bytesPerRow"),
        rows_per_image: v.u32_field("rowsPerImage"),
    })
}

fn parse_texel_copy_texture(v: &Val) -> Result<TexelCopyTextureInfoData, String> {
    Ok(TexelCopyTextureInfoData {
        texture: v.handle_field("texture").ok_or("copy texture: missing texture")?,
        mip_level: v.u32_field("mipLevel").unwrap_or(0),
        origin: parse_vec3_u32(v.field("origin"), [0, 0, 0]),
        aspect: cv::texture_aspect(v.str_field("aspect").unwrap_or("all"))?,
    })
}

struct PendingError(String);

fn ok_response(f: impl FnOnce(&mut Writer)) -> Vec<u8> {
    let mut w = Writer::new();
    w.begin_dict(1);
    w.key("ok");
    f(&mut w);
    w.into_bytes()
}

fn err_response(msg: &str) -> Vec<u8> {
    let mut w = Writer::new();
    w.begin_dict(1);
    w.kv_str("err", msg);
    w.into_bytes()
}

fn write_limits(w: &mut Writer, limits: &wgpu::Limits) {
    w.begin_dict(18);
    w.kv_u64("maxTextureDimension1D", limits.max_texture_dimension_1d as u64);
    w.kv_u64("maxTextureDimension2D", limits.max_texture_dimension_2d as u64);
    w.kv_u64("maxTextureDimension3D", limits.max_texture_dimension_3d as u64);
    w.kv_u64("maxTextureArrayLayers", limits.max_texture_array_layers as u64);
    w.kv_u64("maxBindGroups", limits.max_bind_groups as u64);
    w.kv_u64("maxBindGroupsPlusVertexBuffers", limits.max_bind_groups_plus_vertex_buffers as u64);
    w.kv_u64("maxImmediateSize", limits.max_immediate_size as u64);
    w.kv_u64("maxBindingsPerBindGroup", limits.max_bindings_per_bind_group as u64);
    w.kv_u64("maxDynamicUniformBuffersPerPipelineLayout", limits.max_dynamic_uniform_buffers_per_pipeline_layout as u64);
    w.kv_u64("maxDynamicStorageBuffersPerPipelineLayout", limits.max_dynamic_storage_buffers_per_pipeline_layout as u64);
    w.kv_u64("maxSampledTexturesPerShaderStage", limits.max_sampled_textures_per_shader_stage as u64);
    w.kv_u64("maxSamplersPerShaderStage", limits.max_samplers_per_shader_stage as u64);
    w.kv_u64("maxStorageBuffersPerShaderStage", limits.max_storage_buffers_per_shader_stage as u64);
    w.kv_u64("maxStorageTexturesPerShaderStage", limits.max_storage_textures_per_shader_stage as u64);
    w.kv_u64("maxUniformBuffersPerShaderStage", limits.max_uniform_buffers_per_shader_stage as u64);
    w.kv_u64("maxUniformBufferBindingSize", limits.max_uniform_buffer_binding_size as u64);
    w.kv_u64("maxStorageBufferBindingSize", limits.max_storage_buffer_binding_size as u64);
    w.kv_u64("maxBufferSize", limits.max_buffer_size as u64);
}

fn write_info(w: &mut Writer, info: &wgpu::AdapterInfo, backend: &str) {
    w.begin_dict(7);
    w.kv_str("vendor", &info.vendor.to_string());
    w.kv_str("architecture", &info.driver);
    w.kv_str("device", &info.device.to_string());
    w.kv_str("description", &info.driver_info);
    w.kv_str("backend", backend);
    w.key("isFallbackAdapter");
    w.bool(info.device_type == wgpu::DeviceType::Cpu);
    w.kv_str("backendId", backend);
}

fn write_caps(w: &mut Writer, features: wgpu::Features, limits: &wgpu::Limits, info: &wgpu::AdapterInfo, backend: &str) {
    w.begin_dict(3);
    w.key("features");
    let names = idl_features::available_feature_names(features);
    w.begin_list(names.len());
    for n in &names {
        w.str(n);
    }
    w.key("limits");
    write_limits(w, limits);
    w.key("info");
    write_info(w, info, backend);
}

fn new_headless_instance() -> wgpu::Instance {
    #[cfg(target_os = "android")]
    {
        let mut desc = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(
            crate::compute_readback::AndroidDisplayOwner,
        ));
        desc.backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;
        wgpu::Instance::new(desc)
    }
    #[cfg(target_env = "ohos")]
    {
        let mut desc = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(
            crate::compute_readback::OhosDisplayOwner,
        ));
        desc.backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;
        wgpu::Instance::new(desc)
    }
    #[cfg(target_os = "ios")]
    {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::METAL;
        wgpu::Instance::new(desc)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL;
        wgpu::Instance::new(desc)
    }
    #[cfg(all(
        not(target_os = "android"),
        not(target_env = "ohos"),
        not(target_os = "ios"),
        not(target_arch = "wasm32")
    ))]
    {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::all();
        wgpu::Instance::new(desc)
    }
}

fn op_request_adapter(args: &Val) -> Result<Vec<u8>, String> {
    let instance = new_headless_instance();
    let power = match args.str_field("powerPreference") {
        Some(p) => cv::power_preference(p)?,
        None => wgpu::PowerPreference::HighPerformance,
    };
    let fallback = args.bool_field("forceFallbackAdapter").unwrap_or(false);
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: power,
        compatible_surface: None,
        force_fallback_adapter: fallback,
        apply_limit_buckets: false,
    }))
    .map_err(|e| format!("request_adapter failed: {e}"))?;
    let backend = crate::fullscreen_pass::backend_label(adapter.get_info().backend).to_string();
    let backend_static: &'static str = match backend.as_str() {
        "wgpu-vulkan" => "wgpu-vulkan",
        "wgpu-metal" => "wgpu-metal",
        "wgpu-gl" => "wgpu-gl",
        "wgpu-webgpu" => "wgpu-webgpu",
        "wgpu-dx12" => "wgpu-dx12",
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

fn apply_required_limits(limits: &mut wgpu::Limits, val: Option<&Val>) -> Result<(), String> {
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

fn op_adapter_request_device(args: &Val) -> Result<Vec<u8>, String> {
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
    let (device, queue) = pollster::block_on(adapter.adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("kmp-wgpu-idl-device"),
        required_features: required,
        required_limits: limits.clone(),
        memory_hints: Default::default(),
        trace: Default::default(),
        experimental_features: Default::default(),
    }))
    .map_err(|e| format!("requestDevice failed: {e}"))?;
    let info = adapter.adapter.get_info();
    let actual_limits = device.limits();
    let actual_features = device.features();
    let backend = adapter.backend;
    let id = register(
        Box::new(IdlDevice {
            device,
            queue,
            backend,
            info: info.clone(),
            adapter_features: adapter.adapter.features(),
            features: actual_features,
            limits: actual_limits.clone(),
        }),
        Kind::Device,
    );
    Ok(ok_response(|w| {
        w.begin_dict(2);
        w.kv_handle("device", id);
        w.key("caps");
        write_caps(w, actual_features, &actual_limits, &info, backend);
    }))
}

fn op_device_caps(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("deviceCaps: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    Ok(ok_response(|w| {
        write_caps(w, dev.features, &dev.limits, &dev.info, dev.backend)
    }))
}

fn op_create_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createBuffer: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createBuffer: missing descriptor")?;
    let size = desc.u64_field("size").ok_or("createBuffer: size")?;
    let usage = cv::buffer_usage(desc.u32_field("usage").unwrap_or(0));
    let mapped_at_creation = desc.bool_field("mappedAtCreation").unwrap_or(false);
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-buffer").to_string();
    let buffer = dev.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(&label),
        size,
        usage,
        mapped_at_creation,
    });
    let id = register(Box::new(buffer), Kind::Buffer);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("buffer", id);
    }))
}

fn op_destroy_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("buffer").ok_or("destroyBuffer: missing buffer")?;
    let buf = unsafe { take::<wgpu::Buffer>(h, Kind::Buffer)? };
    buf.destroy();
    Ok(ok_response(|w| {
        w.begin_dict(0);
    }))
}

fn op_buffer_map_read(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("mapRead: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let buf_h = args.handle_field("buffer").ok_or("mapRead: missing buffer")?;
    let buf = unsafe { get::<wgpu::Buffer>(buf_h, Kind::Buffer)? };
    let mode = cv::map_mode(args.u32_field("mode").unwrap_or(1))?;
    let offset = args.u64_field("offset").unwrap_or(0);
    let size = args.u64_field("size");
    let end = size.map(|s| offset + s).unwrap_or(buf.size());
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    buf.slice(offset..end).map_async(mode, move |res| {
        let _ = tx.send(res.map_err(|e| format!("mapAsync failed: {e}")));
    });
    let res = pollster::block_on(async {
        let _ = dev.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
        rx.recv().map_err(|_| "mapAsync callback dropped".to_string())?
    });
    if let Err(e) = res {
        return Err(e);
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

fn op_buffer_unmap(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("buffer").ok_or("unmap: missing buffer")?;
    let buf = unsafe { get::<wgpu::Buffer>(h, Kind::Buffer)? };
    buf.unmap();
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_create_texture(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createTexture: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createTexture: missing descriptor")?;
    let size = parse_vec3_u32(desc.field("size"), [1, 1, 1]);
    let format = cv::texture_format(desc.str_field("format").ok_or("createTexture: format")?)?;
    let usage = cv::texture_usage(desc.u32_field("usage").unwrap_or(0));
    let mip = desc.u32_field("mipLevelCount").unwrap_or(1);
    let sample = desc.u32_field("sampleCount").unwrap_or(1);
    let dimension = cv::texture_dimension(desc.str_field("dimension").unwrap_or("2d"))?;
    let mut view_formats = Vec::new();
    if let Some(list) = desc.field("viewFormats").and_then(|v| v.as_list()) {
        for f in list {
            if let Some(s) = f.as_str() {
                view_formats.push(cv::texture_format(s)?);
            }
        }
    }
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-texture").to_string();
    let texture = dev.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(&label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: size[2].max(1),
        },
        mip_level_count: mip.max(1),
        sample_count: sample.max(1),
        dimension,
        format,
        usage,
        view_formats: &view_formats,
    });
    let id = register(Box::new(texture), Kind::Texture);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("texture", id);
    }))
}

fn op_destroy_texture(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("texture").ok_or("destroyTexture: missing texture")?;
    let tex = unsafe { take::<wgpu::Texture>(h, Kind::Texture)? };
    tex.destroy();
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_create_texture_view(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createView: missing device")?;
    let _dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let tex_h = args.handle_field("texture").ok_or("createView: missing texture")?;
    let tex = unsafe { get::<wgpu::Texture>(tex_h, Kind::Texture)? };
    let desc = args.field("descriptor");
    let mut d = wgpu::TextureViewDescriptor::default();
    let mut format_opt: Option<wgpu::TextureFormat> = None;
    let mut dim_opt: Option<wgpu::TextureViewDimension> = None;
    let mut usage_opt: Option<wgpu::TextureUsages> = None;
    let mut base_mip = 0u32;
    let mut mip_count: Option<u32> = None;
    let mut base_layer = 0u32;
    let mut layer_count: Option<u32> = None;
    let mut aspect = wgpu::TextureAspect::All;
    if let Some(v) = desc {
        if let Some(s) = v.str_field("format") {
            format_opt = Some(cv::texture_format(s)?);
        }
        if let Some(s) = v.str_field("dimension") {
            dim_opt = Some(cv::texture_view_dimension(s)?);
        }
        if let Some(u) = v.u32_field("usage") {
            if u != 0 {
                usage_opt = Some(cv::texture_usage(u));
            }
        }
        if let Some(s) = v.str_field("aspect") {
            aspect = cv::texture_aspect(s)?;
        }
        base_mip = v.u32_field("baseMipLevel").unwrap_or(0);
        mip_count = v.u32_field("mipLevelCount");
        base_layer = v.u32_field("baseArrayLayer").unwrap_or(0);
        layer_count = v.u32_field("arrayLayerCount");
    }
    d.format = format_opt;
    d.dimension = dim_opt;
    d.usage = usage_opt;
    d.aspect = aspect;
    d.base_mip_level = base_mip;
    d.mip_level_count = mip_count;
    d.base_array_layer = base_layer;
    d.array_layer_count = layer_count;
    let view = tex.create_view(&d);
    let id = register(Box::new(view), Kind::TextureView);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("view", id);
    }))
}

fn op_destroy_texture_view(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("view").ok_or("destroyView: missing view")?;
    let _ = unsafe { take::<wgpu::TextureView>(h, Kind::TextureView)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_create_sampler(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createSampler: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor");
    let mut d = wgpu::SamplerDescriptor::default();
    let mut compare: Option<wgpu::CompareFunction> = None;
    if let Some(v) = desc {
        if let Some(s) = v.str_field("addressModeU") { d.address_mode_u = cv::address_mode(s)?; }
        if let Some(s) = v.str_field("addressModeV") { d.address_mode_v = cv::address_mode(s)?; }
        if let Some(s) = v.str_field("addressModeW") { d.address_mode_w = cv::address_mode(s)?; }
        if let Some(s) = v.str_field("magFilter") { d.mag_filter = cv::filter_mode(s)?; }
        if let Some(s) = v.str_field("minFilter") { d.min_filter = cv::filter_mode(s)?; }
        if let Some(s) = v.str_field("mipmapFilter") { d.mipmap_filter = cv::mipmap_filter_mode(s)?; }
        if let Some(f) = v.f64_field("lodMinClamp") { d.lod_min_clamp = f as f32; }
        if let Some(f) = v.f64_field("lodMaxClamp") { d.lod_max_clamp = f as f32; }
        if let Some(s) = v.str_field("compare") { compare = Some(cv::compare_function(s)?); }
        if let Some(n) = v.u32_field("maxAnisotropy") { d.anisotropy_clamp = n as u16; }
    }
    d.compare = compare;
    let sampler = dev.device.create_sampler(&d);
    let id = register(Box::new(sampler), Kind::Sampler);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("sampler", id);
    }))
}

fn op_destroy_sampler(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("sampler").ok_or("destroySampler: missing sampler")?;
    let _ = unsafe { take::<wgpu::Sampler>(h, Kind::Sampler)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_create_shader_module(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createShaderModule: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createShaderModule: missing descriptor")?;
    let code = desc.str_field("code").ok_or("createShaderModule: missing code")?;
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-shader").to_string();
    let module = dev.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(&label),
        source: wgpu::ShaderSource::Wgsl(code.into()),
    });
    let id = register(Box::new(module), Kind::ShaderModule);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("module", id);
    }))
}

fn op_destroy_shader_module(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("module").ok_or("destroyShaderModule: missing module")?;
    let _ = unsafe { take::<wgpu::ShaderModule>(h, Kind::ShaderModule)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_shader_get_compilation_info(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("module").ok_or("getCompilationInfo: missing module")?;
    let module = unsafe { get::<wgpu::ShaderModule>(h, Kind::ShaderModule)? };
    let info = pollster::block_on(module.get_compilation_info());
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

fn binding_type_from_layout_entry(
    entry: &Val,
) -> Result<wgpu::BindingType, String> {
    if let Some(buf) = entry.field("buffer") {
        let ty = match buf.str_field("type").unwrap_or("uniform") {
            "uniform" => wgpu::BufferBindingType::Uniform,
            "storage" => wgpu::BufferBindingType::Storage { read_only: false },
            "read-only-storage" => wgpu::BufferBindingType::Storage { read_only: true },
            other => return Err(format!("unsupported buffer binding type: {other}")),
        };
        let has_dynamic = buf.bool_field("hasDynamicOffset").unwrap_or(false);
        let min_size = buf.u64_field("minBindingSize").and_then(|v| if v == 0 { None } else { std::num::NonZeroU64::new(v) });
        return Ok(wgpu::BindingType::Buffer { ty, has_dynamic_offset: has_dynamic, min_binding_size: min_size });
    }
    if let Some(s) = entry.field("sampler") {
        let ty = cv::sampler_binding_type(s.str_field("type").unwrap_or("filtering"))?;
        return Ok(wgpu::BindingType::Sampler(ty));
    }
    if let Some(t) = entry.field("texture") {
        let sample_type = cv::texture_sample_type(t.str_field("sampleType").unwrap_or("float"))?;
        let view_dimension = cv::texture_view_dimension(t.str_field("viewDimension").unwrap_or("2d"))?;
        let multisampled = t.bool_field("multisampled").unwrap_or(false);
        return Ok(wgpu::BindingType::Texture { sample_type, view_dimension, multisampled });
    }
    if let Some(st) = entry.field("storageTexture") {
        let access = cv::storage_texture_access(st.str_field("access").unwrap_or("write-only"))?;
        let format = cv::texture_format(st.str_field("format").ok_or("storageTexture: missing format")?)?;
        let view_dimension = cv::texture_view_dimension(st.str_field("viewDimension").unwrap_or("2d"))?;
        return Ok(wgpu::BindingType::StorageTexture { access, format, view_dimension });
    }
    if entry.field("externalTexture").is_some() {
        return Err("externalTexture binding is not supported on this backend".into());
    }
    Err("BGL entry has no buffer/sampler/texture/storageTexture".into())
}

fn op_create_bgl(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createBindGroupLayout: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createBindGroupLayout: missing descriptor")?;
    let entries_val = desc.field("entries").and_then(|v| v.as_list()).ok_or("BGL: missing entries")?;
    let mut entries = Vec::with_capacity(entries_val.len());
    for e in entries_val {
        let binding = e.u32_field("binding").ok_or("BGL entry: binding")?;
        let visibility = cv::shader_stage(e.u32_field("visibility").unwrap_or(0));
        let ty = binding_type_from_layout_entry(e)?;
        entries.push(wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None });
    }
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-bgl").to_string();
    let bgl = dev.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(&label),
        entries: &entries,
    });
    let id = register(Box::new(bgl), Kind::Bgl);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("layout", id);
    }))
}

fn op_destroy_bgl(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("layout").ok_or("destroyBindGroupLayout: missing layout")?;
    let _ = unsafe { take::<wgpu::BindGroupLayout>(h, Kind::Bgl)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_create_pipeline_layout(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createPipelineLayout: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createPipelineLayout: missing descriptor")?;
    let list = desc.field("bindGroupLayouts").and_then(|v| v.as_list()).ok_or("PipelineLayout: missing bindGroupLayouts")?;
    let mut layouts: Vec<Option<&wgpu::BindGroupLayout>> = Vec::with_capacity(list.len());
    for item in list {
        match item {
            Val::Null => layouts.push(None),
            Val::Handle(h) => {
                layouts.push(Some(unsafe { get::<wgpu::BindGroupLayout>(*h, Kind::Bgl)? }));
            }
            other => {
                let h = other.handle_field("handle").ok_or("PipelineLayout: bad layout handle")?;
                layouts.push(Some(unsafe { get::<wgpu::BindGroupLayout>(h, Kind::Bgl)? }));
            }
        }
    }
    let immediate_size = desc.u32_field("immediateSize").unwrap_or(0);
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-layout").to_string();
    let layout = dev.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(&label),
        bind_group_layouts: &layouts,
        immediate_size,
    });
    let id = register(Box::new(layout), Kind::PipelineLayout);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("layout", id);
    }))
}

fn op_destroy_pipeline_layout(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("layout").ok_or("destroyPipelineLayout: missing layout")?;
    let _ = unsafe { take::<wgpu::PipelineLayout>(h, Kind::PipelineLayout)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

enum BindingOwned<'a> {
    Buffer(wgpu::BufferBinding<'a>),
    Sampler(&'a wgpu::Sampler),
    TextureView(&'a wgpu::TextureView),
    OwnedView(wgpu::TextureView),
}

fn op_create_bind_group(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createBindGroup: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createBindGroup: missing descriptor")?;
    let layout_h = desc.handle_field("layout").ok_or("createBindGroup: missing layout")?;
    let layout = unsafe { get::<wgpu::BindGroupLayout>(layout_h, Kind::Bgl)? };
    let entries_val = desc.field("entries").and_then(|v| v.as_list()).ok_or("createBindGroup: missing entries")?;
    let mut owned: Vec<(u32, BindingOwned)> = Vec::with_capacity(entries_val.len());
    for e in entries_val {
        let binding = e.u32_field("binding").ok_or("BindGroup entry: binding")?;
        let res = e.field("resource").ok_or("BindGroup entry: resource")?;
        // GPUBufferBinding / plain handle shapes: {kind, handle} or {buffer, offset, size}
        if let Some(buf_binding) = res.field("buffer") {
            // Encoder writes GPUBufferBinding flattened fields directly: {buffer: handle, offset, size}
            let buf_handle = match buf_binding {
                Val::Handle(h) => Some(*h),
                other => other.handle_field("handle"),
            }
            .ok_or("BindGroup buffer binding: missing buffer handle")?;
            let buffer = unsafe { get::<wgpu::Buffer>(buf_handle, Kind::Buffer)? };
            let offset = res.u64_field("offset").unwrap_or(0);
            let size = res.u64_field("size").and_then(|s| if s == 0 { None } else { std::num::NonZeroU64::new(s) });
            owned.push((binding, BindingOwned::Buffer(wgpu::BufferBinding { buffer, offset, size })));
            continue;
        }
        let kind = res.str_field("kind").ok_or("BindGroup entry: missing resource kind")?;
        let h = res.handle_field("handle").ok_or("BindGroup entry: missing resource handle")?;
        match kind {
            "buffer" => {
                let buffer = unsafe { get::<wgpu::Buffer>(h, Kind::Buffer)? };
                owned.push((binding, BindingOwned::Buffer(wgpu::BufferBinding { buffer, offset: 0, size: None })));
            }
            "sampler" => {
                let s = unsafe { get::<wgpu::Sampler>(h, Kind::Sampler)? };
                owned.push((binding, BindingOwned::Sampler(s)));
            }
            "texture_view" => {
                let v = unsafe { get::<wgpu::TextureView>(h, Kind::TextureView)? };
                owned.push((binding, BindingOwned::TextureView(v)));
            }
            "texture" => {
                let t = unsafe { get::<wgpu::Texture>(h, Kind::Texture)? };
                let v = t.create_view(&wgpu::TextureViewDescriptor::default());
                owned.push((binding, BindingOwned::OwnedView(v)));
            }
            "external_texture" => return Err("external texture is not supported on this backend".into()),
            other => return Err(format!("unsupported binding resource kind: {other}")),
        }
    }
    let mut entries: Vec<wgpu::BindGroupEntry> = Vec::with_capacity(owned.len());
    for (binding, res) in &owned {
        let resource = match res {
            BindingOwned::Buffer(b) => wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: b.buffer,
                offset: b.offset,
                size: b.size,
            }),
            BindingOwned::Sampler(s) => wgpu::BindingResource::Sampler(s),
            BindingOwned::TextureView(v) => wgpu::BindingResource::TextureView(v),
            BindingOwned::OwnedView(v) => wgpu::BindingResource::TextureView(v),
        };
        entries.push(wgpu::BindGroupEntry { binding: *binding, resource });
    }
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-bg").to_string();
    let bg = dev.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(&label),
        layout,
        entries: &entries,
    });
    let id = register(Box::new(bg), Kind::BindGroup);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("bindGroup", id);
    }))
}

fn op_destroy_bind_group(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("bindGroup").ok_or("destroyBindGroup: missing bind group")?;
    let _ = unsafe { take::<wgpu::BindGroup>(h, Kind::BindGroup)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn parse_constants(stage: &Val) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    if let Some(Val::Dict(entries)) = stage.field("constants") {
        for (k, v) in entries {
            if let Some(f) = v.as_f64() {
                out.push((k.clone(), f));
            }
        }
    }
    out
}

fn op_create_compute_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createComputePipeline: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createComputePipeline: missing descriptor")?;
    let layout_h = desc.handle_field("layout");
    let layout = match layout_h {
        Some(h) => Some(unsafe { get::<wgpu::PipelineLayout>(h, Kind::PipelineLayout)? }),
        None => None,
    };
    let compute = desc.field("compute").ok_or("compute pipeline: missing compute")?;
    let module_h = compute.handle_field("module").ok_or("compute pipeline: missing module")?;
    let module = unsafe { get::<wgpu::ShaderModule>(module_h, Kind::ShaderModule)? };
    let entry_point = compute.str_field("entryPoint");
    let constants = parse_constants(compute);
    let const_refs: Vec<(&str, f64)> = constants.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-compute").to_string();
    let pipeline = dev.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(&label),
        layout,
        module,
        entry_point,
        compilation_options: wgpu::PipelineCompilationOptions {
            constants: &const_refs,
            ..Default::default()
        },
        cache: None,
    });
    let id = register(Box::new(pipeline), Kind::ComputePipeline);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("pipeline", id);
    }))
}

fn op_destroy_compute_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("pipeline").ok_or("destroyComputePipeline: missing pipeline")?;
    let _ = unsafe { take::<wgpu::ComputePipeline>(h, Kind::ComputePipeline)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_create_query_set(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createQuerySet: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createQuerySet: missing descriptor")?;
    let ty = cv::query_type(desc.str_field("type").ok_or("createQuerySet: type")?)?;
    let count = desc.u32_field("count").ok_or("createQuerySet: count")?;
    let qs = dev.device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("kmp-wgpu-query"),
        ty,
        count,
    });
    let id = register(Box::new(qs), Kind::QuerySet);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("querySet", id);
    }))
}

fn op_destroy_query_set(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("querySet").ok_or("destroyQuerySet: missing querySet")?;
    let qs = unsafe { take::<wgpu::QuerySet>(h, Kind::QuerySet)? };
    qs.destroy();
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_import_external_texture(_args: &Val) -> Result<Vec<u8>, String> {
    Err("importExternalTexture is not supported on this backend (upstream wgpu 30 native support is DX12/Metal only and in-progress)".into())
}

fn op_queue_write_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("writeBuffer: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let buf_h = args.handle_field("buffer").ok_or("writeBuffer: missing buffer")?;
    let buf = unsafe { get::<wgpu::Buffer>(buf_h, Kind::Buffer)? };
    let offset = args.u64_field("bufferOffset").ok_or("writeBuffer: bufferOffset")?;
    let data = args.field("data").and_then(|v| v.as_bytes()).ok_or("writeBuffer: data")?;
    let data_offset = args.u64_field("dataOffset").unwrap_or(0) as usize;
    let size = args.u64_field("size").map(|s| s as usize);
    let slice_end = size.map(|s| data_offset + s).unwrap_or(data.len());
    if data_offset > data.len() || slice_end > data.len() {
        return Err("writeBuffer: data range out of bounds".into());
    }
    dev.queue.write_buffer(buf, offset, &data[data_offset..slice_end]);
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_queue_write_texture(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("writeTexture: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let dst = parse_texel_copy_texture(args.field("destination").ok_or("writeTexture: destination")?)?;
    let tex = unsafe { get::<wgpu::Texture>(dst.texture, Kind::Texture)? };
    let data = args.field("data").and_then(|v| v.as_bytes()).ok_or("writeTexture: data")?;
    let layout = args.field("dataLayout").ok_or("writeTexture: dataLayout")?;
    let size = parse_vec3_u32(args.field("size"), [1, 1, 1]);
    let bpr = layout.u32_field("bytesPerRow");
    let rpi = layout.u32_field("rowsPerImage");
    dev.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: dst.mip_level,
            origin: wgpu::Origin3d { x: dst.origin[0], y: dst.origin[1], z: dst.origin[2] },
            aspect: dst.aspect,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: layout.u64_field("offset").unwrap_or(0),
            bytes_per_row: bpr,
            rows_per_image: rpi,
        },
        wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
    );
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_queue_submit(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("submit: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let list = args.field("commandBuffers").map(|v| v.as_handles()).unwrap_or_default();
    let mut cbs = Vec::with_capacity(list.len());
    for h in &list {
        let cb = unsafe { take::<wgpu::CommandBuffer>(*h, Kind::CommandBuffer)? };
        cbs.push(*cb);
    }
    dev.queue.submit(cbs);
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_queue_on_submitted_work_done(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("onSubmittedWorkDone: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    dev.queue.on_submitted_work_done(move || {
        let _ = tx.send(());
    });
    let _ = dev.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
    let _ = rx.recv();
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_encoder_create(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createCommandEncoder: missing device")?;
    let _ = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let enc = IdlEncoder { device: device_h, cmds: Vec::new(), open_compute: None };
    let id = register(Box::new(enc), Kind::Encoder);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("encoder", id);
    }))
}

fn parse_timestamp_writes(v: Option<&Val>) -> Result<Option<TimestampWritesData>, String> {
    let Some(v) = v else { return Ok(None) };
    if let Val::Null = v { return Ok(None); }
    Ok(Some(TimestampWritesData {
        query_set: v.handle_field("querySet").ok_or("timestampWrites: missing querySet")?,
        begin: v.u32_field("beginningOfPassWriteIndex"),
        end: v.u32_field("endOfPassWriteIndex"),
    }))
}

fn op_encoder_begin_compute_pass(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("beginComputePass: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() || !enc.cmds.is_empty() && false {
        return Err("beginComputePass: pass already open".into());
    }
    if enc.open_compute.is_some() {
        return Err("beginComputePass: pass already open".into());
    }
    let desc = args.field("descriptor");
    let ts = desc.and_then(|d| d.field("timestampWrites")).map(Some).unwrap_or(None);
    let tw = parse_timestamp_writes(ts)?;
    enc.open_compute = Some(ComputePassData { timestamp_writes: tw, cmds: Vec::new() });
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("encoder", enc_h);
    }))
}

fn op_begin_render_pass_unsupported(_args: &Val) -> Result<Vec<u8>, String> {
    Err("beginRenderPass: render pass commands not wired in this runtime slice yet".into())
}

unsafe fn get_mut<'a, T>(h: u64, kind: Kind) -> Result<&'a mut T, String> {
    let k = with_kinds(|m| m.get(&h).copied());
    if k != Some(kind) {
        return Err(format!("bad {:?} handle {h}", kind));
    }
    Ok(&mut *(h as *mut T))
}

fn op_encoder_finish(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("finish: missing encoder")?;
    let mut enc = unsafe { take::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("finish: compute pass is still open".into());
    }
    let dev = unsafe { get::<IdlDevice>(enc.device, Kind::Device)? };
    let mut ce = dev.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("kmp-wgpu-idl") });
    for cmd in enc.cmds.drain(..) {
        match cmd {
            EncCmd::BeginComputePass(pass) => {
                replay_compute_pass(&mut ce, &pass)?;
            }
            EncCmd::BeginRenderPass(_) => return Err("render pass replay not wired".into()),
            EncCmd::CopyBufferToBuffer { src, src_offset, dst, dst_offset, size } => {
                let s = unsafe { get::<wgpu::Buffer>(src, Kind::Buffer)? };
                let d = unsafe { get::<wgpu::Buffer>(dst, Kind::Buffer)? };
                let n = size.unwrap_or_else(|| s.size().saturating_sub(src_offset));
                ce.copy_buffer_to_buffer(s, src_offset, d, dst_offset, n);
            }
            EncCmd::CopyBufferToTexture { src, dst, size } => {
                let s = unsafe { get::<wgpu::Buffer>(src.buffer, Kind::Buffer)? };
                let t = unsafe { get::<wgpu::Texture>(dst.texture, Kind::Texture)? };
                ce.copy_buffer_to_texture(
                    wgpu::TexelCopyBufferInfo {
                        buffer: s,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: src.offset,
                            bytes_per_row: src.bytes_per_row,
                            rows_per_image: src.rows_per_image,
                        },
                    },
                    wgpu::TexelCopyTextureInfo {
                        texture: t,
                        mip_level: dst.mip_level,
                        origin: wgpu::Origin3d { x: dst.origin[0], y: dst.origin[1], z: dst.origin[2] },
                        aspect: dst.aspect,
                    },
                    wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
                );
            }
            EncCmd::CopyTextureToBuffer { src, dst, size } => {
                let t = unsafe { get::<wgpu::Texture>(src.texture, Kind::Texture)? };
                let d = unsafe { get::<wgpu::Buffer>(dst.buffer, Kind::Buffer)? };
                ce.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo {
                        texture: t,
                        mip_level: src.mip_level,
                        origin: wgpu::Origin3d { x: src.origin[0], y: src.origin[1], z: src.origin[2] },
                        aspect: src.aspect,
                    },
                    wgpu::TexelCopyBufferInfo {
                        buffer: d,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: dst.offset,
                            bytes_per_row: dst.bytes_per_row,
                            rows_per_image: dst.rows_per_image,
                        },
                    },
                    wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
                );
            }
            EncCmd::CopyTextureToTexture { src, dst, size } => {
                let s = unsafe { get::<wgpu::Texture>(src.texture, Kind::Texture)? };
                let d = unsafe { get::<wgpu::Texture>(dst.texture, Kind::Texture)? };
                ce.copy_texture_to_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: s,
                        mip_level: src.mip_level,
                        origin: wgpu::Origin3d { x: src.origin[0], y: src.origin[1], z: src.origin[2] },
                        aspect: src.aspect,
                    },
                    wgpu::TexelCopyTextureInfo {
                        texture: d,
                        mip_level: dst.mip_level,
                        origin: wgpu::Origin3d { x: dst.origin[0], y: dst.origin[1], z: dst.origin[2] },
                        aspect: dst.aspect,
                    },
                    wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
                );
            }
            EncCmd::ClearBuffer { buffer, offset, size } => {
                let b = unsafe { get::<wgpu::Buffer>(buffer, Kind::Buffer)? };
                let n = size.unwrap_or_else(|| b.size().saturating_sub(offset));
                ce.clear_buffer(b, offset, Some(n));
            }
            EncCmd::ResolveQuerySet { query_set, first_query, query_count, destination, destination_offset } => {
                let q = unsafe { get::<wgpu::QuerySet>(query_set, Kind::QuerySet)? };
                let d = unsafe { get::<wgpu::Buffer>(destination, Kind::Buffer)? };
                ce.resolve_query_set(q, first_query..first_query + query_count, d, destination_offset);
            }
        }
    }
    let cb = ce.finish();
    let id = register(Box::new(cb), Kind::CommandBuffer);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("commandBuffer", id);
    }))
}

fn replay_compute_pass(ce: &mut wgpu::CommandEncoder, pass: &ComputePassData) -> Result<(), String> {
    // Resolve timestamp writes
    let mut qs_holder: Option<&wgpu::QuerySet> = None;
    if let Some(tw) = &pass.timestamp_writes {
        qs_holder = Some(unsafe { get::<wgpu::QuerySet>(tw.query_set, Kind::QuerySet)? });
    }
    let tw_ref = qs_holder.map(|qs| wgpu::ComputePassTimestampWrites {
        query_set: qs,
        beginning_of_pass_write_index: pass.timestamp_writes.as_ref().and_then(|t| t.begin),
        end_of_pass_write_index: pass.timestamp_writes.as_ref().and_then(|t| t.end),
    });
    let desc = wgpu::ComputePassDescriptor {
        label: Some("kmp-wgpu-idl-compute"),
        timestamp_writes: tw_ref,
    };
    let mut p = ce.begin_compute_pass(&desc);
    for c in &pass.cmds {
        match c {
            ComputeCmd::SetPipeline(h) => {
                let pipe = unsafe { get::<wgpu::ComputePipeline>(*h, Kind::ComputePipeline)? };
                p.set_pipeline(pipe);
            }
            ComputeCmd::SetBindGroup { index, group, dynamic_offsets } => {
                let bg = match group {
                    Some(h) => Some(unsafe { get::<wgpu::BindGroup>(*h, Kind::BindGroup)? }),
                    None => None,
                };
                p.set_bind_group(*index, bg, dynamic_offsets);
            }
            ComputeCmd::Dispatch(x, y, z) => p.dispatch_workgroups(*x, *y, *z),
            ComputeCmd::DispatchIndirect { buffer, offset } => {
                let b = unsafe { get::<wgpu::Buffer>(*buffer, Kind::Buffer)? };
                p.dispatch_workgroups_indirect(b, *offset);
            }
            ComputeCmd::PushDebugGroup(s) => p.push_debug_group(s),
            ComputeCmd::PopDebugGroup => p.pop_debug_group(),
            ComputeCmd::InsertDebugMarker(s) => p.insert_debug_marker(s),
            ComputeCmd::End => {}
        }
    }
    drop(p);
    Ok(())
}

fn op_pass_set_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setPipeline: missing encoder")?;
    let pipe_h = args.handle_field("pipeline").ok_or("setPipeline: missing pipeline")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    let pass = enc.open_compute.as_mut().ok_or("setPipeline: no open compute pass")?;
    pass.cmds.push(ComputeCmd::SetPipeline(pipe_h));
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_pass_set_bind_group(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setBindGroup: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    let index = args.u32_field("index").ok_or("setBindGroup: index")?;
    let group = args.handle_field("bindGroup");
    let mut offsets = Vec::new();
    if let Some(list) = args.field("dynamicOffsets").and_then(|v| v.as_list()) {
        for o in list {
            offsets.push(o.as_u32().unwrap_or(0));
        }
    }
    let pass = enc.open_compute.as_mut().ok_or("setBindGroup: no open compute pass")?;
    pass.cmds.push(ComputeCmd::SetBindGroup { index, group, dynamic_offsets: offsets });
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_pass_dispatch(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("dispatch: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    let x = args.u32_field("x").ok_or("dispatch: x")?;
    let y = args.u32_field("y").unwrap_or(1);
    let z = args.u32_field("z").unwrap_or(1);
    let pass = enc.open_compute.as_mut().ok_or("dispatch: no open compute pass")?;
    pass.cmds.push(ComputeCmd::Dispatch(x, y, z));
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_pass_dispatch_indirect(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("dispatchIndirect: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    let buffer = args.handle_field("buffer").ok_or("dispatchIndirect: buffer")?;
    let offset = args.u64_field("offset").unwrap_or(0);
    let pass = enc.open_compute.as_mut().ok_or("dispatchIndirect: no open compute pass")?;
    pass.cmds.push(ComputeCmd::DispatchIndirect { buffer, offset });
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_pass_debug(args: &Val, kind: u8) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("debug: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    let label = args.str_field("label").unwrap_or("").to_string();
    let pass = enc.open_compute.as_mut().ok_or("debug: no open compute pass")?;
    match kind {
        0 => pass.cmds.push(ComputeCmd::PushDebugGroup(label)),
        1 => pass.cmds.push(ComputeCmd::PopDebugGroup),
        _ => pass.cmds.push(ComputeCmd::InsertDebugMarker(label)),
    }
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_pass_end(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("end: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    let pass = enc.open_compute.take().ok_or("end: no open compute pass")?;
    enc.cmds.push(EncCmd::BeginComputePass(pass));
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_encoder_copy_buffer_to_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("copyBufferToBuffer: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("copyBufferToBuffer: pass is open".into());
    }
    enc.cmds.push(EncCmd::CopyBufferToBuffer {
        src: args.handle_field("source").ok_or("copyBufferToBuffer: source")?,
        src_offset: args.u64_field("sourceOffset").unwrap_or(0),
        dst: args.handle_field("destination").ok_or("copyBufferToBuffer: destination")?,
        dst_offset: args.u64_field("destinationOffset").unwrap_or(0),
        size: args.u64_field("size"),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_encoder_copy_buffer_to_texture(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("copyBufferToTexture: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("copyBufferToTexture: pass is open".into());
    }
    enc.cmds.push(EncCmd::CopyBufferToTexture {
        src: parse_texel_copy_buffer(args.field("source").ok_or("copyBufferToTexture: source")?)?,
        dst: parse_texel_copy_texture(args.field("destination").ok_or("copyBufferToTexture: destination")?)?,
        size: parse_vec3_u32(args.field("copySize"), [1, 1, 1]),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_encoder_copy_texture_to_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("copyTextureToBuffer: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("copyTextureToBuffer: pass is open".into());
    }
    enc.cmds.push(EncCmd::CopyTextureToBuffer {
        src: parse_texel_copy_texture(args.field("source").ok_or("copyTextureToBuffer: source")?)?,
        dst: parse_texel_copy_buffer(args.field("destination").ok_or("copyTextureToBuffer: destination")?)?,
        size: parse_vec3_u32(args.field("copySize"), [1, 1, 1]),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_encoder_copy_texture_to_texture(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("copyTextureToTexture: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("copyTextureToTexture: pass is open".into());
    }
    enc.cmds.push(EncCmd::CopyTextureToTexture {
        src: parse_texel_copy_texture(args.field("source").ok_or("copyTextureToTexture: source")?)?,
        dst: parse_texel_copy_texture(args.field("destination").ok_or("copyTextureToTexture: destination")?)?,
        size: parse_vec3_u32(args.field("copySize"), [1, 1, 1]),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_encoder_clear_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("clearBuffer: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("clearBuffer: pass is open".into());
    }
    enc.cmds.push(EncCmd::ClearBuffer {
        buffer: args.handle_field("buffer").ok_or("clearBuffer: buffer")?,
        offset: args.u64_field("offset").unwrap_or(0),
        size: args.u64_field("size"),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_encoder_resolve_query_set(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("resolveQuerySet: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("resolveQuerySet: pass is open".into());
    }
    enc.cmds.push(EncCmd::ResolveQuerySet {
        query_set: args.handle_field("querySet").ok_or("resolveQuerySet: querySet")?,
        first_query: args.u32_field("firstQuery").unwrap_or(0),
        query_count: args.u32_field("queryCount").ok_or("resolveQuerySet: queryCount")?,
        destination: args.handle_field("destination").ok_or("resolveQuerySet: destination")?,
        destination_offset: args.u64_field("destinationOffset").unwrap_or(0),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub fn dispatch(op: u32, args: &[u8]) -> Vec<u8> {
    let res = (|| -> Result<Vec<u8>, String> {
        let val = if args.is_empty() { Val::Null } else { decode(args)? };
        match op {
            OP_REQUEST_ADAPTER => op_request_adapter(&val),
            OP_ADAPTER_REQUEST_DEVICE => op_adapter_request_device(&val),
            OP_DEVICE_CAPS => op_device_caps(&val),
            OP_CREATE_BUFFER => op_create_buffer(&val),
            OP_DESTROY_BUFFER => op_destroy_buffer(&val),
            OP_BUFFER_MAP_READ => op_buffer_map_read(&val),
            OP_BUFFER_UNMAP => op_buffer_unmap(&val),
            OP_CREATE_TEXTURE => op_create_texture(&val),
            OP_DESTROY_TEXTURE => op_destroy_texture(&val),
            OP_CREATE_TEXTURE_VIEW => op_create_texture_view(&val),
            OP_DESTROY_TEXTURE_VIEW => op_destroy_texture_view(&val),
            OP_CREATE_SAMPLER => op_create_sampler(&val),
            OP_DESTROY_SAMPLER => op_destroy_sampler(&val),
            OP_CREATE_SHADER_MODULE => op_create_shader_module(&val),
            OP_DESTROY_SHADER_MODULE => op_destroy_shader_module(&val),
            OP_SHADER_GET_COMPILATION_INFO => op_shader_get_compilation_info(&val),
            OP_CREATE_BGL => op_create_bgl(&val),
            OP_DESTROY_BGL => op_destroy_bgl(&val),
            OP_CREATE_PIPELINE_LAYOUT => op_create_pipeline_layout(&val),
            OP_DESTROY_PIPELINE_LAYOUT => op_destroy_pipeline_layout(&val),
            OP_CREATE_BIND_GROUP => op_create_bind_group(&val),
            OP_DESTROY_BIND_GROUP => op_destroy_bind_group(&val),
            OP_CREATE_COMPUTE_PIPELINE => op_create_compute_pipeline(&val),
            OP_DESTROY_COMPUTE_PIPELINE => op_destroy_compute_pipeline(&val),
            OP_CREATE_QUERY_SET => op_create_query_set(&val),
            OP_DESTROY_QUERY_SET => op_destroy_query_set(&val),
            OP_IMPORT_EXTERNAL_TEXTURE => op_import_external_texture(&val),
            OP_QUEUE_WRITE_BUFFER => op_queue_write_buffer(&val),
            OP_QUEUE_WRITE_TEXTURE => op_queue_write_texture(&val),
            OP_QUEUE_SUBMIT => op_queue_submit(&val),
            OP_QUEUE_ON_SUBMITTED_WORK_DONE => op_queue_on_submitted_work_done(&val),
            OP_ENCODER_CREATE => op_encoder_create(&val),
            OP_ENCODER_FINISH => op_encoder_finish(&val),
            OP_ENCODER_BEGIN_COMPUTE_PASS => op_encoder_begin_compute_pass(&val),
            OP_ENCODER_BEGIN_RENDER_PASS => op_begin_render_pass_unsupported(&val),
            OP_ENCODER_COPY_BUFFER_TO_BUFFER => op_encoder_copy_buffer_to_buffer(&val),
            OP_ENCODER_COPY_BUFFER_TO_TEXTURE => op_encoder_copy_buffer_to_texture(&val),
            OP_ENCODER_COPY_TEXTURE_TO_BUFFER => op_encoder_copy_texture_to_buffer(&val),
            OP_ENCODER_COPY_TEXTURE_TO_TEXTURE => op_encoder_copy_texture_to_texture(&val),
            OP_ENCODER_CLEAR_BUFFER => op_encoder_clear_buffer(&val),
            OP_ENCODER_RESOLVE_QUERY_SET => op_encoder_resolve_query_set(&val),
            OP_PASS_SET_PIPELINE => op_pass_set_pipeline(&val),
            OP_PASS_SET_BIND_GROUP => op_pass_set_bind_group(&val),
            OP_PASS_DISPATCH => op_pass_dispatch(&val),
            OP_PASS_DISPATCH_INDIRECT => op_pass_dispatch_indirect(&val),
            OP_PASS_END => op_pass_end(&val),
            OP_PASS_PUSH_DEBUG_GROUP => op_pass_debug(&val, 0),
            OP_PASS_POP_DEBUG_GROUP => op_pass_debug(&val, 1),
            OP_PASS_INSERT_DEBUG_MARKER => op_pass_debug(&val, 2),
            other => Err(format!("unknown IDL op {other}")),
        }
    })();
    match res {
        Ok(bytes) => bytes,
        Err(e) => err_response(&e),
    }
}

/// Run an op from raw TLV bytes (used by tests and platform bridges).
pub fn call_raw(op: u32, args: &[u8]) -> Vec<u8> {
    dispatch(op, args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idl_codec::decode;

    fn dict(entries: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
        // Build a dict by writing keys + raw pre-encoded values.
        let mut out = Vec::new();
        let mut header = Writer::new();
        header.begin_dict(entries.len());
        out.extend_from_slice(&header.into_bytes());
        for (k, v) in entries {
            let mut kw = Writer::new();
            kw.key(k);
            out.extend_from_slice(&kw.into_bytes());
            out.extend_from_slice(&v);
        }
        out
    }

    fn int_val(v: i64) -> Vec<u8> {
        let mut w = Writer::new();
        w.int(v);
        w.into_bytes()
    }
    fn str_val(s: &str) -> Vec<u8> {
        let mut w = Writer::new();
        w.str(s);
        w.into_bytes()
    }
    fn handle_val(h: u64) -> Vec<u8> {
        let mut w = Writer::new();
        w.handle(h);
        w.into_bytes()
    }
    fn bool_val(b: bool) -> Vec<u8> {
        let mut w = Writer::new();
        w.bool(b);
        w.into_bytes()
    }
    fn bytes_val(b: &[u8]) -> Vec<u8> {
        let mut w = Writer::new();
        w.bytes(b);
        w.into_bytes()
    }
    fn list_val(items: Vec<Vec<u8>>) -> Vec<u8> {
        let mut out = Vec::new();
        let mut w = Writer::new();
        w.begin_list(items.len());
        out.extend_from_slice(&w.into_bytes());
        for it in items {
            out.extend_from_slice(&it);
        }
        out
    }
    fn dict_val(entries: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
        dict(entries)
    }

    fn unwrap_ok(bytes: &[u8]) -> Val {
        let v = decode(bytes).expect("response decode");
        if let Some(e) = v.str_field("err") {
            panic!("runtime error: {e}");
        }
        v.field("ok").cloned().unwrap_or(Val::Null)
    }

    #[test]
    fn compute_doubling_end_to_end_on_host() {
        // request adapter
        let adapter_resp = call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![("powerPreference", str_val("high-performance"))]));
        let r = unwrap_ok(&adapter_resp);
        let adapter = r.handle_field("adapter").expect("adapter handle");
        let dev_resp = call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        );
        let r = unwrap_ok(&dev_resp);
        let device = r.handle_field("device").expect("device handle");
        let caps = r.field("caps").expect("caps");
        assert!(caps.field("features").and_then(|v| v.as_list()).is_some());

        // buffers: input 16 bytes storage; output 16 bytes map-read + storage
        let create_buffer = |usage: u32, size: i64| -> u64 {
            let desc = dict_val(vec![
                ("size", int_val(size)),
                ("usage", int_val(usage as i64)),
                ("mappedAtCreation", bool_val(false)),
            ]);
            let resp = call_raw(
                OP_CREATE_BUFFER,
                &dict_val(vec![("device", handle_val(device)), ("descriptor", desc)]),
            );
            unwrap_ok(&resp).handle_field("buffer").expect("buffer handle")
        };
        // input: COPY_SRC|COPY_DST|STORAGE; output: COPY_SRC|STORAGE; readback: MAP_READ|COPY_DST
        let input = create_buffer(0x4 | 0x8 | 0x80, 16);
        let output = create_buffer(0x4 | 0x80, 16);
        let readback = create_buffer(0x1 | 0x8, 16);
        let input_data: [f32; 4] = [1.0, 2.0, 3.0, 4.0];
        let mut input_bytes = Vec::new();
        for f in input_data {
            input_bytes.extend_from_slice(&f.to_le_bytes());
        }
        let resp = call_raw(
            OP_QUEUE_WRITE_BUFFER,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(input)),
                ("bufferOffset", int_val(0)),
                ("data", bytes_val(&input_bytes)),
            ]),
        );
        unwrap_ok(&resp);

        // shader
        let wgsl = r#"
@group(0) @binding(0) var<storage, read> inp: array<f32>;
@group(0) @binding(1) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(4)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= arrayLength(&inp)) { return; }
    out[i] = inp[i] * 2.0;
}
"#;
        let shader_desc = dict_val(vec![("code", str_val(wgsl))]);
        let resp = call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", shader_desc)]),
        );
        let module = unwrap_ok(&resp).handle_field("module").expect("module");

        // BGL: binding 0 storage read-only-storage, binding 1 storage
        let bgl_entry = |binding: i64, ty: &str| -> Vec<u8> {
            let buf_layout = dict_val(vec![
                ("type", str_val(ty)),
                ("hasDynamicOffset", bool_val(false)),
                ("minBindingSize", int_val(0)),
            ]);
            dict_val(vec![
                ("binding", int_val(binding)),
                ("visibility", int_val(4)), // COMPUTE
                ("buffer", buf_layout),
            ])
        };
        let bgl_desc = dict_val(vec![("entries", list_val(vec![
            bgl_entry(0, "read-only-storage"),
            bgl_entry(1, "storage"),
        ]))]);
        let resp = call_raw(
            OP_CREATE_BGL,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", bgl_desc)]),
        );
        let bgl = unwrap_ok(&resp).handle_field("layout").expect("bgl");

        let pl_desc = dict_val(vec![("bindGroupLayouts", list_val(vec![handle_val(bgl)]))]);
        let resp = call_raw(
            OP_CREATE_PIPELINE_LAYOUT,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", pl_desc)]),
        );
        let pl = unwrap_ok(&resp).handle_field("layout").expect("pipeline layout");

        let stage = dict_val(vec![
            ("module", handle_val(module)),
            ("entryPoint", str_val("main")),
        ]);
        let cp_desc = dict_val(vec![
            ("layout", handle_val(pl)),
            ("compute", stage),
        ]);
        let resp = call_raw(
            OP_CREATE_COMPUTE_PIPELINE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", cp_desc)]),
        );
        let cp = unwrap_ok(&resp).handle_field("pipeline").expect("compute pipeline");

        // bind group entries with buffer binding shape
        let bg_entry = |binding: i64, buf: u64, size: i64| -> Vec<u8> {
            let res = dict_val(vec![
                ("buffer", handle_val(buf)),
                ("offset", int_val(0)),
                ("size", int_val(size)),
            ]);
            dict_val(vec![
                ("binding", int_val(binding)),
                ("resource", res),
            ])
        };
        let bg_desc = dict_val(vec![
            ("layout", handle_val(bgl)),
            ("entries", list_val(vec![bg_entry(0, input, 16), bg_entry(1, output, 16)])),
        ]);
        let resp = call_raw(
            OP_CREATE_BIND_GROUP,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", bg_desc)]),
        );
        let bg = unwrap_ok(&resp).handle_field("bindGroup").expect("bind group");

        let resp = call_raw(OP_ENCODER_CREATE, &dict_val(vec![("device", handle_val(device))]));
        let enc = unwrap_ok(&resp).handle_field("encoder").expect("encoder");
        let resp = call_raw(
            OP_ENCODER_BEGIN_COMPUTE_PASS,
            &dict_val(vec![("encoder", handle_val(enc))]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(
            OP_PASS_SET_PIPELINE,
            &dict_val(vec![("encoder", handle_val(enc)), ("pipeline", handle_val(cp))]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(
            OP_PASS_SET_BIND_GROUP,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("index", int_val(0)),
                ("bindGroup", handle_val(bg)),
            ]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(
            OP_PASS_DISPATCH,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("x", int_val(1)),
                ("y", int_val(1)),
                ("z", int_val(1)),
            ]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(OP_PASS_END, &dict_val(vec![("encoder", handle_val(enc))]));
        unwrap_ok(&resp);
        let resp = call_raw(
            OP_ENCODER_COPY_BUFFER_TO_BUFFER,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("source", handle_val(output)),
                ("sourceOffset", int_val(0)),
                ("destination", handle_val(readback)),
                ("destinationOffset", int_val(0)),
                ("size", int_val(16)),
            ]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(OP_ENCODER_FINISH, &dict_val(vec![("encoder", handle_val(enc))]));
        let cb = unwrap_ok(&resp).handle_field("commandBuffer").expect("command buffer");
        let resp = call_raw(
            OP_QUEUE_SUBMIT,
            &dict_val(vec![("device", handle_val(device)), ("commandBuffers", list_val(vec![handle_val(cb)]))]),
        );
        unwrap_ok(&resp);

        let resp = call_raw(
            OP_BUFFER_MAP_READ,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(readback)),
                ("mode", int_val(1)),
            ]),
        );
        let r = unwrap_ok(&resp);
        let bytes = r.field("bytes").and_then(|v| v.as_bytes()).expect("mapped bytes");
        assert_eq!(bytes.len(), 16);
        let mut got = [0f32; 4];
        for i in 0..4 {
            got[i] = f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        }
        assert_eq!(got, [2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn unknown_op_and_bad_handle_fail_cleanly() {
        let r = decode(&call_raw(999, &[])).unwrap();
        assert!(r.str_field("err").is_some());
        let r = decode(&call_raw(OP_DESTROY_BUFFER, &dict_val(vec![("buffer", handle_val(123456))]))).unwrap();
        assert!(r.str_field("err").is_some());
        let r = decode(&call_raw(OP_IMPORT_EXTERNAL_TEXTURE, &dict_val(vec![]))).unwrap();
        assert!(r.str_field("err").unwrap().contains("not supported"));
    }
}

/// FFI entry: returns a heap buffer with TLV response; caller must free with `kmp_wgpu_idl_free`.
#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn kmp_wgpu_idl_call(
    op: u32,
    args_ptr: *const u8,
    args_len: u32,
    out_len: *mut u32,
) -> *mut u8 {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let args: &[u8] = if args_ptr.is_null() || args_len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(args_ptr, args_len as usize) }
    };
    let resp = catch_unwind(AssertUnwindSafe(|| call_raw(op, args)))
        .unwrap_or_else(|_| err_response("native panic in IDL runtime"));
    let boxed = resp.into_boxed_slice();
    let len = boxed.len() as u32;
    let ptr = Box::into_raw(boxed) as *mut u8;
    if !out_len.is_null() {
        unsafe {
            *out_len = len;
        }
    }
    ptr
}

#[cfg(not(target_arch = "wasm32"))]
#[no_mangle]
pub extern "C" fn kmp_wgpu_idl_free(ptr: *mut u8, len: u32) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let slice = std::slice::from_raw_parts_mut(ptr, len as usize);
        drop(Box::from_raw(slice as *mut [u8]));
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn kmp_wgpu_idl_call(op: u32, args: &[u8]) -> Vec<u8> {
    call_raw(op, args)
}
