//! 0.9 IDL runtime dispatcher (ADR 0011): generic TLV op dispatch onto wgpu 30.
//!
//! Vertical slice implemented here: adapter/device, buffers, textures, samplers,
//! shader modules, bind group layouts/groups, pipeline layouts, compute pipelines,
//! command encoder with compute pass / copies, queue submit/write/map.
//! Render pipeline/pass and render bundles are layered on the same registry next.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Mutex;

use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub const OP_REQUEST_ADAPTER: u32 = 1;
pub const OP_ADAPTER_REQUEST_DEVICE: u32 = 2;
pub const OP_DEVICE_DESTROY: u32 = 3;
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
pub const OP_CREATE_RENDER_PIPELINE: u32 = 38;
pub const OP_DESTROY_RENDER_PIPELINE: u32 = 39;
pub const OP_CREATE_QUERY_SET: u32 = 40;
pub const OP_DESTROY_QUERY_SET: u32 = 41;
pub const OP_IMPORT_EXTERNAL_TEXTURE: u32 = 42;
pub const OP_PIPELINE_GET_BGL: u32 = 44;
pub const OP_PUSH_ERROR_SCOPE: u32 = 50;
pub const OP_POP_ERROR_SCOPE: u32 = 51;
pub const OP_DEVICE_POLL_LOST: u32 = 52;
pub const OP_DEVICE_TAKE_UNCAPTURED: u32 = 53;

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

pub const OP_RP_SET_VIEWPORT: u32 = 100;
pub const OP_RP_SET_SCISSOR_RECT: u32 = 101;
pub const OP_RP_SET_VERTEX_BUFFER: u32 = 102;
pub const OP_RP_SET_INDEX_BUFFER: u32 = 103;
pub const OP_RP_DRAW: u32 = 104;
pub const OP_RP_DRAW_INDEXED: u32 = 105;
pub const OP_RP_DRAW_INDIRECT: u32 = 106;
pub const OP_RP_DRAW_INDEXED_INDIRECT: u32 = 107;
pub const OP_RP_SET_BLEND_CONSTANT: u32 = 108;
pub const OP_RP_SET_STENCIL_REFERENCE: u32 = 109;
pub const OP_RP_BEGIN_OCCLUSION_QUERY: u32 = 110;
pub const OP_RP_END_OCCLUSION_QUERY: u32 = 111;
pub const OP_RP_EXECUTE_BUNDLES: u32 = 112;
pub const OP_PASS_SET_IMMEDIATES: u32 = 113;

pub const OP_BUNDLE_CREATE: u32 = 90;
pub const OP_BUNDLE_FINISH: u32 = 91;
pub const OP_BUNDLE_SET_PIPELINE: u32 = 120;
pub const OP_BUNDLE_SET_BIND_GROUP: u32 = 121;
pub const OP_BUNDLE_DEBUG: u32 = 122;

pub const OP_CANVAS_CONFIGURE: u32 = 200;
pub const OP_CANVAS_UNCONFIGURE: u32 = 201;
pub const OP_CANVAS_GET_CURRENT_TEXTURE: u32 = 203;
pub const OP_CANVAS_PRESENT: u32 = 204;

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
    RenderPipeline,
    QuerySet,
    Encoder,
    CommandBuffer,
    RenderBundleEncoder,
    RenderBundle,
    Canvas,
    CanvasTexture,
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
    error_scopes: RefCell<Vec<wgpu::ErrorScopeGuard>>,
    lost_info: std::sync::Arc<Mutex<Option<(String, String)>>>,
    uncaptured: std::sync::Arc<Mutex<Vec<(String, String)>>>,
}

struct IdlEncoder {
    device: u64,
    cmds: Vec<EncCmd>,
    open_compute: Option<ComputePassData>,
    open_render: Option<RenderPassData>,
}

struct IdlCanvas {
    surface: wgpu::Surface<'static>,
    width: u32,
    height: u32,
    device: Option<u64>,
    format: Option<wgpu::TextureFormat>,
    usage: wgpu::TextureUsages,
    current: Option<u64>,
    window_ptr: usize,
}

impl Drop for IdlCanvas {
    fn drop(&mut self) {
        #[cfg(target_os = "android")]
        if self.window_ptr != 0 {
            unsafe { ndk_sys::ANativeWindow_release(self.window_ptr as *mut ndk_sys::ANativeWindow) };
        }
    }
}

struct IdlCanvasTexture {
    st: wgpu::SurfaceTexture,
    device: u64,
}

struct IdlComputePipeline {
    pipeline: wgpu::ComputePipeline,
    device: u64,
}

struct IdlRenderPipeline {
    pipeline: wgpu::RenderPipeline,
    device: u64,
}

struct IdlRenderBundleEncoder {
    device: u64,
    label: String,
    color_formats: Vec<Option<wgpu::TextureFormat>>,
    depth_format: Option<wgpu::TextureFormat>,
    depth_read_only: bool,
    stencil_read_only: bool,
    sample_count: u32,
    cmds: Vec<RenderCmdData>,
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
    SetImmediates { offset: u32, data: Vec<u8> },
    PushDebugGroup(String),
    PopDebugGroup,
    InsertDebugMarker(String),
    End,
}

struct RenderPassData {
    color_attachments: Vec<ColorAttData>,
    depth_stencil: Option<DepthStencilAttData>,
    occlusion_query_set: Option<u64>,
    timestamp_writes: Option<TimestampWritesData>,
    cmds: Vec<RenderCmdData>,
}

struct ColorAttData {
    view: u64,
    resolve_view: Option<u64>,
    depth_slice: Option<u32>,
    clear: Option<[f64; 4]>, // None = load
    discard: bool,
}

struct DepthStencilAttData {
    view: u64,
    /// (is_clear, clear_value, store)
    depth: Option<(bool, f32, bool)>,
    /// (is_clear, clear_value, store)
    stencil: Option<(bool, u32, bool)>,
}

struct BufferBindingData {
    buffer: u64,
    offset: u64,
    size: Option<u64>,
}

enum RenderCmdData {
    SetPipeline(u64),
    SetBindGroup { index: u32, group: Option<u64>, offsets: Vec<u32> },
    SetVertexBuffer { slot: u32, buffer: Option<u64>, offset: u64, size: Option<u64> },
    SetIndexBuffer { buffer: u64, format: wgpu::IndexFormat, offset: u64, size: Option<u64> },
    Draw { vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32 },
    DrawIndexed { index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32 },
    DrawIndirect { buffer: u64, offset: u64 },
    DrawIndexedIndirect { buffer: u64, offset: u64 },
    SetViewport { x: f32, y: f32, w: f32, h: f32, min_depth: f32, max_depth: f32 },
    SetScissorRect { x: u32, y: u32, w: u32, h: u32 },
    SetBlendConstant(wgpu::Color),
    SetStencilReference(u32),
    BeginOcclusionQuery(u32),
    EndOcclusionQuery,
    ExecuteBundles(Vec<u64>),
    SetImmediates { offset: u32, data: Vec<u8> },
    PushDebugGroup(String),
    PopDebugGroup,
    InsertDebugMarker(String),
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
    w.begin_dict(36);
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
    w.kv_u64("maxStorageBuffersInVertexStage", limits.max_storage_buffers_per_shader_stage as u64);
    w.kv_u64("maxStorageBuffersInFragmentStage", limits.max_storage_buffers_per_shader_stage as u64);
    w.kv_u64("maxStorageTexturesPerShaderStage", limits.max_storage_textures_per_shader_stage as u64);
    w.kv_u64("maxStorageTexturesInVertexStage", limits.max_storage_textures_per_shader_stage as u64);
    w.kv_u64("maxStorageTexturesInFragmentStage", limits.max_storage_textures_per_shader_stage as u64);
    w.kv_u64("maxUniformBuffersPerShaderStage", limits.max_uniform_buffers_per_shader_stage as u64);
    w.kv_u64("maxUniformBufferBindingSize", limits.max_uniform_buffer_binding_size as u64);
    w.kv_u64("maxStorageBufferBindingSize", limits.max_storage_buffer_binding_size as u64);
    w.kv_u64("minUniformBufferOffsetAlignment", limits.min_uniform_buffer_offset_alignment as u64);
    w.kv_u64("minStorageBufferOffsetAlignment", limits.min_storage_buffer_offset_alignment as u64);
    w.kv_u64("maxVertexBuffers", limits.max_vertex_buffers as u64);
    w.kv_u64("maxBufferSize", limits.max_buffer_size as u64);
    w.kv_u64("maxVertexAttributes", limits.max_vertex_attributes as u64);
    w.kv_u64("maxVertexBufferArrayStride", limits.max_vertex_buffer_array_stride as u64);
    w.kv_u64("maxInterStageShaderVariables", limits.max_inter_stage_shader_variables as u64);
    w.kv_u64("maxColorAttachments", limits.max_color_attachments as u64);
    w.kv_u64("maxColorAttachmentBytesPerSample", limits.max_color_attachment_bytes_per_sample as u64);
    w.kv_u64("maxComputeWorkgroupStorageSize", limits.max_compute_workgroup_storage_size as u64);
    w.kv_u64("maxComputeInvocationsPerWorkgroup", limits.max_compute_invocations_per_workgroup as u64);
    w.kv_u64("maxComputeWorkgroupSizeX", limits.max_compute_workgroup_size_x as u64);
    w.kv_u64("maxComputeWorkgroupSizeY", limits.max_compute_workgroup_size_y as u64);
    w.kv_u64("maxComputeWorkgroupSizeZ", limits.max_compute_workgroup_size_z as u64);
    w.kv_u64("maxComputeWorkgroupsPerDimension", limits.max_compute_workgroups_per_dimension as u64);
}

fn write_info(w: &mut Writer, info: &wgpu::AdapterInfo, backend: &str) {
    w.begin_dict(9);
    w.kv_str("vendor", &info.vendor.to_string());
    w.kv_str("architecture", &info.driver);
    w.kv_str("device", &info.device.to_string());
    w.kv_str("description", &info.driver_info);
    w.kv_u64("subgroupMinSize", info.subgroup_min_size as u64);
    w.kv_u64("subgroupMaxSize", info.subgroup_max_size as u64);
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
        // HarmonyOS: Vulkan surface path is unsupported and multi-device creation hits a
        // driver crash in vkCreateBindGroupLayout; use GLES/EGL which is the shipping path.
        desc.backends = wgpu::Backends::GL;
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


fn wgpu_error_parts(e: &wgpu::Error) -> (&'static str, String) {
    match e {
        wgpu::Error::Validation { description, .. } => ("validation", description.clone()),
        wgpu::Error::OutOfMemory { .. } => ("out-of-memory", "out of memory".to_string()),
        wgpu::Error::Internal { description, .. } => ("internal", description.clone()),
    }
}

static IDL_INSTANCE: std::sync::OnceLock<wgpu::Instance> = std::sync::OnceLock::new();

fn idl_instance() -> &'static wgpu::Instance {
    IDL_INSTANCE.get_or_init(new_headless_instance)
}

fn op_request_adapter(args: &Val) -> Result<Vec<u8>, String> {
    let instance = idl_instance();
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
    let id = register(
        Box::new(IdlDevice {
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

fn op_canvas_configure(args: &Val) -> Result<Vec<u8>, String> {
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
    let desc = wgpu::SurfaceConfiguration {
        usage,
        format,
        width: canvas.width,
        height: canvas.height,
        present_mode: wgpu::PresentMode::AutoVsync,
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

fn op_canvas_unconfigure(args: &Val) -> Result<Vec<u8>, String> {
    let canvas_h = args.handle_field("canvas").ok_or("canvas.unconfigure: missing canvas")?;
    let canvas = unsafe { get_mut::<IdlCanvas>(canvas_h, Kind::Canvas)? };
    canvas.device = None;
    canvas.format = None;
    canvas.current = None;
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_canvas_get_current_texture(args: &Val) -> Result<Vec<u8>, String> {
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

fn op_canvas_present(args: &Val) -> Result<Vec<u8>, String> {
    let canvas_h = args.handle_field("canvas").ok_or("present: missing canvas")?;
    let canvas = unsafe { get_mut::<IdlCanvas>(canvas_h, Kind::Canvas)? };
    let cur = canvas.current.take().ok_or("present: no current texture")?;
    let tex = unsafe { take::<IdlCanvasTexture>(cur, Kind::CanvasTexture)? };
    let dev = unsafe { get::<IdlDevice>(tex.device, Kind::Device)? };
    dev.queue.present(tex.st);
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_device_destroy(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("device").ok_or("destroy: missing device")?;
    let dev = unsafe { get::<IdlDevice>(h, Kind::Device)? };
    dev.device.destroy();
    let _ = dev.device.poll(wgpu::PollType::Poll);
    Ok(ok_response(|w| w.begin_dict(0)))
}


fn op_pipeline_get_bgl(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("pipeline").ok_or("getBindGroupLayout: missing pipeline")?;
    let index = args.u32_field("index").ok_or("getBindGroupLayout: index")?;
    let kind = with_kinds(|m| m.get(&h).copied());
    let (layout, device_h) = match kind {
        Some(Kind::ComputePipeline) => {
            let p = unsafe { get::<IdlComputePipeline>(h, Kind::ComputePipeline)? };
            (p.pipeline.get_bind_group_layout(index), p.device)
        }
        Some(Kind::RenderPipeline) => {
            let p = unsafe { get::<IdlRenderPipeline>(h, Kind::RenderPipeline)? };
            (p.pipeline.get_bind_group_layout(index), p.device)
        }
        _ => return Err("getBindGroupLayout: bad pipeline handle".into()),
    };
    let _ = device_h;
    let id = register(Box::new(layout), Kind::Bgl);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("layout", id);
    }))
}


fn op_device_poll_lost(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("device").ok_or("pollLost: missing device")?;
    let dev = unsafe { get::<IdlDevice>(h, Kind::Device)? };
    let _ = dev.device.poll(wgpu::PollType::Poll);
    let info = dev.lost_info.lock().unwrap_or_else(|e| e.into_inner()).clone();
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.key("lost");
        match info {
            None => w.null(),
            Some((reason, msg)) => {
                w.begin_dict(2);
                w.kv_str("reason", &reason);
                w.kv_str("message", &msg);
            }
        }
    }))
}

fn op_device_take_uncaptured(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("device").ok_or("takeUncaptured: missing device")?;
    let dev = unsafe { get::<IdlDevice>(h, Kind::Device)? };
    let _ = dev.device.poll(wgpu::PollType::Poll);
    let first = {
        let mut q = dev.uncaptured.lock().unwrap_or_else(|e| e.into_inner());
        if q.is_empty() { None } else { Some(q.remove(0)) }
    };
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.key("error");
        match first {
            None => w.null(),
            Some((ty, msg)) => {
                w.begin_dict(2);
                w.kv_str("type", &ty);
                w.kv_str("message", &msg);
            }
        }
    }))
}

fn op_push_error_scope(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("device").ok_or("pushErrorScope: missing device")?;
    let dev = unsafe { get::<IdlDevice>(h, Kind::Device)? };
    let filter = match args.str_field("filter").unwrap_or("validation") {
        "validation" => wgpu::ErrorFilter::Validation,
        "out-of-memory" => wgpu::ErrorFilter::OutOfMemory,
        "internal" => wgpu::ErrorFilter::Internal,
        other => return Err(format!("unsupported error filter: {other}")),
    };
    let guard = dev.device.push_error_scope(filter);
    dev.error_scopes.borrow_mut().push(guard);
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_pop_error_scope(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("device").ok_or("popErrorScope: missing device")?;
    let dev = unsafe { get::<IdlDevice>(h, Kind::Device)? };
    let guard = dev
        .error_scopes
        .borrow_mut()
        .pop()
        .ok_or("popErrorScope: error scope stack is empty")?;
    let fut = guard.pop();
    let _ = dev.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
    let err = pollster::block_on(fut);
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
    match with_kinds(|m| m.get(&h).copied()) {
        Some(Kind::CanvasTexture) => {
            // Canvas textures are owned by the surface; destroy is a no-op.
            Ok(ok_response(|w| w.begin_dict(0)))
        }
        _ => {
            let tex = unsafe { take::<wgpu::Texture>(h, Kind::Texture)? };
            tex.destroy();
            Ok(ok_response(|w| w.begin_dict(0)))
        }
    }
}

fn op_create_texture_view(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createView: missing device")?;
    let _dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let tex_h = args.handle_field("texture").ok_or("createView: missing texture")?;
    let tex_kind = with_kinds(|m| m.get(&tex_h).copied());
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
    let view = match tex_kind {
        Some(Kind::Texture) => unsafe { get::<wgpu::Texture>(tex_h, Kind::Texture)? }.create_view(&d),
        Some(Kind::CanvasTexture) => unsafe { get::<IdlCanvasTexture>(tex_h, Kind::CanvasTexture)? }.st.texture.create_view(&d),
        _ => return Err("createView: bad texture handle".into()),
    };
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
    let id = register(Box::new(IdlComputePipeline { pipeline, device: device_h }), Kind::ComputePipeline);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("pipeline", id);
    }))
}

fn op_destroy_compute_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("pipeline").ok_or("destroyComputePipeline: missing pipeline")?;
    let _ = unsafe { take::<IdlComputePipeline>(h, Kind::ComputePipeline)? };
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
    let enc = IdlEncoder { device: device_h, cmds: Vec::new(), open_compute: None, open_render: None };
    let id = register(Box::new(enc), Kind::Encoder);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("encoder", id);
    }))
}


fn parse_color_formats(v: Option<&Val>) -> Result<Vec<Option<wgpu::TextureFormat>>, String> {
    let mut out = Vec::new();
    if let Some(list) = v.and_then(|x| x.as_list()) {
        for item in list {
            match item {
                Val::Null => out.push(None),
                other => out.push(Some(cv::texture_format(other.as_str().ok_or("colorFormats: expected string")?)?)),
            }
        }
    }
    Ok(out)
}

fn op_bundle_create(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createRenderBundleEncoder: missing device")?;
    let _ = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createRenderBundleEncoder: missing descriptor")?;
    let color_formats = parse_color_formats(desc.field("colorFormats"))?;
    let depth_format = match desc.str_field("depthStencilFormat") {
        Some(f) => Some(cv::texture_format(f)?),
        None => None,
    };
    let sample_count = desc.u32_field("sampleCount").unwrap_or(1);
    let depth_read_only = desc.bool_field("depthReadOnly").unwrap_or(false);
    let stencil_read_only = desc.bool_field("stencilReadOnly").unwrap_or(false);
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-bundle").to_string();
    let be = IdlRenderBundleEncoder {
        device: device_h,
        label,
        color_formats,
        depth_format,
        depth_read_only,
        stencil_read_only,
        sample_count,
        cmds: Vec::new(),
    };
    let id = register(Box::new(be), Kind::RenderBundleEncoder);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("encoder", id);
    }))
}

fn replay_bundle_commands<'a>(be: &mut wgpu::RenderBundleEncoder<'a>, cmds: &[RenderCmdData]) -> Result<(), String> {
    for cmd in cmds {
        match cmd {
            RenderCmdData::SetPipeline(h) => {
                let p = unsafe { get::<IdlRenderPipeline>(*h, Kind::RenderPipeline)? };
                be.set_pipeline(&p.pipeline);
            }
            RenderCmdData::SetBindGroup { index, group, offsets } => {
                let bg = match group {
                    Some(h) => Some(unsafe { get::<wgpu::BindGroup>(*h, Kind::BindGroup)? }),
                    None => None,
                };
                be.set_bind_group(*index, bg, offsets);
            }
            RenderCmdData::SetVertexBuffer { slot, buffer, offset, size } => match buffer {
                Some(h) => {
                    let b = unsafe { get::<wgpu::Buffer>(*h, Kind::Buffer)? };
                    let end = size.map(|s| offset + s).unwrap_or(b.size());
                    be.set_vertex_buffer(*slot, b.slice(*offset..end));
                }
                None => be.set_vertex_buffer(*slot, None::<wgpu::BufferSlice<'_>>),
            },
            RenderCmdData::SetIndexBuffer { buffer, format, offset, size } => {
                let b = unsafe { get::<wgpu::Buffer>(*buffer, Kind::Buffer)? };
                let end = size.map(|s| offset + s).unwrap_or(b.size());
                be.set_index_buffer(b.slice(*offset..end), *format);
            }
            RenderCmdData::Draw { vertex_count, instance_count, first_vertex, first_instance } => {
                be.draw(*first_vertex..*first_vertex + *vertex_count, *first_instance..*first_instance + *instance_count);
            }
            RenderCmdData::DrawIndexed { index_count, instance_count, first_index, base_vertex, first_instance } => {
                be.draw_indexed(
                    *first_index..*first_index + *index_count,
                    *base_vertex,
                    *first_instance..*first_instance + *instance_count,
                );
            }
            RenderCmdData::DrawIndirect { buffer, offset } => {
                let b = unsafe { get::<wgpu::Buffer>(*buffer, Kind::Buffer)? };
                be.draw_indirect(b, *offset);
            }
            RenderCmdData::DrawIndexedIndirect { buffer, offset } => {
                let b = unsafe { get::<wgpu::Buffer>(*buffer, Kind::Buffer)? };
                be.draw_indexed_indirect(b, *offset);
            }
            RenderCmdData::PushDebugGroup(_) | RenderCmdData::PopDebugGroup | RenderCmdData::InsertDebugMarker(_) => {
                // wgpu 30 RenderBundleEncoder has no debug marker methods; accept as no-op.
            }
            RenderCmdData::SetImmediates { .. } => {
                return Err("setImmediates is not supported on render bundles in wgpu 30".into());
            }
            _ => return Err("render bundle cannot contain this command".into()),
        }
    }
    Ok(())
}

fn op_bundle_finish(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("encoder").ok_or("finish: missing bundle encoder")?;
    let mut be_data = unsafe { take::<IdlRenderBundleEncoder>(h, Kind::RenderBundleEncoder)? };
    let dev = unsafe { get::<IdlDevice>(be_data.device, Kind::Device)? };
    let depth_stencil = be_data.depth_format.map(|f| wgpu::RenderBundleDepthStencil {
        format: f,
        depth_read_only: be_data.depth_read_only,
        stencil_read_only: be_data.stencil_read_only,
    });
    let desc = wgpu::RenderBundleEncoderDescriptor {
        label: Some(&be_data.label),
        color_formats: &be_data.color_formats,
        depth_stencil,
        sample_count: be_data.sample_count,
        multiview: None,
    };
    let mut enc = dev.device.create_render_bundle_encoder(&desc);
    replay_bundle_commands(&mut enc, &be_data.cmds)?;
    let bundle = enc.finish(&wgpu::RenderBundleDescriptor { label: Some("kmp-wgpu-bundle") });
    drop(be_data.cmds);
    let id = register(Box::new(bundle), Kind::RenderBundle);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("bundle", id);
    }))
}

fn with_render_cmds<R>(h: u64, op: &str, f: impl FnOnce(&mut Vec<RenderCmdData>) -> R) -> Result<R, String> {
    let k = with_kinds(|m| m.get(&h).copied());
    match k {
        Some(Kind::Encoder) => {
            let enc = unsafe { get_mut::<IdlEncoder>(h, Kind::Encoder)? };
            let rp = enc.open_render.as_mut().ok_or_else(|| format!("{op}: no open render pass"))?;
            Ok(f(&mut rp.cmds))
        }
        Some(Kind::RenderBundleEncoder) => {
            let be = unsafe { get_mut::<IdlRenderBundleEncoder>(h, Kind::RenderBundleEncoder)? };
            Ok(f(&mut be.cmds))
        }
        _ => Err(format!("{op}: bad render encoder handle")),
    }
}

fn op_bundle_set_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("encoder").ok_or("setPipeline: missing encoder")?;
    let pipe = args.handle_field("pipeline").ok_or("setPipeline: missing pipeline")?;
    with_render_cmds(h, "setPipeline", |cmds| cmds.push(RenderCmdData::SetPipeline(pipe)))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_bundle_set_bind_group(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("encoder").ok_or("setBindGroup: missing encoder")?;
    let index = args.u32_field("index").ok_or("setBindGroup: index")?;
    let group = args.handle_field("bindGroup");
    let mut offsets = Vec::new();
    if let Some(list) = args.field("dynamicOffsets").and_then(|v| v.as_list()) {
        for o in list {
            offsets.push(o.as_u32().unwrap_or(0));
        }
    }
    with_render_cmds(h, "setBindGroup", |cmds| cmds.push(RenderCmdData::SetBindGroup { index, group, offsets }))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_bundle_debug(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("encoder").ok_or("debug: missing encoder")?;
    let kind = args.u32_field("kind").unwrap_or(0);
    let label = args.str_field("label").unwrap_or("").to_string();
    with_render_cmds(h, "debug", |cmds| match kind {
        0 => cmds.push(RenderCmdData::PushDebugGroup(label)),
        1 => cmds.push(RenderCmdData::PopDebugGroup),
        _ => cmds.push(RenderCmdData::InsertDebugMarker(label)),
    })?;
    Ok(ok_response(|w| w.begin_dict(0)))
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
    if enc.open_compute.is_some() || enc.open_render.is_some() {
        return Err("beginComputePass: another pass is already open".into());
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
    if enc.open_compute.is_some() || enc.open_render.is_some() {
        return Err("finish: a pass is still open".into());
    }
    let dev = unsafe { get::<IdlDevice>(enc.device, Kind::Device)? };
    let mut ce = dev.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("kmp-wgpu-idl") });
    for cmd in enc.cmds.drain(..) {
        match cmd {
            EncCmd::BeginComputePass(pass) => {
                replay_compute_pass(&mut ce, &pass)?;
            }
            EncCmd::BeginRenderPass(pass) => {
                replay_render_pass(&mut ce, &pass)?;
            }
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
                let pipe = unsafe { get::<IdlComputePipeline>(*h, Kind::ComputePipeline)? };
                p.set_pipeline(&pipe.pipeline);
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
            ComputeCmd::SetImmediates { offset, data } => {
                p.set_immediates(*offset, data);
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
    if with_kinds(|m| m.get(&enc_h).copied()) == Some(Kind::RenderBundleEncoder) {
        route_or_fail(enc_h, "setPipeline", RenderCmdData::SetPipeline(pipe_h))?;
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    push_pipeline_pass(enc, pipe_h)?;
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_pass_set_bind_group(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setBindGroup: missing encoder")?;
    let index = args.u32_field("index").ok_or("setBindGroup: index")?;
    let group = args.handle_field("bindGroup");
    let mut offsets = Vec::new();
    if let Some(list) = args.field("dynamicOffsets").and_then(|v| v.as_list()) {
        for o in list {
            offsets.push(o.as_u32().unwrap_or(0));
        }
    }
    if with_kinds(|m| m.get(&enc_h).copied()) == Some(Kind::RenderBundleEncoder) {
        route_or_fail(enc_h, "setBindGroup", RenderCmdData::SetBindGroup { index, group, offsets })?;
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if let Some(pass) = enc.open_compute.as_mut() {
        pass.cmds.push(ComputeCmd::SetBindGroup { index, group, dynamic_offsets: offsets });
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    let rp = open_render_mut(enc, "setBindGroup")?;
    rp.cmds.push(RenderCmdData::SetBindGroup { index, group, offsets });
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
    let label = args.str_field("label").unwrap_or("").to_string();
    let cmd = match kind {
        0 => RenderCmdData::PushDebugGroup(label.clone()),
        1 => RenderCmdData::PopDebugGroup,
        _ => RenderCmdData::InsertDebugMarker(label.clone()),
    };
    if with_kinds(|m| m.get(&enc_h).copied()) == Some(Kind::RenderBundleEncoder) {
        route_or_fail(enc_h, "debug", cmd)?;
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if let Some(pass) = enc.open_compute.as_mut() {
        match kind {
            0 => pass.cmds.push(ComputeCmd::PushDebugGroup(label)),
            1 => pass.cmds.push(ComputeCmd::PopDebugGroup),
            _ => pass.cmds.push(ComputeCmd::InsertDebugMarker(label)),
        }
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    if let Some(rp) = enc.open_render.as_mut() {
        rp.cmds.push(cmd);
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    // GPUCommandEncoder debug markers have no wgpu encoder-level equivalent; accept as no-op.
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn op_pass_end(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("end: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if let Some(pass) = enc.open_compute.take() {
        enc.cmds.push(EncCmd::BeginComputePass(pass));
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    if let Some(pass) = enc.open_render.take() {
        enc.cmds.push(EncCmd::BeginRenderPass(pass));
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    Err("end: no pass is open".into())
}


fn parse_color(v: Option<&Val>) -> [f64; 4] {
    match v {
        Some(val) => {
            if let Some(list) = val.as_list() {
                let mut out = [0.0; 4];
                for (i, item) in list.iter().take(4).enumerate() {
                    out[i] = item.as_f64().unwrap_or(0.0);
                }
                out
            } else {
                [
                    val.f64_field("r").unwrap_or(0.0),
                    val.f64_field("g").unwrap_or(0.0),
                    val.f64_field("b").unwrap_or(0.0),
                    val.f64_field("a").unwrap_or(1.0),
                ]
            }
        }
        None => [0.0, 0.0, 0.0, 0.0],
    }
}

fn parse_blend_component(v: &Val) -> Result<wgpu::BlendComponent, String> {
    Ok(wgpu::BlendComponent {
        src_factor: cv::blend_factor(v.str_field("srcFactor").unwrap_or("one"))?,
        dst_factor: cv::blend_factor(v.str_field("dstFactor").unwrap_or("zero"))?,
        operation: cv::blend_operation(v.str_field("operation").unwrap_or("add"))?,
    })
}

fn parse_color_target(v: &Val) -> Result<wgpu::ColorTargetState, String> {
    let format = cv::texture_format(v.str_field("format").ok_or("color target: missing format")?)?;
    let blend = if let Some(b) = v.field("blend") {
        let color = parse_blend_component(b.field("color").ok_or("blend: missing color")?)?;
        let alpha = parse_blend_component(b.field("alpha").ok_or("blend: missing alpha")?)?;
        Some(wgpu::BlendState { color, alpha })
    } else {
        None
    };
    let write_mask = wgpu::ColorWrites::from_bits_truncate(v.u32_field("writeMask").unwrap_or(0xF));
    Ok(wgpu::ColorTargetState { format, blend, write_mask })
}

fn parse_stencil_face(v: Option<&Val>) -> Result<wgpu::StencilFaceState, String> {
    let Some(v) = v else { return Ok(wgpu::StencilFaceState::IGNORE) };
    if let Val::Null = v { return Ok(wgpu::StencilFaceState::IGNORE); }
    Ok(wgpu::StencilFaceState {
        compare: cv::compare_function(v.str_field("compare").unwrap_or("always"))?,
        fail_op: cv::stencil_operation(v.str_field("failOp").unwrap_or("keep"))?,
        depth_fail_op: cv::stencil_operation(v.str_field("depthFailOp").unwrap_or("keep"))?,
        pass_op: cv::stencil_operation(v.str_field("passOp").unwrap_or("keep"))?,
    })
}

fn parse_depth_stencil(v: &Val) -> Result<wgpu::DepthStencilState, String> {
    let format = cv::texture_format(v.str_field("format").ok_or("depthStencil: missing format")?)?;
    let depth_write_enabled = v.bool_field("depthWriteEnabled");
    let depth_compare = match v.str_field("depthCompare") {
        Some(s) => Some(cv::compare_function(s)?),
        None => None,
    };
    let front = parse_stencil_face(v.field("stencilFront"))?;
    let back = parse_stencil_face(v.field("stencilBack"))?;
    let read_mask = v.u32_field("stencilReadMask").unwrap_or(0xFFFF_FFFF);
    let write_mask = v.u32_field("stencilWriteMask").unwrap_or(0xFFFF_FFFF);
    let bias = wgpu::DepthBiasState {
        constant: v.u32_field("depthBias").unwrap_or(0) as i32,
        slope_scale: v.f64_field("depthBiasSlopeScale").unwrap_or(0.0) as f32,
        clamp: v.f64_field("depthBiasClamp").unwrap_or(0.0) as f32,
    };
    Ok(wgpu::DepthStencilState {
        format,
        depth_write_enabled,
        depth_compare,
        stencil: wgpu::StencilState { front, back, read_mask, write_mask },
        bias,
    })
}

fn parse_constants_owned(stage: &Val) -> Vec<(String, f64)> {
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

fn parse_entry_point(v: Option<&str>) -> Option<&str> {
    v.filter(|s| !s.is_empty())
}

fn op_create_render_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createRenderPipeline: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let desc = args.field("descriptor").ok_or("createRenderPipeline: missing descriptor")?;
    let layout = match desc.field("layout") {
        Some(Val::Handle(h)) => Some(unsafe { get::<wgpu::PipelineLayout>(*h, Kind::PipelineLayout)? }),
        _ => None,
    };
    let vertex = desc.field("vertex").ok_or("render pipeline: missing vertex")?;
    let v_module_h = vertex.handle_field("module").ok_or("vertex: missing module")?;
    let v_module = unsafe { get::<wgpu::ShaderModule>(v_module_h, Kind::ShaderModule)? };
    let v_entry = vertex.str_field("entryPoint");
    let v_consts = parse_constants_owned(vertex);
    let v_const_refs: Vec<(&str, f64)> = v_consts.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    // buffers
    let mut vbuf_parsed: Vec<Option<(u64, wgpu::VertexStepMode, Vec<wgpu::VertexAttribute>)>> = Vec::new();
    if let Some(list) = vertex.field("buffers").and_then(|v| v.as_list()) {
        for b in list {
            if matches!(b, Val::Null) {
                vbuf_parsed.push(None);
                continue;
            }
            let stride = b.u64_field("arrayStride").unwrap_or(0);
            let step = cv::vertex_step_mode(b.str_field("stepMode").unwrap_or("vertex"))?;
            let mut attrs = Vec::new();
            if let Some(al) = b.field("attributes").and_then(|v| v.as_list()) {
                for a in al {
                    attrs.push(wgpu::VertexAttribute {
                        format: cv::vertex_format(a.str_field("format").ok_or("vertex attribute: format")?)?,
                        offset: a.u64_field("offset").unwrap_or(0),
                        shader_location: a.u32_field("shaderLocation").unwrap_or(0),
                    });
                }
            }
            vbuf_parsed.push(Some((stride, step, attrs)));
        }
    }
    let vbuf_layouts: Vec<Option<wgpu::VertexBufferLayout>> = vbuf_parsed
        .iter()
        .map(|p| {
            p.as_ref().map(|(stride, step, attrs)| wgpu::VertexBufferLayout {
                array_stride: *stride,
                step_mode: *step,
                attributes: attrs.as_slice(),
            })
        })
        .collect();

    let prim_val = desc.field("primitive");
    let primitive = wgpu::PrimitiveState {
        topology: cv::primitive_topology(prim_val.and_then(|p| p.str_field("topology")).unwrap_or("triangle-list"))?,
        strip_index_format: match prim_val.and_then(|p| p.str_field("stripIndexFormat")) {
            Some(s) => Some(cv::index_format(s)?),
            None => None,
        },
        front_face: cv::front_face(prim_val.and_then(|p| p.str_field("frontFace")).unwrap_or("ccw"))?,
        cull_mode: cv::cull_mode(prim_val.and_then(|p| p.str_field("cullMode")).unwrap_or("none"))?,
        unclipped_depth: prim_val.and_then(|p| p.bool_field("unclippedDepth")).unwrap_or(false),
        polygon_mode: wgpu::PolygonMode::Fill,
        conservative: false,
    };
    let ms_val = desc.field("multisample");
    let multisample = wgpu::MultisampleState {
        count: ms_val.and_then(|m| m.u32_field("count")).unwrap_or(1),
        mask: ms_val.and_then(|m| m.u64_field("mask")).unwrap_or(0xFFFF_FFFF) as u64,
        alpha_to_coverage_enabled: ms_val.and_then(|m| m.bool_field("alphaToCoverageEnabled")).unwrap_or(false),
    };
    let depth_stencil = match desc.field("depthStencil") {
        Some(ds) if !matches!(ds, Val::Null) => Some(parse_depth_stencil(ds)?),
        _ => None,
    };
    // fragment targets
    let frag_val = desc.field("fragment").filter(|v| !matches!(v, Val::Null));
    let mut frag_module: Option<&wgpu::ShaderModule> = None;
    let mut frag_entry: Option<&str> = None;
    let mut frag_consts: Vec<(String, f64)> = Vec::new();
    let mut frag_targets: Vec<Option<wgpu::ColorTargetState>> = Vec::new();
    if let Some(frag) = frag_val {
        let f_module_h = frag.handle_field("module").ok_or("fragment: missing module")?;
        frag_module = Some(unsafe { get::<wgpu::ShaderModule>(f_module_h, Kind::ShaderModule)? });
        frag_entry = frag.str_field("entryPoint");
        frag_consts = parse_constants_owned(frag);
        if let Some(list) = frag.field("targets").and_then(|v| v.as_list()) {
            for t in list {
                if matches!(t, Val::Null) {
                    frag_targets.push(None);
                } else {
                    frag_targets.push(Some(parse_color_target(t)?));
                }
            }
        }
    }
    let label = desc.str_field("label").unwrap_or("kmp-wgpu-render-pipeline").to_string();
    let frag_const_refs: Vec<(&str, f64)> = frag_consts.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let pipeline = {
        let vertex_state = wgpu::VertexState {
            module: v_module,
            entry_point: parse_entry_point(v_entry),
            compilation_options: wgpu::PipelineCompilationOptions {
                constants: &v_const_refs,
                ..Default::default()
            },
            buffers: &vbuf_layouts,
        };
        let fragment_state = frag_module.map(|module| wgpu::FragmentState {
            module,
            entry_point: parse_entry_point(frag_entry),
            compilation_options: wgpu::PipelineCompilationOptions {
                constants: &frag_const_refs,
                ..Default::default()
            },
            targets: frag_targets.as_slice(),
        });
        dev.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(&label),
            layout,
            vertex: vertex_state,
            primitive,
            depth_stencil,
            multisample,
            fragment: fragment_state,
            multiview_mask: None,
            cache: None,
        })
    };
    let id = register(Box::new(IdlRenderPipeline { pipeline, device: device_h }), Kind::RenderPipeline);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("pipeline", id);
    }))
}

fn op_destroy_render_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("pipeline").ok_or("destroyRenderPipeline: missing pipeline")?;
    let _ = unsafe { take::<IdlRenderPipeline>(h, Kind::RenderPipeline)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

fn parse_view_handle(v: &Val) -> Result<u64, String> {
    match v {
        Val::Handle(h) => Ok(*h),
        other => {
            let kind = other.str_field("kind").unwrap_or("texture_view");
            if kind != "texture_view" {
                return Err(format!("render attachment requires a TextureView (got {kind})"));
            }
            other.handle_field("handle").ok_or("view missing handle".into())
        }
    }
}

fn parse_color_attachment(v: &Val) -> Result<ColorAttData, String> {
    let view = parse_view_handle(v.field("view").ok_or("color attachment: missing view")?)?;
    let resolve_view = match v.field("resolveTarget") {
        Some(rt) if !matches!(rt, Val::Null) => Some(parse_view_handle(rt)?),
        _ => None,
    };
    let load_op = v.str_field("loadOp").unwrap_or("clear");
    let clear = match load_op {
        "clear" => Some(parse_color(v.field("clearValue"))),
        "load" => None,
        other => return Err(format!("unsupported loadOp: {other}")),
    };
    let discard = v.str_field("storeOp").unwrap_or("store") == "discard";
    Ok(ColorAttData {
        view,
        resolve_view,
        depth_slice: v.u32_field("depthSlice"),
        clear,
        discard,
    })
}

fn parse_depth_stencil_attachment(v: &Val) -> Result<DepthStencilAttData, String> {
    let view = parse_view_handle(v.field("view").ok_or("depthStencil attachment: missing view")?)?;
    let depth = match (v.str_field("depthLoadOp"), v.str_field("depthStoreOp")) {
        (Some(load), Some(store)) => {
            let is_clear = match load {
                "clear" => true,
                "load" => false,
                other => return Err(format!("unsupported depthLoadOp: {other}")),
            };
            let store_flag = match store {
                "store" => true,
                "discard" => false,
                other => return Err(format!("unsupported depthStoreOp: {other}")),
            };
            Some((is_clear, v.f64_field("depthClearValue").unwrap_or(1.0) as f32, store_flag))
        }
        (None, None) => None,
        _ => return Err("depthLoadOp/depthStoreOp must be provided together".into()),
    };
    let stencil = match (v.str_field("stencilLoadOp"), v.str_field("stencilStoreOp")) {
        (Some(load), Some(store)) => {
            let is_clear = match load {
                "clear" => true,
                "load" => false,
                other => return Err(format!("unsupported stencilLoadOp: {other}")),
            };
            let store_flag = match store {
                "store" => true,
                "discard" => false,
                other => return Err(format!("unsupported stencilStoreOp: {other}")),
            };
            Some((is_clear, v.u32_field("stencilClearValue").unwrap_or(0), store_flag))
        }
        (None, None) => None,
        _ => return Err("stencilLoadOp/stencilStoreOp must be provided together".into()),
    };
    Ok(DepthStencilAttData { view, depth, stencil })
}

fn op_encoder_begin_render_pass(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("beginRenderPass: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() || enc.open_render.is_some() {
        return Err("beginRenderPass: another pass is already open".into());
    }
    let desc = args.field("descriptor").ok_or("beginRenderPass: missing descriptor")?;
    let mut color_attachments = Vec::new();
    if let Some(list) = desc.field("colorAttachments").and_then(|v| v.as_list()) {
        for item in list {
            if matches!(item, Val::Null) {
                continue;
            }
            color_attachments.push(parse_color_attachment(item)?);
        }
    }
    let depth_stencil = match desc.field("depthStencilAttachment") {
        Some(ds) if !matches!(ds, Val::Null) => Some(parse_depth_stencil_attachment(ds)?),
        _ => None,
    };
    let occlusion_query_set = desc.handle_field("occlusionQuerySet");
    let timestamp_writes = parse_timestamp_writes(desc.field("timestampWrites"))?;
    enc.open_render = Some(RenderPassData {
        color_attachments,
        depth_stencil,
        occlusion_query_set,
        timestamp_writes,
        cmds: Vec::new(),
    });
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("encoder", enc_h);
    }))
}

fn replay_render_pass(ce: &mut wgpu::CommandEncoder, pass: &RenderPassData) -> Result<(), String> {
    let view_refs: Vec<&wgpu::TextureView> = pass
        .color_attachments
        .iter()
        .map(|a| unsafe { get::<wgpu::TextureView>(a.view, Kind::TextureView) })
        .collect::<Result<_, _>>()?;
    let resolve_refs: Vec<Option<&wgpu::TextureView>> = pass
        .color_attachments
        .iter()
        .map(|a| match a.resolve_view {
            Some(h) => unsafe { get::<wgpu::TextureView>(h, Kind::TextureView) }.map(Some),
            None => Ok(None),
        })
        .collect::<Result<_, _>>()?;
    let color_attachments: Vec<Option<wgpu::RenderPassColorAttachment>> = pass
        .color_attachments
        .iter()
        .enumerate()
        .map(|(i, a)| {
            Some(wgpu::RenderPassColorAttachment {
                view: view_refs[i],
                depth_slice: a.depth_slice,
                resolve_target: resolve_refs[i],
                ops: wgpu::Operations {
                    load: match a.clear {
                        Some(c) => wgpu::LoadOp::Clear(wgpu::Color { r: c[0], g: c[1], b: c[2], a: c[3] }),
                        None => wgpu::LoadOp::Load,
                    },
                    store: if a.discard { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store },
                },
            })
        })
        .collect();
    let depth_view = pass
        .depth_stencil
        .as_ref()
        .map(|ds| unsafe { get::<wgpu::TextureView>(ds.view, Kind::TextureView) })
        .transpose()?;
    let ds_data = pass.depth_stencil.as_ref();
    let depth_stencil_attachment = match (ds_data, depth_view) {
        (Some(ds), Some(view)) => Some(wgpu::RenderPassDepthStencilAttachment {
            view,
            depth_ops: ds.depth.map(|(is_clear, val, store)| wgpu::Operations {
                load: if is_clear { wgpu::LoadOp::Clear(val) } else { wgpu::LoadOp::Load },
                store: if store { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard },
            }),
            stencil_ops: ds.stencil.map(|(is_clear, val, store)| wgpu::Operations {
                load: if is_clear { wgpu::LoadOp::Clear(val) } else { wgpu::LoadOp::Load },
                store: if store { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard },
            }),
        }),
        _ => None,
    };
    let timestamp_writes = match &pass.timestamp_writes {
        Some(tw) => {
            let qs = unsafe { get::<wgpu::QuerySet>(tw.query_set, Kind::QuerySet)? };
            Some(wgpu::RenderPassTimestampWrites {
                query_set: qs,
                beginning_of_pass_write_index: tw.begin,
                end_of_pass_write_index: tw.end,
            })
        }
        None => None,
    };
    let occlusion_query_set = match pass.occlusion_query_set {
        Some(h) => Some(unsafe { get::<wgpu::QuerySet>(h, Kind::QuerySet)? }),
        None => None,
    };
    let desc = wgpu::RenderPassDescriptor {
        label: Some("kmp-wgpu-idl-render"),
        color_attachments: &color_attachments,
        depth_stencil_attachment,
        timestamp_writes,
        occlusion_query_set,
        multiview_mask: None,
    };
    let mut rp = ce.begin_render_pass(&desc);
    for cmd in &pass.cmds {
        match cmd {
            RenderCmdData::SetPipeline(h) => {
                let p = unsafe { get::<IdlRenderPipeline>(*h, Kind::RenderPipeline)? };
                rp.set_pipeline(&p.pipeline);
            }
            RenderCmdData::SetBindGroup { index, group, offsets } => {
                let bg = match group {
                    Some(h) => Some(unsafe { get::<wgpu::BindGroup>(*h, Kind::BindGroup)? }),
                    None => None,
                };
                rp.set_bind_group(*index, bg, offsets);
            }
            RenderCmdData::SetVertexBuffer { slot, buffer, offset, size } => {
                match buffer {
                    Some(h) => {
                        let b = unsafe { get::<wgpu::Buffer>(*h, Kind::Buffer)? };
                        let end = size.map(|s| offset + s).unwrap_or(b.size());
                        rp.set_vertex_buffer(*slot, b.slice(*offset..end));
                    }
                    None => rp.set_vertex_buffer(*slot, None::<wgpu::BufferSlice<'_>>),
                }
            }
            RenderCmdData::SetIndexBuffer { buffer, format, offset, size } => {
                let b = unsafe { get::<wgpu::Buffer>(*buffer, Kind::Buffer)? };
                let end = size.map(|s| offset + s).unwrap_or(b.size());
                rp.set_index_buffer(b.slice(*offset..end), *format);
            }
            RenderCmdData::Draw { vertex_count, instance_count, first_vertex, first_instance } => {
                rp.draw(*first_vertex..*first_vertex + *vertex_count, *first_instance..*first_instance + *instance_count);
            }
            RenderCmdData::DrawIndexed { index_count, instance_count, first_index, base_vertex, first_instance } => {
                rp.draw_indexed(
                    *first_index..*first_index + *index_count,
                    *base_vertex,
                    *first_instance..*first_instance + *instance_count,
                );
            }
            RenderCmdData::DrawIndirect { buffer, offset } => {
                let b = unsafe { get::<wgpu::Buffer>(*buffer, Kind::Buffer)? };
                rp.draw_indirect(b, *offset);
            }
            RenderCmdData::DrawIndexedIndirect { buffer, offset } => {
                let b = unsafe { get::<wgpu::Buffer>(*buffer, Kind::Buffer)? };
                rp.draw_indexed_indirect(b, *offset);
            }
            RenderCmdData::SetViewport { x, y, w, h, min_depth, max_depth } => {
                rp.set_viewport(*x, *y, *w, *h, *min_depth, *max_depth);
            }
            RenderCmdData::SetScissorRect { x, y, w, h } => rp.set_scissor_rect(*x, *y, *w, *h),
            RenderCmdData::SetBlendConstant(c) => rp.set_blend_constant(*c),
            RenderCmdData::SetStencilReference(r) => rp.set_stencil_reference(*r),
            RenderCmdData::BeginOcclusionQuery(i) => rp.begin_occlusion_query(*i),
            RenderCmdData::EndOcclusionQuery => rp.end_occlusion_query(),
            RenderCmdData::ExecuteBundles(list) => {
                let mut bundles = Vec::with_capacity(list.len());
                for h in list {
                    bundles.push(unsafe { get::<wgpu::RenderBundle>(*h, Kind::RenderBundle)? });
                }
                rp.execute_bundles(bundles);
            }
            RenderCmdData::SetImmediates { offset, data } => rp.set_immediates(*offset, data),
            RenderCmdData::PushDebugGroup(s) => rp.push_debug_group(s),
            RenderCmdData::PopDebugGroup => rp.pop_debug_group(),
            RenderCmdData::InsertDebugMarker(s) => rp.insert_debug_marker(s),
        }
    }
    drop(rp);
    Ok(())
}

fn open_render_mut<'a>(enc: &'a mut IdlEncoder, op: &str) -> Result<&'a mut RenderPassData, String> {
    enc.open_render.as_mut().ok_or_else(|| format!("{op}: no open render pass"))
}

fn push_pipeline_pass(enc: &mut IdlEncoder, pipe: u64) -> Result<(), String> {
    if let Some(p) = enc.open_compute.as_mut() {
        p.cmds.push(ComputeCmd::SetPipeline(pipe));
        return Ok(());
    }
    let rp = open_render_mut(enc, "setPipeline")?;
    rp.cmds.push(RenderCmdData::SetPipeline(pipe));
    Ok(())
}

fn route_or_fail(h: u64, op: &str, cmd: RenderCmdData) -> Result<(), String> {
    with_render_cmds(h, op, |cmds| cmds.push(cmd)).map(|_| ())
}

fn op_rp_set_viewport(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setViewport: encoder")?;
    let cmd = RenderCmdData::SetViewport {
        x: args.f64_field("x").unwrap_or(0.0) as f32,
        y: args.f64_field("y").unwrap_or(0.0) as f32,
        w: args.f64_field("width").unwrap_or(0.0) as f32,
        h: args.f64_field("height").unwrap_or(0.0) as f32,
        min_depth: args.f64_field("minDepth").unwrap_or(0.0) as f32,
        max_depth: args.f64_field("maxDepth").unwrap_or(1.0) as f32,
    };
    with_render_cmds(enc_h, "setViewport", |cmds| cmds.push(cmd))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_rp_set_scissor(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setScissorRect: encoder")?;
    let cmd = RenderCmdData::SetScissorRect {
        x: args.u32_field("x").unwrap_or(0),
        y: args.u32_field("y").unwrap_or(0),
        w: args.u32_field("width").unwrap_or(0),
        h: args.u32_field("height").unwrap_or(0),
    };
    with_render_cmds(enc_h, "setScissorRect", |cmds| cmds.push(cmd))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_rp_set_vertex_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setVertexBuffer: encoder")?;
    let cmd = RenderCmdData::SetVertexBuffer {
        slot: args.u32_field("slot").ok_or("setVertexBuffer: slot")?,
        buffer: args.handle_field("buffer"),
        offset: args.u64_field("offset").unwrap_or(0),
        size: args.u64_field("size"),
    };
    with_render_cmds(enc_h, "setVertexBuffer", |cmds| cmds.push(cmd))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_rp_set_index_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setIndexBuffer: encoder")?;
    let cmd = RenderCmdData::SetIndexBuffer {
        buffer: args.handle_field("buffer").ok_or("setIndexBuffer: buffer")?,
        format: cv::index_format(args.str_field("indexFormat").unwrap_or("uint16"))?,
        offset: args.u64_field("offset").unwrap_or(0),
        size: args.u64_field("size"),
    };
    with_render_cmds(enc_h, "setIndexBuffer", |cmds| cmds.push(cmd))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_rp_draw(args: &Val, indexed: bool, indirect: bool) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("draw: encoder")?;
    let cmd = if indirect {
        let buffer = args.handle_field("indirectBuffer").ok_or("draw: indirectBuffer")?;
        let offset = args.u64_field("indirectOffset").unwrap_or(0);
        if indexed { RenderCmdData::DrawIndexedIndirect { buffer, offset } } else { RenderCmdData::DrawIndirect { buffer, offset } }
    } else if indexed {
        RenderCmdData::DrawIndexed {
            index_count: args.u32_field("indexCount").unwrap_or(0),
            instance_count: args.u32_field("instanceCount").unwrap_or(1),
            first_index: args.u32_field("firstIndex").unwrap_or(0),
            base_vertex: args.field("baseVertex").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
            first_instance: args.u32_field("firstInstance").unwrap_or(0),
        }
    } else {
        RenderCmdData::Draw {
            vertex_count: args.u32_field("vertexCount").unwrap_or(0),
            instance_count: args.u32_field("instanceCount").unwrap_or(1),
            first_vertex: args.u32_field("firstVertex").unwrap_or(0),
            first_instance: args.u32_field("firstInstance").unwrap_or(0),
        }
    };
    with_render_cmds(enc_h, "draw", |cmds| cmds.push(cmd))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_rp_set_blend_constant(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setBlendConstant: encoder")?;
    let c = parse_color(args.field("color"));
    with_render_cmds(enc_h, "setBlendConstant", |cmds| cmds.push(RenderCmdData::SetBlendConstant(wgpu::Color { r: c[0], g: c[1], b: c[2], a: c[3] })))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_rp_set_stencil_reference(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setStencilReference: encoder")?;
    let r = args.u32_field("reference").unwrap_or(0);
    with_render_cmds(enc_h, "setStencilReference", |cmds| cmds.push(RenderCmdData::SetStencilReference(r)))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_rp_occlusion(args: &Val, begin: bool) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("occlusion: encoder")?;
    let cmd = if begin { RenderCmdData::BeginOcclusionQuery(args.u32_field("queryIndex").unwrap_or(0)) } else { RenderCmdData::EndOcclusionQuery };
    with_render_cmds(enc_h, "occlusion", |cmds| cmds.push(cmd))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_rp_execute_bundles(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("executeBundles: encoder")?;
    let bundles = args.field("bundles").map(|v| v.as_handles()).unwrap_or_default();
    with_render_cmds(enc_h, "executeBundles", |cmds| cmds.push(RenderCmdData::ExecuteBundles(bundles)))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
fn op_pass_set_immediates(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setImmediates: encoder")?;
    let offset = args.u32_field("rangeOffset").unwrap_or(0);
    let data = args.field("data").and_then(|v| v.as_bytes()).ok_or("setImmediates: data")?.to_vec();
    let k = with_kinds(|m| m.get(&enc_h).copied());
    if k == Some(Kind::RenderBundleEncoder) {
        with_render_cmds(enc_h, "setImmediates", |cmds| cmds.push(RenderCmdData::SetImmediates { offset, data }))?;
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    if let Some(enc) = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder) }?.open_render.as_mut() {
        enc.cmds.push(RenderCmdData::SetImmediates { offset, data });
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if let Some(cp) = enc.open_compute.as_mut() {
        cp.cmds.push(ComputeCmd::SetImmediates { offset, data });
        return Ok(ok_response(|w| w.begin_dict(0)));
    }
    Err("setImmediates: no open pass".into())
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
            OP_DEVICE_DESTROY => op_device_destroy(&val),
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
            OP_CREATE_RENDER_PIPELINE => op_create_render_pipeline(&val),
            OP_DESTROY_RENDER_PIPELINE => op_destroy_render_pipeline(&val),
            OP_CREATE_QUERY_SET => op_create_query_set(&val),
            OP_DESTROY_QUERY_SET => op_destroy_query_set(&val),
            OP_IMPORT_EXTERNAL_TEXTURE => op_import_external_texture(&val),
            OP_PIPELINE_GET_BGL => op_pipeline_get_bgl(&val),
            OP_PUSH_ERROR_SCOPE => op_push_error_scope(&val),
            OP_POP_ERROR_SCOPE => op_pop_error_scope(&val),
            OP_DEVICE_POLL_LOST => op_device_poll_lost(&val),
            OP_DEVICE_TAKE_UNCAPTURED => op_device_take_uncaptured(&val),
            OP_QUEUE_WRITE_BUFFER => op_queue_write_buffer(&val),
            OP_QUEUE_WRITE_TEXTURE => op_queue_write_texture(&val),
            OP_QUEUE_SUBMIT => op_queue_submit(&val),
            OP_QUEUE_ON_SUBMITTED_WORK_DONE => op_queue_on_submitted_work_done(&val),
            OP_ENCODER_CREATE => op_encoder_create(&val),
            OP_ENCODER_FINISH => op_encoder_finish(&val),
            OP_ENCODER_BEGIN_COMPUTE_PASS => op_encoder_begin_compute_pass(&val),
            OP_ENCODER_BEGIN_RENDER_PASS => op_encoder_begin_render_pass(&val),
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
            OP_RP_SET_VIEWPORT => op_rp_set_viewport(&val),
            OP_RP_SET_SCISSOR_RECT => op_rp_set_scissor(&val),
            OP_RP_SET_VERTEX_BUFFER => op_rp_set_vertex_buffer(&val),
            OP_RP_SET_INDEX_BUFFER => op_rp_set_index_buffer(&val),
            OP_RP_DRAW => op_rp_draw(&val, false, false),
            OP_RP_DRAW_INDEXED => op_rp_draw(&val, true, false),
            OP_RP_DRAW_INDIRECT => op_rp_draw(&val, false, true),
            OP_RP_DRAW_INDEXED_INDIRECT => op_rp_draw(&val, true, true),
            OP_RP_SET_BLEND_CONSTANT => op_rp_set_blend_constant(&val),
            OP_RP_SET_STENCIL_REFERENCE => op_rp_set_stencil_reference(&val),
            OP_RP_BEGIN_OCCLUSION_QUERY => op_rp_occlusion(&val, true),
            OP_RP_END_OCCLUSION_QUERY => op_rp_occlusion(&val, false),
            OP_RP_EXECUTE_BUNDLES => op_rp_execute_bundles(&val),
            OP_PASS_SET_IMMEDIATES => op_pass_set_immediates(&val),
            OP_BUNDLE_CREATE => op_bundle_create(&val),
            OP_BUNDLE_FINISH => op_bundle_finish(&val),
            OP_BUNDLE_SET_PIPELINE => op_bundle_set_pipeline(&val),
            OP_BUNDLE_SET_BIND_GROUP => op_bundle_set_bind_group(&val),
            OP_BUNDLE_DEBUG => op_bundle_debug(&val),
            OP_CANVAS_CONFIGURE => op_canvas_configure(&val),
            OP_CANVAS_UNCONFIGURE => op_canvas_unconfigure(&val),
            OP_CANVAS_GET_CURRENT_TEXTURE => op_canvas_get_current_texture(&val),
            OP_CANVAS_PRESENT => op_canvas_present(&val),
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
        let bgl_auto = unwrap_ok(&call_raw(
            OP_PIPELINE_GET_BGL,
            &dict_val(vec![("pipeline", handle_val(cp)), ("index", int_val(0))]),
        ))
        .handle_field("layout")
        .expect("auto bind group layout");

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
    fn render_triangle_pipeline_draw_on_host() {
        let r = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![])));
        let adapter = r.handle_field("adapter").unwrap();
        let device = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        ))
        .handle_field("device")
        .unwrap();
        let extent = dict_val(vec![("width", int_val(4)), ("height", int_val(4))]);
        let tex_desc = dict_val(vec![
            ("size", extent), ("format", str_val("rgba8unorm")), ("usage", int_val(0x11)),
        ]);
        let texture = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", tex_desc)]),
        ))
        .handle_field("texture").unwrap();
        let view = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE_VIEW,
            &dict_val(vec![("device", handle_val(device)), ("texture", handle_val(texture))]),
        ))
        .handle_field("view").unwrap();
        let rb_desc = dict_val(vec![("size", int_val(1024)), ("usage", int_val(9))]);
        let readback = unwrap_ok(&call_raw(
            OP_CREATE_BUFFER,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", rb_desc)]),
        ))
        .handle_field("buffer").unwrap();

        let wgsl = r#"
@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    var pos = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(pos[i], 0.0, 1.0);
}
@fragment
fn fs() -> @location(0) vec4f {
    return vec4f(0.0, 1.0, 0.0, 1.0);
}
"#;
        let module = unwrap_ok(&call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![("code", str_val(wgsl))])),
            ]),
        ))
        .handle_field("module").unwrap();

        let blend_comp = |op_: &str, src: &str, dst: &str| {
            dict_val(vec![
                ("operation", str_val(op_)),
                ("srcFactor", str_val(src)),
                ("dstFactor", str_val(dst)),
            ])
        };
        let blend = dict_val(vec![
            ("color", blend_comp("add", "src-alpha", "one-minus-src-alpha")),
            ("alpha", blend_comp("add", "one", "one-minus-src-alpha")),
        ]);
        let target = dict_val(vec![
            ("format", str_val("rgba8unorm")),
            ("blend", blend),
            ("writeMask", int_val(0xF)),
        ]);
        let vertex = dict_val(vec![
            ("module", handle_val(module)),
            ("entryPoint", str_val("vs")),
        ]);
        let fragment = dict_val(vec![
            ("module", handle_val(module)),
            ("entryPoint", str_val("fs")),
            ("targets", list_val(vec![target])),
        ]);
        let primitive = dict_val(vec![
            ("topology", str_val("triangle-list")),
            ("frontFace", str_val("ccw")),
            ("cullMode", str_val("none")),
        ]);
        let multisample = dict_val(vec![("count", int_val(1))]);
        let pl_desc = dict_val(vec![
            ("vertex", vertex),
            ("primitive", primitive),
            ("multisample", multisample),
            ("fragment", fragment),
        ]);
        let pipe = unwrap_ok(&call_raw(
            OP_CREATE_RENDER_PIPELINE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", pl_desc),
            ]),
        ))
        .handle_field("pipeline").expect("render pipeline");

        let enc = unwrap_ok(&call_raw(OP_ENCODER_CREATE, &dict_val(vec![("device", handle_val(device))])))
            .handle_field("encoder").unwrap();
        let view_ref = dict_val(vec![("kind", str_val("texture_view")), ("handle", handle_val(view))]);
        let mut cw = Writer::new();
        cw.begin_dict(4);
        cw.key("r"); cw.float(0.0);
        cw.key("g"); cw.float(0.0);
        cw.key("b"); cw.float(0.0);
        cw.key("a"); cw.float(1.0);
        let ca = dict_val(vec![
            ("view", view_ref),
            ("loadOp", str_val("clear")),
            ("storeOp", str_val("store")),
            ("clearValue", cw.into_bytes()),
        ]);
        unwrap_ok(&call_raw(
            OP_ENCODER_BEGIN_RENDER_PASS,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("descriptor", dict_val(vec![("colorAttachments", list_val(vec![ca]))])),
            ]),
        ));
        unwrap_ok(&call_raw(
            OP_PASS_SET_PIPELINE,
            &dict_val(vec![("encoder", handle_val(enc)), ("pipeline", handle_val(pipe))]),
        ));
        unwrap_ok(&call_raw(
            OP_RP_DRAW,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("vertexCount", int_val(3)),
                ("instanceCount", int_val(1)),
                ("firstVertex", int_val(0)),
                ("firstInstance", int_val(0)),
            ]),
        ));
        unwrap_ok(&call_raw(OP_PASS_END, &dict_val(vec![("encoder", handle_val(enc))])));
        let src = dict_val(vec![("texture", handle_val(texture))]);
        let dst = dict_val(vec![
            ("buffer", handle_val(readback)),
            ("bytesPerRow", int_val(256)),
            ("rowsPerImage", int_val(4)),
        ]);
        unwrap_ok(&call_raw(
            OP_ENCODER_COPY_TEXTURE_TO_BUFFER,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("source", src),
                ("destination", dst),
                ("copySize", list_val(vec![int_val(4), int_val(4), int_val(1)])),
            ]),
        ));
        let cb = unwrap_ok(&call_raw(OP_ENCODER_FINISH, &dict_val(vec![("encoder", handle_val(enc))])))
            .handle_field("commandBuffer").unwrap();
        unwrap_ok(&call_raw(
            OP_QUEUE_SUBMIT,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("commandBuffers", list_val(vec![handle_val(cb)])),
            ]),
        ));
        let bytes = unwrap_ok(&call_raw(
            OP_BUFFER_MAP_READ,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(readback)),
                ("mode", int_val(1)),
            ]),
        ));
        let b = bytes.field("bytes").and_then(|v| v.as_bytes()).unwrap();
        assert_eq!(&b[0..4], &[0, 255, 0, 255]);
    }

    #[test]
    fn error_scope_captures_validation_error_on_host() {
        let r = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![])));
        let adapter = r.handle_field("adapter").unwrap();
        let device = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        ))
        .handle_field("device")
        .unwrap();
        unwrap_ok(&call_raw(
            OP_PUSH_ERROR_SCOPE,
            &dict_val(vec![("device", handle_val(device)), ("filter", str_val("validation"))]),
        ));
        // invalid WGSL must surface as a validation error inside the scope
        let desc = dict_val(vec![("code", str_val("this is not valid wgsl"))]);
        let _ = call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", desc)]),
        );
        let r = unwrap_ok(&call_raw(
            OP_POP_ERROR_SCOPE,
            &dict_val(vec![("device", handle_val(device))]),
        ));
        let err = r.field("error").expect("captured error");
        assert_eq!(err.str_field("type"), Some("validation"));
        // empty stack fails cleanly
        let r = decode(&call_raw(OP_POP_ERROR_SCOPE, &dict_val(vec![("device", handle_val(device))]))).unwrap();
        assert!(r.str_field("err").is_some());
    }

    #[test]
    fn render_bundle_execute_on_host() {
        let adapter = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![])))
            .handle_field("adapter").unwrap();
        let device = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        ))
        .handle_field("device").unwrap();
        let texture = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![
                    ("size", dict_val(vec![("width", int_val(4)), ("height", int_val(4))])),
                    ("format", str_val("rgba8unorm")),
                    ("usage", int_val(0x11)),
                ])),
            ]),
        )).handle_field("texture").unwrap();
        let view = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE_VIEW,
            &dict_val(vec![("device", handle_val(device)), ("texture", handle_val(texture))]),
        )).handle_field("view").unwrap();
        let readback = unwrap_ok(&call_raw(
            OP_CREATE_BUFFER,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![("size", int_val(1024)), ("usage", int_val(9))])),
            ]),
        )).handle_field("buffer").unwrap();
        let wgsl = r#"
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    var p = array<vec2f,3>(vec2f(-1.,-1.), vec2f(3.,-1.), vec2f(-1.,3.));
    return vec4f(p[i], 0., 1.);
}
@fragment fn fs() -> @location(0) vec4f { return vec4f(0., 0., 1., 1.); }
"#;
        let module = unwrap_ok(&call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![("code", str_val(wgsl))])),
            ]),
        )).handle_field("module").unwrap();
        let target = dict_val(vec![("format", str_val("rgba8unorm"))]);
        let pl = dict_val(vec![
            ("vertex", dict_val(vec![("module", handle_val(module)), ("entryPoint", str_val("vs"))])),
            ("primitive", dict_val(vec![("topology", str_val("triangle-list"))])),
            ("fragment", dict_val(vec![
                ("module", handle_val(module)),
                ("entryPoint", str_val("fs")),
                ("targets", list_val(vec![target])),
            ])),
        ]);
        let pipe = unwrap_ok(&call_raw(
            OP_CREATE_RENDER_PIPELINE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", pl)]),
        )).handle_field("pipeline").unwrap();

        // bundle encoder
        let benc = unwrap_ok(&call_raw(
            OP_BUNDLE_CREATE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![
                    ("colorFormats", list_val(vec![str_val("rgba8unorm")])),
                    ("sampleCount", int_val(1)),
                ])),
            ]),
        )).handle_field("encoder").unwrap();
        unwrap_ok(&call_raw(
            OP_PASS_SET_PIPELINE,
            &dict_val(vec![("encoder", handle_val(benc)), ("pipeline", handle_val(pipe))]),
        ));
        unwrap_ok(&call_raw(
            OP_RP_DRAW,
            &dict_val(vec![("encoder", handle_val(benc)), ("vertexCount", int_val(3))]),
        ));
        let bundle = unwrap_ok(&call_raw(
            OP_BUNDLE_FINISH,
            &dict_val(vec![("encoder", handle_val(benc))]),
        )).handle_field("bundle").unwrap();

        // render pass executes bundle
        let enc = unwrap_ok(&call_raw(OP_ENCODER_CREATE, &dict_val(vec![("device", handle_val(device))])))
            .handle_field("encoder").unwrap();
        let mut cw = Writer::new();
        cw.begin_dict(4);
        cw.key("r"); cw.float(0.0);
        cw.key("g"); cw.float(0.0);
        cw.key("b"); cw.float(0.0);
        cw.key("a"); cw.float(1.0);
        let ca = dict_val(vec![
            ("view", dict_val(vec![("kind", str_val("texture_view")), ("handle", handle_val(view))])),
            ("loadOp", str_val("clear")),
            ("storeOp", str_val("store")),
            ("clearValue", cw.into_bytes()),
        ]);
        unwrap_ok(&call_raw(
            OP_ENCODER_BEGIN_RENDER_PASS,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("descriptor", dict_val(vec![("colorAttachments", list_val(vec![ca]))])),
            ]),
        ));
        unwrap_ok(&call_raw(
            OP_RP_EXECUTE_BUNDLES,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("bundles", list_val(vec![handle_val(bundle)])),
            ]),
        ));
        unwrap_ok(&call_raw(OP_PASS_END, &dict_val(vec![("encoder", handle_val(enc))])));
        unwrap_ok(&call_raw(
            OP_ENCODER_COPY_TEXTURE_TO_BUFFER,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("source", dict_val(vec![("texture", handle_val(texture))])),
                ("destination", dict_val(vec![
                    ("buffer", handle_val(readback)),
                    ("bytesPerRow", int_val(256)),
                    ("rowsPerImage", int_val(4)),
                ])),
                ("copySize", list_val(vec![int_val(4), int_val(4), int_val(1)])),
            ]),
        ));
        let cb = unwrap_ok(&call_raw(OP_ENCODER_FINISH, &dict_val(vec![("encoder", handle_val(enc))])))
            .handle_field("commandBuffer").unwrap();
        unwrap_ok(&call_raw(
            OP_QUEUE_SUBMIT,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("commandBuffers", list_val(vec![handle_val(cb)])),
            ]),
        ));
        let bytes = unwrap_ok(&call_raw(
            OP_BUFFER_MAP_READ,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(readback)),
                ("mode", int_val(1)),
            ]),
        ));
        let b = bytes.field("bytes").and_then(|v| v.as_bytes()).unwrap();
        assert_eq!(&b[0..4], &[0, 0, 255, 255]);
    }

    #[test]
    fn uncaptured_error_callback_and_lost_on_host() {
        let adapter = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![])))
            .handle_field("adapter").unwrap();
        let device = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        )).handle_field("device").unwrap();
        // force an uncaptured validation error (bad WGSL, no error scope)
        let _ = call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![("code", str_val("not wgsl"))])),
            ]),
        );
        let r = unwrap_ok(&call_raw(
            OP_DEVICE_TAKE_UNCAPTURED,
            &dict_val(vec![("device", handle_val(device))]),
        ));
        let err = r.field("error").expect("uncaptured error recorded");
        assert_eq!(err.str_field("type"), Some("validation"));
        // destroyed device reports lost reason destroyed after poll
        unwrap_ok(&call_raw(OP_DEVICE_DESTROY, &dict_val(vec![("device", handle_val(device))])));
        let r = unwrap_ok(&call_raw(
            OP_DEVICE_POLL_LOST,
            &dict_val(vec![("device", handle_val(device))]),
        ));
        let lost = r.field("lost").expect("lost info after destroy");
        assert_eq!(lost.str_field("reason"), Some("destroyed"));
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

    #[test]
    fn render_clear_and_readback_on_host() {
        let r = unwrap_ok(&call_raw(
            OP_REQUEST_ADAPTER,
            &dict_val(vec![("powerPreference", str_val("high-performance"))]),
        ));
        let adapter = r.handle_field("adapter").unwrap();
        let r = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        ));
        let device = r.handle_field("device").unwrap();

        // texture 4x4 RGBA8Unorm: RENDER_ATTACHMENT(0x10) | COPY_SRC(0x1)
        let extent = dict_val(vec![
            ("width", int_val(4)),
            ("height", int_val(4)),
            ("depthOrArrayLayers", int_val(1)),
        ]);
        let tex_desc = dict_val(vec![
            ("size", extent),
            ("format", str_val("rgba8unorm")),
            ("usage", int_val(0x11 as i64)),
        ]);
        let r = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", tex_desc)]),
        ));
        let texture = r.handle_field("texture").unwrap();
        let r = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE_VIEW,
            &dict_val(vec![("device", handle_val(device)), ("texture", handle_val(texture))]),
        ));
        let view = r.handle_field("view").unwrap();

        // readback buffer: MAP_READ(1)|COPY_DST(8), 256*4 bytes
        let rb_desc = dict_val(vec![
            ("size", int_val(1024)),
            ("usage", int_val(9)),
        ]);
        let r = unwrap_ok(&call_raw(
            OP_CREATE_BUFFER,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", rb_desc)]),
        ));
        let readback = r.handle_field("buffer").unwrap();

        let enc = unwrap_ok(&call_raw(
            OP_ENCODER_CREATE,
            &dict_val(vec![("device", handle_val(device))]),
        ))
        .handle_field("encoder")
        .unwrap();
        let view_ref = dict_val(vec![("kind", str_val("texture_view")), ("handle", handle_val(view))]);
        let clear = dict_val(vec![
            ("r", dict_val(vec![])),
        ]);
        let _ = clear;
        let clear_val = {
            let mut w = Writer::new();
            w.begin_dict(4);
            w.key("r"); w.float(1.0);
            w.key("g"); w.float(0.25);
            w.key("b"); w.float(0.0);
            w.key("a"); w.float(1.0);
            w.into_bytes()
        };
        let ca = dict_val(vec![
            ("view", view_ref),
            ("loadOp", str_val("clear")),
            ("storeOp", str_val("store")),
            ("clearValue", clear_val),
        ]);
        let rp_desc = dict_val(vec![("colorAttachments", list_val(vec![ca]))]);
        unwrap_ok(&call_raw(
            OP_ENCODER_BEGIN_RENDER_PASS,
            &dict_val(vec![("encoder", handle_val(enc)), ("descriptor", rp_desc)]),
        ));
        unwrap_ok(&call_raw(OP_PASS_END, &dict_val(vec![("encoder", handle_val(enc))])));

        // copyTextureToBuffer
        let src = dict_val(vec![("texture", handle_val(texture))]);
        let dst = dict_val(vec![
            ("buffer", handle_val(readback)),
            ("bytesPerRow", int_val(256)),
            ("rowsPerImage", int_val(4)),
        ]);
        let size = list_val(vec![int_val(4), int_val(4), int_val(1)]);
        unwrap_ok(&call_raw(
            OP_ENCODER_COPY_TEXTURE_TO_BUFFER,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("source", src),
                ("destination", dst),
                ("copySize", size),
            ]),
        ));
        let cb = unwrap_ok(&call_raw(
            OP_ENCODER_FINISH,
            &dict_val(vec![("encoder", handle_val(enc))]),
        ))
        .handle_field("commandBuffer")
        .unwrap();
        unwrap_ok(&call_raw(
            OP_QUEUE_SUBMIT,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("commandBuffers", list_val(vec![handle_val(cb)])),
            ]),
        ));
        let r = unwrap_ok(&call_raw(
            OP_BUFFER_MAP_READ,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(readback)),
                ("mode", int_val(1)),
            ]),
        ));
        let bytes = r.field("bytes").and_then(|v| v.as_bytes()).unwrap();
        assert_eq!(&bytes[0..4], &[255, 64, 0, 255]);
        // last pixel of the first row is also cleared
        assert_eq!(&bytes[12..16], &[255, 64, 0, 255]);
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
