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
/// Non-standard hint for surface-capable canvas users: preferred texture format of the surface.
pub const OP_CANVAS_PREFERRED_FORMAT: u32 = 202;
/// Non-standard helper for sugars: update canvas size and reconfigure when configured.
pub const OP_CANVAS_RESIZE: u32 = 205;

/// Batch of encoder-scoped commands submitted in one native call (0.9, ADR 0012).
pub const OP_BATCH: u32 = 300;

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
    adapter: wgpu::Adapter,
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

fn write_caps(
    w: &mut Writer,
    features: wgpu::Features,
    limits: &wgpu::Limits,
    info: &wgpu::AdapterInfo,
    backend: &str,
    timestamp_period_ns: f32,
) {
    w.begin_dict(4);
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
    w.key("timestampPeriodNs");
    w.float(timestamp_period_ns as f64);
}

#[cfg(target_os = "android")]
#[derive(Debug)]
struct AndroidDisplayOwner;

#[cfg(target_os = "android")]
impl raw_window_handle::HasDisplayHandle for AndroidDisplayOwner {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Ok(unsafe {
            raw_window_handle::DisplayHandle::borrow_raw(raw_window_handle::RawDisplayHandle::Android(
                raw_window_handle::AndroidDisplayHandle::new(),
            ))
        })
    }
}

#[cfg(target_env = "ohos")]
#[derive(Debug)]
struct OhosDisplayOwner;

#[cfg(target_env = "ohos")]
impl raw_window_handle::HasDisplayHandle for OhosDisplayOwner {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Ok(unsafe {
            raw_window_handle::DisplayHandle::borrow_raw(raw_window_handle::RawDisplayHandle::Ohos(
                raw_window_handle::OhosDisplayHandle::new(),
            ))
        })
    }
}

fn new_headless_instance() -> wgpu::Instance {
    #[cfg(target_os = "android")]
    {
        let mut desc = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(
            AndroidDisplayOwner,
        ));
        desc.backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;
        wgpu::Instance::new(desc)
    }
    #[cfg(target_env = "ohos")]
    {
        let mut desc = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(
            OhosDisplayOwner,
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

#[cfg(not(target_arch = "wasm32"))]
static IDL_INSTANCE: std::sync::OnceLock<wgpu::Instance> = std::sync::OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn idl_instance() -> &'static wgpu::Instance {
    IDL_INSTANCE.get_or_init(new_headless_instance)
}

#[cfg(target_arch = "wasm32")]
pub(super) fn idl_instance() -> &'static wgpu::Instance {
    use std::cell::RefCell;
    thread_local! {
        static INSTANCE: RefCell<Option<&'static wgpu::Instance>> = const { RefCell::new(None) };
    }
    INSTANCE.with(|cell| {
        let mut b = cell.borrow_mut();
        if b.is_none() {
            *b = Some(Box::leak(Box::new(new_headless_instance())));
        }
        b.unwrap()
    })
}

/// Native blocking helper for WebGPU Promise operations. On wasm32 this is unreachable:
/// the bridge must call `kmp_wgpu_idl_call_async` for the async ops (1, 2, 12, 28, 51, 63).
#[inline]
pub(super) fn block_on_native<F: std::future::Future>(f: F) -> F::Output {
    #[cfg(not(target_arch = "wasm32"))]
    {
        pollster::block_on(f)
    }
    #[cfg(target_arch = "wasm32")]
    {
        drop(f);
        panic!("blocking future on wasm32 is unsupported; use kmp_wgpu_idl_call_async")
    }
}

#[inline]
pub(super) fn poll_once(dev: &IdlDevice) {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = dev.device.poll(wgpu::PollType::Poll);
    #[cfg(target_arch = "wasm32")]
    let _ = dev;
}

#[inline]
pub(super) fn poll_wait(dev: &IdlDevice) {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = dev.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
    #[cfg(target_arch = "wasm32")]
    let _ = dev;
}

mod instance;
mod canvas;
mod device_ops;
mod resources;
mod queue;
mod batch;
#[cfg(target_arch = "wasm32")]
mod wasm_ops;
mod bundle;
mod encoder;
mod compute_pass;
mod pipeline_render;
mod passes;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_batch;

use self::instance::*;
#[cfg(target_os = "android")]
pub(crate) use self::canvas::register_canvas_from_android_window;
use self::canvas::*;
use self::device_ops::*;
use self::resources::*;
use self::queue::*;
use self::batch::*;
use self::bundle::*;
use self::encoder::*;
use self::compute_pass::*;
use self::pipeline_render::*;
use self::passes::*;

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
            OP_CANVAS_PREFERRED_FORMAT => op_canvas_preferred_format(&val),
            OP_CANVAS_RESIZE => op_canvas_resize(&val),
            OP_CANVAS_PRESENT => op_canvas_present(&val),
            OP_BATCH => op_batch(&val),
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
pub fn kmp_wgpu_idl_call(op: u32, args: Vec<u8>) -> Vec<u8> {
    call_raw(op, &args)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub async fn kmp_wgpu_idl_call_async(op: u32, args: Vec<u8>) -> Vec<u8> {
    wasm_ops::call_async(op, args).await
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn kmp_wgpu_idl_canvas_create_web(canvas: web_sys::HtmlCanvasElement, width: u32, height: u32) -> u64 {
    match wasm_ops::register_canvas_from_web(canvas, width, height) {
        Ok(h) => h,
        Err(_) => 0,
    }
}
