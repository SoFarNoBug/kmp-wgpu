//! 无窗口 GPU（细 API Device + ComputeReadback 糖共用）。
//!
//! 无 Surface；一次 `run_f32` = pipeline + dispatch + map 回读（粗块糖）。

use std::borrow::Cow;

#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc;

use crate::device_caps::{self, DeviceCaps};
use crate::fullscreen_pass::backend_label;

/// 默认示例：`out[i] = in[i] * 2`（`@workgroup_size(64)`）。
/// 与 Kotlin `COMPUTE_SAMPLE_DOUBLE_WGSL`（`kmp-wgpu/.../ComputeReadback.kt`）**双份**；改一处须同步另一处。
pub const SAMPLE_DOUBLE_WGSL: &str = r#"
@group(0) @binding(0) var<storage, read> input_buf: array<f32>;
@group(0) @binding(1) var<storage, read_write> output_buf: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= arrayLength(&input_buf)) {
        return;
    }
    output_buf[i] = input_buf[i] * 2.0;
}
"#;

pub struct HeadlessCompute {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub backend_id: &'static str,
    /// P5：adapter features 快照 + Device 夹紧后 limits（ADR 0007）。
    pub caps: DeviceCaps,
}

/// Shared fine-resource owner for headless Device and Present Session (ADR Present resources).
pub struct FineGpu<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub caps: &'a DeviceCaps,
}

impl HeadlessCompute {
    pub(crate) fn fine(&self) -> FineGpu<'_> {
        FineGpu {
            device: &self.device,
            queue: &self.queue,
            caps: &self.caps,
        }
    }
}
impl FineGpu<'_> {
    /// WebGPU queue.getTimestampPeriod()：纳秒/tick。
    pub fn timestamp_period_ns(&self) -> f32 {
        self.queue.get_timestamp_period()
    }

    pub fn create_buffer(&self, size_bytes: u64, usage_bits: u32) -> Result<*mut wgpu::Buffer, String> {
        if size_bytes == 0 {
            return Err("create_buffer: size_bytes must be >= 1".into());
        }
        self.caps.check_buffer_size(size_bytes)?;
        let usage = map_buffer_usage(usage_bits);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kmp-wgpu-device-buffer"),
            size: size_bytes,
            usage,
            mapped_at_creation: false,
        });
        Ok(Box::into_raw(Box::new(buf)))
    }

    /// # Safety
    /// `buffer` must be a non-null pointer returned by [`Self::create_buffer`] and not yet destroyed.
    pub unsafe fn write_buffer(
        &self,
        buffer: *mut wgpu::Buffer,
        offset: u64,
        data: &[u8],
    ) -> Result<(), String> {
        if buffer.is_null() {
            return Err("write_buffer: null buffer".into());
        }
        let buf = &*buffer;
        if offset.saturating_add(data.len() as u64) > buf.size() {
            return Err("write_buffer: out of range".into());
        }
        self.queue.write_buffer(buf, offset, data);
        Ok(())
    }

    pub fn create_shader_module(&self, wgsl: &str) -> Result<*mut wgpu::ShaderModule, String> {
        if wgsl.is_empty() {
            return Err("create_shader_module: empty wgsl".into());
        }
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("kmp-wgpu-cs"),
                source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(wgsl)),
            });
        Ok(Box::into_raw(Box::new(module)))
    }

    pub unsafe fn create_texture(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage_bits: u32,
        mip_level_count: u32,
    ) -> Result<*mut wgpu::Texture, String> {
        self.create_texture_ex(
            width,
            height,
            format,
            usage_bits,
            mip_level_count,
            1,
            crate::fine_api_ops::TEX_DIM_2D,
        )
    }

    /// ADR 0010：`depth_or_array_layers` + `view_dimension`（cube=6 / 2d-array=N）。
    pub unsafe fn create_texture_ex(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage_bits: u32,
        mip_level_count: u32,
        depth_or_array_layers: u32,
        view_dimension: u32,
    ) -> Result<*mut wgpu::Texture, String> {
        if width == 0 || height == 0 {
            return Err("create_texture: bad size".into());
        }
        if mip_level_count == 0 {
            return Err("create_texture: mip_level_count must be >= 1".into());
        }
        if depth_or_array_layers == 0 {
            return Err("create_texture: depth_or_array_layers must be >= 1".into());
        }
        match view_dimension {
            crate::fine_api_ops::TEX_DIM_2D | crate::fine_api_ops::TEX_DIM_2D_ARRAY => {}
            crate::fine_api_ops::TEX_DIM_CUBE => {
                if depth_or_array_layers != 6 {
                    return Err("create_texture: cube requires depth_or_array_layers=6".into());
                }
            }
            other => {
                return Err(format!("create_texture: unsupported view_dimension {other}"));
            }
        }
        self.caps.check_texture_2d(width, height)?;
        let fmt = map_texture_format(format)?;
        let usage = map_texture_usage(usage_bits);
        if usage.is_empty() {
            return Err("create_texture: empty usage".into());
        }
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kmp-wgpu-tex"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers,
            },
            mip_level_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage,
            view_formats: &[],
        });
        Ok(Box::into_raw(Box::new(tex)))
    }

    pub unsafe fn create_texture_view(
        &self,
        texture: *mut wgpu::Texture,
        base_mip_level: u32,
        mip_level_count: u32,
    ) -> Result<*mut wgpu::TextureView, String> {
        self.create_texture_view_ex(
            texture,
            base_mip_level,
            mip_level_count,
            0,
            0,
            crate::fine_api_ops::TEX_DIM_2D,
        )
    }

    /// ADR 0010：mip + array layer + view dimension（cube / 2d-array）。
    pub unsafe fn create_texture_view_ex(
        &self,
        texture: *mut wgpu::Texture,
        base_mip_level: u32,
        mip_level_count: u32,
        base_array_layer: u32,
        array_layer_count: u32,
        dimension: u32,
    ) -> Result<*mut wgpu::TextureView, String> {
        if texture.is_null() {
            return Err("create_texture_view: null texture".into());
        }
        let dim = match dimension {
            crate::fine_api_ops::TEX_DIM_2D => wgpu::TextureViewDimension::D2,
            crate::fine_api_ops::TEX_DIM_CUBE => wgpu::TextureViewDimension::Cube,
            crate::fine_api_ops::TEX_DIM_2D_ARRAY => wgpu::TextureViewDimension::D2Array,
            other => {
                return Err(format!("create_texture_view: unsupported dimension {other}"))
            }
        };
        let view = (*texture).create_view(&wgpu::TextureViewDescriptor {
            label: Some("kmp-wgpu-tex-view"),
            format: None,
            dimension: Some(dim),
            usage: None,
            aspect: wgpu::TextureAspect::All,
            base_mip_level,
            mip_level_count: if mip_level_count == 0 {
                None
            } else {
                Some(mip_level_count)
            },
            base_array_layer,
            array_layer_count: if array_layer_count == 0 {
                None
            } else {
                Some(array_layer_count)
            },
        });
        Ok(Box::into_raw(Box::new(view)))
    }

    /// Timestamp / occlusion QuerySet（需设备已开 TIMESTAMP_QUERY）。
    pub unsafe fn create_query_set(
        &self,
        ty: u32,
        count: u32,
    ) -> Result<*mut wgpu::QuerySet, String> {
        if count == 0 {
            return Err("create_query_set: count must be >= 1".into());
        }
        let qty = match ty {
            crate::fine_api_ops::QUERY_TYPE_OCCLUSION => wgpu::QueryType::Occlusion,
            crate::fine_api_ops::QUERY_TYPE_TIMESTAMP => {
                if !self.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
                    return Err("create_query_set: TIMESTAMP_QUERY feature missing".into());
                }
                wgpu::QueryType::Timestamp
            }
            other => return Err(format!("create_query_set: bad type {other}")),
        };
        let qs = self.device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("kmp-wgpu-query"),
            ty: qty,
            count,
        });
        Ok(Box::into_raw(Box::new(qs)))
    }

    pub unsafe fn destroy_query_set(qs: *mut wgpu::QuerySet) {
        if !qs.is_null() {
            drop(Box::from_raw(qs));
        }
    }

    pub unsafe fn resolve_query_set(
        &self,
        query_set: *mut wgpu::QuerySet,
        first_query: u32,
        query_count: u32,
        destination: *mut wgpu::Buffer,
        destination_offset: u64,
    ) -> Result<(), String> {
        if query_set.is_null() || destination.is_null() {
            return Err("resolve_query_set: null handle".into());
        }
        if query_count == 0 {
            return Err("resolve_query_set: query_count must be >= 1".into());
        }
        let mut enc = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kmp-wgpu-resolve-query"),
            });
        enc.resolve_query_set(&*query_set, first_query..first_query + query_count, &*destination, destination_offset);
        self.queue.submit(Some(enc.finish()));
        Ok(())
    }

    /// Nested BGL blob (ADR 0004): count + (binding, visibility, resource_kind, payload)×N
    pub fn create_bind_group_layout(
        &self,
        entries_blob: &[u8],
    ) -> Result<*mut wgpu::BindGroupLayout, String> {
        let mut i = 0usize;
        let count = crate::fine_api_ops::read_u32(entries_blob, &mut i)? as usize;
        if count == 0 || count > 16 {
            return Err("create_bind_group_layout: bad entry count".into());
        }
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            let binding = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
            let visibility_bits = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
            let mut visibility = wgpu::ShaderStages::empty();
            if visibility_bits & crate::fine_api_ops::SHADER_VERTEX != 0 {
                visibility |= wgpu::ShaderStages::VERTEX;
            }
            if visibility_bits & crate::fine_api_ops::SHADER_FRAGMENT != 0 {
                visibility |= wgpu::ShaderStages::FRAGMENT;
            }
            if visibility_bits & crate::fine_api_ops::SHADER_COMPUTE != 0 {
                visibility |= wgpu::ShaderStages::COMPUTE;
            }
            if visibility.is_empty() {
                return Err("create_bind_group_layout: empty visibility".into());
            }
            let kind = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
            let ty = match kind {
                crate::fine_api_ops::BGL_RES_BUFFER => {
                    let buffer_type = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
                    let has_dyn = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
                    let min_size = crate::fine_api_ops::read_u64(entries_blob, &mut i)?;
                    if has_dyn != 0 {
                        return Err("create_bind_group_layout: hasDynamicOffset not supported".into());
                    }
                    let ty = match buffer_type {
                        crate::fine_api_ops::BGL_STORAGE_RO => {
                            wgpu::BufferBindingType::Storage { read_only: true }
                        }
                        crate::fine_api_ops::BGL_STORAGE_RW => {
                            wgpu::BufferBindingType::Storage { read_only: false }
                        }
                        crate::fine_api_ops::BGL_UNIFORM => wgpu::BufferBindingType::Uniform,
                        other => {
                            return Err(format!(
                                "create_bind_group_layout: unknown buffer type {other}"
                            ))
                        }
                    };
                    wgpu::BindingType::Buffer {
                        ty,
                        has_dynamic_offset: false,
                        min_binding_size: if min_size == 0 {
                            None
                        } else {
                            std::num::NonZeroU64::new(min_size)
                        },
                    }
                }
                crate::fine_api_ops::BGL_RES_TEXTURE => {
                    let sample_type = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
                    let view_dim = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
                    let multisampled = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
                    let sample_type = match sample_type {
                        crate::fine_api_ops::TEX_SAMPLE_FLOAT => {
                            wgpu::TextureSampleType::Float { filterable: true }
                        }
                        crate::fine_api_ops::TEX_SAMPLE_DEPTH => wgpu::TextureSampleType::Depth,
                        crate::fine_api_ops::TEX_SAMPLE_UNFILTERABLE_FLOAT => {
                            wgpu::TextureSampleType::Float { filterable: false }
                        }
                        other => {
                            return Err(format!(
                                "create_bind_group_layout: unsupported sample_type {other}"
                            ))
                        }
                    };
                    let view_dimension = match view_dim {
                        crate::fine_api_ops::TEX_DIM_2D => wgpu::TextureViewDimension::D2,
                        crate::fine_api_ops::TEX_DIM_CUBE => wgpu::TextureViewDimension::Cube,
                        crate::fine_api_ops::TEX_DIM_2D_ARRAY => {
                            wgpu::TextureViewDimension::D2Array
                        }
                        other => {
                            return Err(format!(
                                "create_bind_group_layout: unsupported view_dimension {other}"
                            ))
                        }
                    };
                    if multisampled != 0 {
                        return Err("create_bind_group_layout: multisampled textures not supported".into());
                    }
                    wgpu::BindingType::Texture {
                        sample_type,
                        view_dimension,
                        multisampled: false,
                    }
                }
                crate::fine_api_ops::BGL_RES_SAMPLER => {
                    let sampler_ty = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
                    let ty = match sampler_ty {
                        crate::fine_api_ops::SAMPLER_FILTERING => {
                            wgpu::SamplerBindingType::Filtering
                        }
                        crate::fine_api_ops::SAMPLER_NON_FILTERING => {
                            wgpu::SamplerBindingType::NonFiltering
                        }
                        crate::fine_api_ops::SAMPLER_COMPARISON => {
                            wgpu::SamplerBindingType::Comparison
                        }
                        other => {
                            return Err(format!(
                                "create_bind_group_layout: unknown sampler type {other}"
                            ))
                        }
                    };
                    wgpu::BindingType::Sampler(ty)
                }
                other => {
                    return Err(format!("create_bind_group_layout: unknown resource kind {other}"))
                }
            };
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility,
                ty,
                count: None,
            });
        }
        let bgl = self
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("kmp-wgpu-bgl"),
                entries: &entries,
            });
        Ok(Box::into_raw(Box::new(bgl)))
    }


    /// layouts blob: u32 count; then u64 bgl_handle × count（P1 通常 1）
    ///
    /// # Safety
    /// Each `bgl_handle` in `layouts_blob` must be a live pointer from [`Self::create_bind_group_layout`].
    pub unsafe fn create_pipeline_layout(
        &self,
        layouts_blob: &[u8],
    ) -> Result<*mut wgpu::PipelineLayout, String> {
        let mut i = 0usize;
        let count = crate::fine_api_ops::read_u32(layouts_blob, &mut i)? as usize;
        if count > 4 {
            return Err("create_pipeline_layout: bad layout count".into());
        }
        let mut owned: Vec<*mut wgpu::BindGroupLayout> = Vec::with_capacity(count);
        for _ in 0..count {
            let h = crate::fine_api_ops::read_u64(layouts_blob, &mut i)?;
            if h == 0 {
                return Err("create_pipeline_layout: null bgl".into());
            }
            owned.push(h as *mut wgpu::BindGroupLayout);
        }
        let refs: Vec<&wgpu::BindGroupLayout> = owned.iter().map(|p| &**p).collect();
        let opt_refs: Vec<Option<&wgpu::BindGroupLayout>> =
            refs.iter().map(|r| Some(*r)).collect();
        let pl = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("kmp-wgpu-pl"),
                bind_group_layouts: &opt_refs,
                immediate_size: 0,
            });
        Ok(Box::into_raw(Box::new(pl)))
    }


    /// entries blob: count + (binding, kind, handle, offset, size)×N
    /// kind 0=buffer, 1=texture_view, 2=sampler；buffer size==0 → whole buffer
    ///
    /// # Safety
    /// `layout` and every handle in `entries_blob` must be live create_* pointers.
    pub unsafe fn create_bind_group(
        &self,
        layout: *mut wgpu::BindGroupLayout,
        entries_blob: &[u8],
    ) -> Result<*mut wgpu::BindGroup, String> {
        if layout.is_null() {
            return Err("create_bind_group: null layout".into());
        }
        let mut i = 0usize;
        let count = crate::fine_api_ops::read_u32(entries_blob, &mut i)? as usize;
        if count == 0 || count > 16 {
            return Err("create_bind_group: bad entry count".into());
        }
        enum Parsed {
            Buffer {
                binding: u32,
                buf: *mut wgpu::Buffer,
                offset: u64,
                size: u64,
            },
            Texture {
                binding: u32,
                view: *mut wgpu::TextureView,
            },
            Sampler {
                binding: u32,
                sampler: *mut wgpu::Sampler,
            },
        }
        let mut parsed: Vec<Parsed> = Vec::with_capacity(count);
        for _ in 0..count {
            let binding = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
            let kind = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
            let handle = crate::fine_api_ops::read_u64(entries_blob, &mut i)?;
            let offset = crate::fine_api_ops::read_u64(entries_blob, &mut i)?;
            let size = crate::fine_api_ops::read_u64(entries_blob, &mut i)?;
            if handle == 0 {
                return Err("create_bind_group: null handle".into());
            }
            match kind {
                0 => parsed.push(Parsed::Buffer {
                    binding,
                    buf: handle as *mut wgpu::Buffer,
                    offset,
                    size,
                }),
                1 => parsed.push(Parsed::Texture {
                    binding,
                    view: handle as *mut wgpu::TextureView,
                }),
                2 => parsed.push(Parsed::Sampler {
                    binding,
                    sampler: handle as *mut wgpu::Sampler,
                }),
                other => {
                    return Err(format!("create_bind_group: unknown resource kind {other}"))
                }
            }
        }
        let wgpu_entries: Vec<wgpu::BindGroupEntry> = parsed
            .iter()
            .map(|p| match p {
                Parsed::Buffer {
                    binding,
                    buf,
                    offset,
                    size,
                } => {
                    let buffer = &**buf;
                    let size_opt = if *size == 0 {
                        None
                    } else {
                        Some(
                            std::num::NonZeroU64::new(*size)
                                .expect("size != 0 checked above"),
                        )
                    };
                    wgpu::BindGroupEntry {
                        binding: *binding,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer,
                            offset: *offset,
                            size: size_opt,
                        }),
                    }
                }
                Parsed::Texture { binding, view } => wgpu::BindGroupEntry {
                    binding: *binding,
                    resource: wgpu::BindingResource::TextureView(&**view),
                },
                Parsed::Sampler { binding, sampler } => wgpu::BindGroupEntry {
                    binding: *binding,
                    resource: wgpu::BindingResource::Sampler(&**sampler),
                },
            })
            .collect();
        let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kmp-wgpu-bg"),
            layout: &*layout,
            entries: &wgpu_entries,
        });
        Ok(Box::into_raw(Box::new(bg)))
    }


    /// vertex_layouts_blob: u32 buffer_count; per buffer: array_stride u32, step_mode u32, attr_count u32;
    /// per attr: location u32, format u32, offset u32.
    /// Optional trailer (ops/Engine): depth_format u32, depth_compare u32, depth_write u32
    /// (`depth_format == 0xFFFFFFFF` → no depth_stencil).
    ///
    /// # Safety
    /// `pipeline_layout` may be null (empty layout). `vs`/`fs` must be live ShaderModule pointers.
    pub unsafe fn create_render_pipeline(
        &self,
        pipeline_layout: *mut wgpu::PipelineLayout,
        vs: *mut wgpu::ShaderModule,
        vs_entry: &str,
        fs: *mut wgpu::ShaderModule,
        fs_entry: &str,
        color_format: u32,
        vertex_layouts_blob: &[u8],
    ) -> Result<*mut wgpu::RenderPipeline, String> {
        if vs.is_null() || fs.is_null() {
            return Err("create_render_pipeline: null shader".into());
        }
        let fmt = map_texture_format(color_format)?;
        let vs_e = if vs_entry.is_empty() { "vs_main" } else { vs_entry };
        let fs_e = if fs_entry.is_empty() { "fs_main" } else { fs_entry };

        let mut i = 0usize;
        let buf_count = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)? as usize;
        if buf_count > 8 {
            return Err("create_render_pipeline: too many vertex buffers".into());
        }
        let mut owned_attrs: Vec<Vec<wgpu::VertexAttribute>> = Vec::with_capacity(buf_count);
        let mut strides: Vec<u64> = Vec::with_capacity(buf_count);
        let mut step_modes: Vec<wgpu::VertexStepMode> = Vec::with_capacity(buf_count);
        for _ in 0..buf_count {
            let array_stride = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)? as u64;
            let step = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)?;
            let step_mode = match step {
                0 => wgpu::VertexStepMode::Vertex,
                1 => wgpu::VertexStepMode::Instance,
                other => {
                    return Err(format!("create_render_pipeline: bad step_mode {other}"));
                }
            };
            let attr_count = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)? as usize;
            if attr_count > 16 {
                return Err("create_render_pipeline: too many attributes".into());
            }
            let mut attrs = Vec::with_capacity(attr_count);
            for _ in 0..attr_count {
                let location = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)?;
                let format =
                    map_vertex_format(crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)?)?;
                let offset = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)? as u64;
                attrs.push(wgpu::VertexAttribute {
                    format,
                    offset,
                    shader_location: location,
                });
            }
            strides.push(array_stride);
            step_modes.push(step_mode);
            owned_attrs.push(attrs);
        }
        let mut layouts: Vec<Option<wgpu::VertexBufferLayout>> = Vec::with_capacity(buf_count);
        for ((stride, attrs), step_mode) in strides
            .iter()
            .zip(owned_attrs.iter())
            .zip(step_modes.iter())
        {
            layouts.push(Some(wgpu::VertexBufferLayout {
                array_stride: *stride,
                step_mode: *step_mode,
                attributes: attrs,
            }));
        }

        let mut depth_stencil: Option<wgpu::DepthStencilState> = None;
        if vertex_layouts_blob.len().saturating_sub(i) >= 12 {
            let depth_format = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)?;
            let depth_compare = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)?;
            let depth_write = crate::fine_api_ops::read_u32(vertex_layouts_blob, &mut i)?;
            if depth_format != 0xFFFF_FFFF {
                let cmp = map_compare(depth_compare)?
                    .unwrap_or(wgpu::CompareFunction::Less);
                depth_stencil = Some(wgpu::DepthStencilState {
                    format: map_texture_format(depth_format)?,
                    depth_write_enabled: Some(depth_write != 0),
                    depth_compare: Some(cmp),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                });
            }
        }

        let empty_pl;
        let layout_ref = if pipeline_layout.is_null() {
            empty_pl = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("kmp-wgpu-empty-pl"),
                bind_group_layouts: &[],
                immediate_size: 0,
            });
            Some(&empty_pl)
        } else {
            Some(&*pipeline_layout)
        };

        let pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kmp-wgpu-render"),
            layout: layout_ref,
            vertex: wgpu::VertexState {
                module: &*vs,
                entry_point: Some(vs_e),
                compilation_options: Default::default(),
                buffers: &layouts,
            },
            fragment: Some(wgpu::FragmentState {
                module: &*fs,
                entry_point: Some(fs_e),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: fmt,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Ok(Box::into_raw(Box::new(pipeline)))
    }

    /// Host write into texture (near queue.write_texture).
    ///
    /// # Safety
    /// `texture` must be live from [`Self::create_texture`].
    pub unsafe fn write_texture(
        &self,
        texture: *mut wgpu::Texture,
        mip_level: u32,
        origin_x: u32,
        origin_y: u32,
        width: u32,
        height: u32,
        depth: u32,
        data: &[u8],
        bytes_per_row: u32,
        rows_per_image: u32,
    ) -> Result<(), String> {
        if texture.is_null() {
            return Err("write_texture: null texture".into());
        }
        if width == 0 || height == 0 || depth == 0 {
            return Err("write_texture: bad size".into());
        }
        if bytes_per_row == 0 || bytes_per_row % 256 != 0 {
            return Err(format!(
                "write_texture: bytes_per_row must be multiple of 256 (got {bytes_per_row})"
            ));
        }
        if bytes_per_row < width * 4 {
            return Err("write_texture: bytes_per_row < width*4".into());
        }
        if rows_per_image < height {
            return Err("write_texture: rows_per_image < height".into());
        }
        let need = (bytes_per_row as usize)
            .saturating_mul(rows_per_image as usize)
            .saturating_mul(depth as usize);
        if data.len() < need {
            return Err(format!(
                "write_texture: data too small (need {need}, got {})",
                data.len()
            ));
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &*texture,
                mip_level,
                origin: wgpu::Origin3d {
                    x: origin_x,
                    y: origin_y,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &data[..need],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(rows_per_image),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: depth,
            },
        );
        Ok(())
    }

    /// Sampler descriptor blob: 9×u32 (filters/address/lod bits/compare).
    pub fn create_sampler(&self, desc_blob: &[u8]) -> Result<*mut wgpu::Sampler, String> {
        let mut i = 0usize;
        let mag = crate::fine_api_ops::read_u32(desc_blob, &mut i)?;
        let min = crate::fine_api_ops::read_u32(desc_blob, &mut i)?;
        let mipmap = crate::fine_api_ops::read_u32(desc_blob, &mut i)?;
        let addr_u = crate::fine_api_ops::read_u32(desc_blob, &mut i)?;
        let addr_v = crate::fine_api_ops::read_u32(desc_blob, &mut i)?;
        let addr_w = crate::fine_api_ops::read_u32(desc_blob, &mut i)?;
        let lod_min = crate::fine_api_ops::read_f32(desc_blob, &mut i)?;
        let lod_max = crate::fine_api_ops::read_f32(desc_blob, &mut i)?;
        let compare = crate::fine_api_ops::read_u32(desc_blob, &mut i)?;
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kmp-wgpu-sampler"),
            address_mode_u: map_address_mode(addr_u)?,
            address_mode_v: map_address_mode(addr_v)?,
            address_mode_w: map_address_mode(addr_w)?,
            mag_filter: map_filter_mode(mag)?,
            min_filter: map_filter_mode(min)?,
            mipmap_filter: map_mipmap_filter_mode(mipmap)?,
            lod_min_clamp: lod_min,
            lod_max_clamp: lod_max,
            compare: map_compare(compare)?,
            anisotropy_clamp: 1,
            border_color: None,
        });
        Ok(Box::into_raw(Box::new(sampler)))
    }
}


impl HeadlessCompute {
    /// `required_mask`: ADR 0008 精选 Feature 位旗（可 0）。
    pub async fn create(downlevel_limits: bool, required_mask: u32) -> Result<Self, String> {
        #[cfg(target_os = "android")]
        let instance = {
            // Android headless：无 Surface 时仍可走 Vulkan|GL
            let mut desc =
                wgpu::InstanceDescriptor::new_with_display_handle(Box::new(AndroidDisplayOwner));
            desc.backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;
            wgpu::Instance::new(desc)
        };
        #[cfg(target_env = "ohos")]
        let instance = {
            // Ohos headless：与 Present 同需 DisplayHandle 标记（target_os=linux + env=ohos）
            let mut desc =
                wgpu::InstanceDescriptor::new_with_display_handle(Box::new(OhosDisplayOwner));
            desc.backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;
            wgpu::Instance::new(desc)
        };
        #[cfg(target_os = "ios")]
        let instance = {
            // iOS headless：无 CAMetalLayer；仅 Metal
            let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
            desc.backends = wgpu::Backends::METAL;
            wgpu::Instance::new(desc)
        };
        #[cfg(target_arch = "wasm32")]
        let instance = {
            let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
            desc.backends = wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL;
            wgpu::Instance::new(desc)
        };
        #[cfg(all(
            not(target_os = "android"),
            not(target_env = "ohos"),
            not(target_os = "ios"),
            not(target_arch = "wasm32")
        ))]
        let instance = {
            let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
            desc.backends = wgpu::Backends::all();
            wgpu::Instance::new(desc)
        };
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| format!("no wgpu adapter (headless): {e}"))?;

        let backend_id = backend_label(adapter.get_info().backend);
        let adapter_limits = adapter.limits();
        let required_limits = if downlevel_limits {
            wgpu::Limits::downlevel_webgl2_defaults()
                .using_resolution(adapter_limits.clone())
                .or_worse_values_from(&adapter_limits)
        } else {
            wgpu::Limits::default()
                .using_resolution(adapter_limits.clone())
                .or_worse_values_from(&adapter_limits)
        };

        let required_features = device_caps::with_optional_timestamp_query(
            &adapter,
            device_caps::validate_required_against_adapter(&adapter, required_mask)?,
        );

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("kmp-wgpu-headless"),
                required_features,
                required_limits,
                memory_hints: Default::default(),
                trace: Default::default(),
                experimental_features: Default::default(),
            })
            .await
            .map_err(|e| format!("request_device (headless): {e}"))?;

        let caps = DeviceCaps::from_adapter_and_device(&adapter, &device);

        Ok(Self {
            device,
            queue,
            backend_id,
            caps,
        })
    }

    /// 粗块：STORAGE in/out + compute dispatch + 同步回读。
    pub async fn run_f32(
        &self,
        wgsl: &str,
        input: &[f32],
        workgroup_count_x: u32,
    ) -> Result<Vec<f32>, String> {
        if input.is_empty() {
            return Err("compute_readback: empty input".into());
        }
        let wg_x = workgroup_count_x.max(1);
        let byte_len = (input.len() * std::mem::size_of::<f32>()) as u64;

        let shader = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("kmp-compute-cs"),
                source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(wgsl)),
            });

        let bgl = self
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("kmp-compute-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: false },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
            });

        let pipeline_layout = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("kmp-compute-pl"),
                bind_group_layouts: &[Some(&bgl)],
                immediate_size: 0,
            });

        let pipeline = self
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("kmp-compute-pipe"),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });

        let in_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kmp-compute-in"),
            size: byte_len,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue
            .write_buffer(&in_buf, 0, bytemuck::cast_slice(input));

        let out_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kmp-compute-out"),
            size: byte_len,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });

        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kmp-compute-staging"),
            size: byte_len,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kmp-compute-bg"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: in_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: out_buf.as_entire_binding(),
                },
            ],
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kmp-compute-enc"),
            });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("kmp-compute-pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(wg_x, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&out_buf, 0, &staging, 0, byte_len);
        self.queue.submit(Some(encoder.finish()));

        let slice = staging.slice(..);
        map_buffer_sync(&self.device, slice).await?;
        let data = slice
            .get_mapped_range()
            .map_err(|e| format!("compute_readback: get_mapped_range: {e}"))?;
        let out: Vec<f32> = bytemuck::cast_slice(&data).to_vec();
        drop(data);
        staging.unmap();
        if out.len() != input.len() {
            return Err(format!(
                "compute_readback: length mismatch out={} in={}",
                out.len(),
                input.len()
            ));
        }
        Ok(out)
    }

    /// P0：按 WebGPU usage 位旗创建 Buffer；返回堆上 `wgpu::Buffer` 裸指针句柄。
    pub fn create_buffer(&self, size_bytes: u64, usage_bits: u32) -> Result<*mut wgpu::Buffer, String> {
        self.fine().create_buffer(size_bytes, usage_bits)
    }

    /// # Safety
    /// `buffer` must be a non-null pointer returned by [`Self::create_buffer`] and not yet destroyed.
    pub unsafe fn write_buffer(
        &self,
        buffer: *mut wgpu::Buffer,
        offset: u64,
        data: &[u8],
    ) -> Result<(), String> {
        self.fine().write_buffer(buffer, offset, data)
    }

    /// # Safety
    /// `buffer` must be null, or a unique pointer from [`Self::create_buffer`] not previously destroyed.
    pub unsafe fn destroy_buffer(buffer: *mut wgpu::Buffer) {
        if buffer.is_null() {
            return;
        }
        drop(Box::from_raw(buffer));
    }

    // --- P1 细 API ---

    pub fn create_shader_module(&self, wgsl: &str) -> Result<*mut wgpu::ShaderModule, String> {
        self.fine().create_shader_module(wgsl)
    }

    /// # Safety
    /// `module` must be null, or a unique pointer from [`Self::create_shader_module`] not previously destroyed.
    pub unsafe fn destroy_shader_module(module: *mut wgpu::ShaderModule) {
        if module.is_null() {
            return;
        }
        drop(Box::from_raw(module));
    }

    /// Nested BGL blob (ADR 0004): count + (binding, visibility, resource_kind, payload)×N
    pub fn create_bind_group_layout(
        &self,
        entries_blob: &[u8],
    ) -> Result<*mut wgpu::BindGroupLayout, String> {
        self.fine().create_bind_group_layout(entries_blob)
    }

    /// # Safety
    /// `bgl` must be null, or a unique pointer from [`Self::create_bind_group_layout`] not previously destroyed.
    pub unsafe fn destroy_bind_group_layout(bgl: *mut wgpu::BindGroupLayout) {
        if bgl.is_null() {
            return;
        }
        drop(Box::from_raw(bgl));
    }

    /// layouts blob: u32 count; then u64 bgl_handle × count（P1 通常 1）
    ///
    /// # Safety
    /// Each `bgl_handle` in `layouts_blob` must be a live pointer from [`Self::create_bind_group_layout`].
    pub unsafe fn create_pipeline_layout(
        &self,
        layouts_blob: &[u8],
    ) -> Result<*mut wgpu::PipelineLayout, String> {
        self.fine().create_pipeline_layout(layouts_blob)
    }

    /// # Safety
    /// `pl` must be null, or a unique pointer from [`Self::create_pipeline_layout`] not previously destroyed.
    pub unsafe fn destroy_pipeline_layout(pl: *mut wgpu::PipelineLayout) {
        if pl.is_null() {
            return;
        }
        drop(Box::from_raw(pl));
    }

    /// # Safety
    /// `pipeline_layout` / `module` must be live pointers from this module's create_* and not destroyed.
    pub unsafe fn create_compute_pipeline(
        &self,
        pipeline_layout: *mut wgpu::PipelineLayout,
        module: *mut wgpu::ShaderModule,
        entry_point: &str,
    ) -> Result<*mut wgpu::ComputePipeline, String> {
        if pipeline_layout.is_null() || module.is_null() {
            return Err("create_compute_pipeline: null layout/module".into());
        }
        let entry = if entry_point.is_empty() {
            "main"
        } else {
            entry_point
        };
        let pipeline = self
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("kmp-wgpu-compute"),
                layout: Some(&*pipeline_layout),
                module: &*module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            });
        Ok(Box::into_raw(Box::new(pipeline)))
    }

    /// # Safety
    /// `p` must be null, or a unique pointer from [`Self::create_compute_pipeline`] not previously destroyed.
    pub unsafe fn destroy_compute_pipeline(p: *mut wgpu::ComputePipeline) {
        if p.is_null() {
            return;
        }
        drop(Box::from_raw(p));
    }

    /// entries blob: count + (binding, kind, handle, offset, size)×N
    /// kind 0=buffer, 1=texture_view, 2=sampler；buffer size==0 → whole buffer
    ///
    /// # Safety
    /// `layout` and every handle in `entries_blob` must be live create_* pointers.
    pub unsafe fn create_bind_group(
        &self,
        layout: *mut wgpu::BindGroupLayout,
        entries_blob: &[u8],
    ) -> Result<*mut wgpu::BindGroup, String> {
        self.fine().create_bind_group(layout, entries_blob)
    }

    /// # Safety
    /// `bg` must be null, or a unique pointer from [`Self::create_bind_group`] not previously destroyed.
    pub unsafe fn destroy_bind_group(bg: *mut wgpu::BindGroup) {
        if bg.is_null() {
            return;
        }
        drop(Box::from_raw(bg));
    }

    // --- P2 Render / Texture ---

    /// # Safety
    /// Returned texture must be destroyed via [`Self::destroy_texture`].
    pub unsafe fn create_texture(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage_bits: u32,
        mip_level_count: u32,
    ) -> Result<*mut wgpu::Texture, String> {
        self.fine().create_texture(width, height, format, usage_bits, mip_level_count)
    }

    /// ADR 0010：带 `depth_or_array_layers` + `view_dimension`。
    ///
    /// # Safety
    /// Returned texture must be destroyed via [`Self::destroy_texture`].
    pub unsafe fn create_texture_ex(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage_bits: u32,
        mip_level_count: u32,
        depth_or_array_layers: u32,
        view_dimension: u32,
    ) -> Result<*mut wgpu::Texture, String> {
        self.fine().create_texture_ex(
            width,
            height,
            format,
            usage_bits,
            mip_level_count,
            depth_or_array_layers,
            view_dimension,
        )
    }

    /// # Safety
    /// `texture` must be a live pointer from [`Self::create_texture`].
    /// `mip_level_count == 0` means remaining levels from `base_mip_level`.
    pub unsafe fn create_texture_view(
        &self,
        texture: *mut wgpu::Texture,
        base_mip_level: u32,
        mip_level_count: u32,
    ) -> Result<*mut wgpu::TextureView, String> {
        self.fine().create_texture_view(texture, base_mip_level, mip_level_count)
    }

    pub unsafe fn create_texture_view_ex(
        &self,
        texture: *mut wgpu::Texture,
        base_mip_level: u32,
        mip_level_count: u32,
        base_array_layer: u32,
        array_layer_count: u32,
        dimension: u32,
    ) -> Result<*mut wgpu::TextureView, String> {
        self.fine().create_texture_view_ex(
            texture,
            base_mip_level,
            mip_level_count,
            base_array_layer,
            array_layer_count,
            dimension,
        )
    }

    pub unsafe fn create_query_set(
        &self,
        ty: u32,
        count: u32,
    ) -> Result<*mut wgpu::QuerySet, String> {
        self.fine().create_query_set(ty, count)
    }

    pub unsafe fn resolve_query_set(
        &self,
        query_set: *mut wgpu::QuerySet,
        first_query: u32,
        query_count: u32,
        destination: *mut wgpu::Buffer,
        destination_offset: u64,
    ) -> Result<(), String> {
        self.fine().resolve_query_set(
            query_set,
            first_query,
            query_count,
            destination,
            destination_offset,
        )
    }

    /// Host write into texture — Present Session 与离屏共用 [`FineGpu::write_texture`]。
    ///
    /// # Safety
    /// `texture` must be live from [`Self::create_texture`].
    pub unsafe fn write_texture(
        &self,
        texture: *mut wgpu::Texture,
        mip_level: u32,
        origin_x: u32,
        origin_y: u32,
        width: u32,
        height: u32,
        depth: u32,
        data: &[u8],
        bytes_per_row: u32,
        rows_per_image: u32,
    ) -> Result<(), String> {
        self.fine().write_texture(
            texture,
            mip_level,
            origin_x,
            origin_y,
            width,
            height,
            depth,
            data,
            bytes_per_row,
            rows_per_image,
        )
    }

    /// Sampler — Present Session 与离屏共用 [`FineGpu::create_sampler`]。
    pub fn create_sampler(&self, desc_blob: &[u8]) -> Result<*mut wgpu::Sampler, String> {
        self.fine().create_sampler(desc_blob)
    }

    /// # Safety
    /// `sampler` must be null or unique create_sampler pointer not previously destroyed.
    pub unsafe fn destroy_sampler(sampler: *mut wgpu::Sampler) {
        if sampler.is_null() {
            return;
        }
        drop(Box::from_raw(sampler));
    }

    /// # Safety
    /// `texture` must be null or unique create_texture pointer not previously destroyed.
    pub unsafe fn destroy_texture(texture: *mut wgpu::Texture) {
        if texture.is_null() {
            return;
        }
        drop(Box::from_raw(texture));
    }

    /// # Safety
    /// `view` must be null or unique create_texture_view pointer not previously destroyed.
    pub unsafe fn destroy_texture_view(view: *mut wgpu::TextureView) {
        if view.is_null() {
            return;
        }
        drop(Box::from_raw(view));
    }

    /// vertex_layouts_blob + optional depth trailer — see FineGpu.
    ///
    /// # Safety
    /// `pipeline_layout` may be null (empty layout). `vs`/`fs` must be live ShaderModule pointers.
    pub unsafe fn create_render_pipeline(
        &self,
        pipeline_layout: *mut wgpu::PipelineLayout,
        vs: *mut wgpu::ShaderModule,
        vs_entry: &str,
        fs: *mut wgpu::ShaderModule,
        fs_entry: &str,
        color_format: u32,
        vertex_layouts_blob: &[u8],
    ) -> Result<*mut wgpu::RenderPipeline, String> {
        self.fine().create_render_pipeline(
            pipeline_layout, vs, vs_entry, fs, fs_entry, color_format, vertex_layouts_blob,
        )
    }

    /// # Safety
    /// `p` must be null or unique create_render_pipeline pointer not previously destroyed.
    pub unsafe fn destroy_render_pipeline(p: *mut wgpu::RenderPipeline) {
        if p.is_null() {
            return;
        }
        drop(Box::from_raw(p));
    }

    /// 回放 Kotlin Encoder 命令包并 submit（ops version=6）。
    ///
    /// # Safety
    /// Every pipeline / bind-group / buffer / texture / view handle in `ops` must be live create_* pointers.
    pub unsafe fn submit_ops(&self, ops: &[u8]) -> Result<(), String> {
        submit_ops_on(&self.device, &self.queue, ops)
    }
}

/// 在任意 Device/Queue 上重放细 API ops（离屏与 Present Session 共用）。
///
/// # Safety
/// Every pipeline / bind-group / buffer / texture / view handle in `ops` must be live create_* pointers.
pub unsafe fn submit_ops_on(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ops: &[u8],
) -> Result<(), String> {
        let cmds = parse_fine_ops(ops)?;
        let mut encoder = device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kmp-wgpu-fine-enc"),
            });
        let mut idx = 0usize;
        while idx < cmds.len() {
            match &cmds[idx] {
                FineCmd::BeginComputePass => {
                    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                        label: Some("kmp-wgpu-fine-cpass"),
                        timestamp_writes: None,
                    });
                    idx += 1;
                    let mut ended = false;
                    while idx < cmds.len() {
                        match cmds[idx] {
                            FineCmd::SetComputePipeline(h) => {
                                if h == 0 {
                                    return Err("submit_ops: null compute pipeline".into());
                                }
                                pass.set_pipeline(&*(h as *mut wgpu::ComputePipeline));
                            }
                            FineCmd::SetBindGroup(index, h) => {
                                if h == 0 {
                                    return Err("submit_ops: null bind_group".into());
                                }
                                pass.set_bind_group(index, &*(h as *mut wgpu::BindGroup), &[]);
                            }
                            FineCmd::Dispatch(x, y, z) => {
                                pass.dispatch_workgroups(x.max(1), y.max(1), z.max(1));
                            }
                            FineCmd::EndComputePass => {
                                ended = true;
                                idx += 1;
                                break;
                            }
                            FineCmd::BeginComputePass | FineCmd::BeginRenderPass { .. } => {
                                return Err("submit_ops: nested pass".into());
                            }
                            FineCmd::CopyBuffer { .. }
                            | FineCmd::CopyTextureToBuffer { .. }
                            | FineCmd::CopyBufferToTexture { .. }
                            | FineCmd::CopyTextureToTexture { .. }
                            | FineCmd::WriteTimestamp { .. } => {
                                return Err("submit_ops: copy inside compute pass".into());
                            }
                            _ => return Err("submit_ops: invalid op in compute pass".into()),
                        }
                        idx += 1;
                    }
                    drop(pass);
                    if !ended {
                        return Err("submit_ops: compute pass not ended".into());
                    }
                }
                FineCmd::BeginRenderPass {
                    view,
                    load_op,
                    clear,
                    depth_view,
                    depth_load_op,
                    clear_depth,
                } => {
                    if *view == 0 {
                        return Err("submit_ops: null color view".into());
                    }
                    let load = match *load_op {
                        crate::fine_api_ops::LOAD_OP_CLEAR => wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear[0] as f64,
                            g: clear[1] as f64,
                            b: clear[2] as f64,
                            a: clear[3] as f64,
                        }),
                        crate::fine_api_ops::LOAD_OP_LOAD => wgpu::LoadOp::Load,
                        other => return Err(format!("submit_ops: bad load_op {other}")),
                    };
                    let depth_stencil_attachment = if *depth_view != 0 {
                        let depth_load = match *depth_load_op {
                            crate::fine_api_ops::LOAD_OP_CLEAR => {
                                wgpu::LoadOp::Clear(*clear_depth)
                            }
                            crate::fine_api_ops::LOAD_OP_LOAD => wgpu::LoadOp::Load,
                            other => {
                                return Err(format!("submit_ops: bad depth_load_op {other}"));
                            }
                        };
                        Some(wgpu::RenderPassDepthStencilAttachment {
                            view: &*(*depth_view as *mut wgpu::TextureView),
                            depth_ops: Some(wgpu::Operations {
                                load: depth_load,
                                store: wgpu::StoreOp::Store,
                            }),
                            stencil_ops: None,
                        })
                    } else {
                        None
                    };
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("kmp-wgpu-fine-rpass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &*(*view as *mut wgpu::TextureView),
                            resolve_target: None,
                            depth_slice: None,
                            ops: wgpu::Operations {
                                load,
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    idx += 1;
                    let mut ended = false;
                    while idx < cmds.len() {
                        match cmds[idx] {
                            FineCmd::SetRenderPipeline(h) => {
                                if h == 0 {
                                    return Err("submit_ops: null render pipeline".into());
                                }
                                pass.set_pipeline(&*(h as *mut wgpu::RenderPipeline));
                            }
                            FineCmd::SetBindGroup(index, h) => {
                                if h == 0 {
                                    return Err("submit_ops: null bind_group".into());
                                }
                                pass.set_bind_group(index, &*(h as *mut wgpu::BindGroup), &[]);
                            }
                            FineCmd::SetVertexBuffer { slot, buffer, offset } => {
                                if buffer == 0 {
                                    return Err("submit_ops: null vertex buffer".into());
                                }
                                pass.set_vertex_buffer(slot, (&*(buffer as *mut wgpu::Buffer)).slice(offset..));
                            }
                            FineCmd::SetIndexBuffer {
                                buffer,
                                offset,
                                index_format,
                            } => {
                                if buffer == 0 {
                                    return Err("submit_ops: null index buffer".into());
                                }
                                let fmt = match index_format {
                                    crate::fine_api_ops::INDEX_UINT16 => wgpu::IndexFormat::Uint16,
                                    crate::fine_api_ops::INDEX_UINT32 => wgpu::IndexFormat::Uint32,
                                    other => {
                                        return Err(format!("submit_ops: bad index format {other}"));
                                    }
                                };
                                pass.set_index_buffer(
                                    (&*(buffer as *mut wgpu::Buffer)).slice(offset..),
                                    fmt,
                                );
                            }
                            FineCmd::Draw {
                                vertex_count,
                                instance_count,
                                first_vertex,
                                first_instance,
                            } => {
                                pass.draw(
                                    first_vertex..(first_vertex + vertex_count),
                                    first_instance..(first_instance + instance_count.max(1)),
                                );
                            }
                            FineCmd::DrawIndexed {
                                index_count,
                                instance_count,
                                first_index,
                                base_vertex,
                                first_instance,
                            } => {
                                pass.draw_indexed(
                                    first_index..(first_index + index_count),
                                    base_vertex,
                                    first_instance..(first_instance + instance_count.max(1)),
                                );
                            }
                            FineCmd::EndRenderPass => {
                                ended = true;
                                idx += 1;
                                break;
                            }
                            FineCmd::BeginComputePass | FineCmd::BeginRenderPass { .. } => {
                                return Err("submit_ops: nested pass".into());
                            }
                            FineCmd::CopyBuffer { .. }
                            | FineCmd::CopyTextureToBuffer { .. }
                            | FineCmd::CopyBufferToTexture { .. }
                            | FineCmd::CopyTextureToTexture { .. }
                            | FineCmd::WriteTimestamp { .. } => {
                                return Err("submit_ops: copy inside render pass".into());
                            }
                            _ => return Err("submit_ops: invalid op in render pass".into()),
                        }
                        idx += 1;
                    }
                    drop(pass);
                    if !ended {
                        return Err("submit_ops: render pass not ended".into());
                    }
                }
                FineCmd::CopyBuffer {
                    src,
                    src_off,
                    dst,
                    dst_off,
                    size,
                } => {
                    if *src == 0 || *dst == 0 || *size == 0 {
                        return Err("submit_ops: bad copy args".into());
                    }
                    encoder.copy_buffer_to_buffer(
                        &*(*src as *mut wgpu::Buffer),
                        *src_off,
                        &*(*dst as *mut wgpu::Buffer),
                        *dst_off,
                        *size,
                    );
                    idx += 1;
                }
                FineCmd::CopyTextureToBuffer {
                    texture,
                    mip_level,
                    origin_x,
                    origin_y,
                    buffer,
                    buffer_offset,
                    bytes_per_row,
                    rows_per_image,
                    width,
                    height,
                    depth,
                } => {
                    if *texture == 0 || *buffer == 0 || *width == 0 || *height == 0 || *depth == 0 {
                        return Err("submit_ops: bad copy_texture_to_buffer args".into());
                    }
                    if *bytes_per_row == 0 || *bytes_per_row % 256 != 0 {
                        return Err(format!(
                            "submit_ops: bytes_per_row must be multiple of 256 (got {})",
                            *bytes_per_row
                        ));
                    }
                    encoder.copy_texture_to_buffer(
                        wgpu::TexelCopyTextureInfo {
                            texture: &*(*texture as *mut wgpu::Texture),
                            mip_level: *mip_level,
                            origin: wgpu::Origin3d {
                                x: *origin_x,
                                y: *origin_y,
                                z: 0,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        wgpu::TexelCopyBufferInfo {
                            buffer: &*(*buffer as *mut wgpu::Buffer),
                            layout: wgpu::TexelCopyBufferLayout {
                                offset: *buffer_offset,
                                bytes_per_row: Some(*bytes_per_row),
                                rows_per_image: Some(*rows_per_image),
                            },
                        },
                        wgpu::Extent3d {
                            width: *width,
                            height: *height,
                            depth_or_array_layers: *depth,
                        },
                    );
                    idx += 1;
                }
                FineCmd::CopyBufferToTexture {
                    buffer,
                    buffer_offset,
                    bytes_per_row,
                    rows_per_image,
                    texture,
                    mip_level,
                    origin_x,
                    origin_y,
                    width,
                    height,
                    depth,
                } => {
                    if *buffer == 0 || *texture == 0 || *width == 0 || *height == 0 || *depth == 0 {
                        return Err("submit_ops: bad copy_buffer_to_texture args".into());
                    }
                    if *bytes_per_row == 0 || *bytes_per_row % 256 != 0 {
                        return Err(format!(
                            "submit_ops: bytes_per_row must be multiple of 256 (got {})",
                            *bytes_per_row
                        ));
                    }
                    encoder.copy_buffer_to_texture(
                        wgpu::TexelCopyBufferInfo {
                            buffer: &*(*buffer as *mut wgpu::Buffer),
                            layout: wgpu::TexelCopyBufferLayout {
                                offset: *buffer_offset,
                                bytes_per_row: Some(*bytes_per_row),
                                rows_per_image: Some(*rows_per_image),
                            },
                        },
                        wgpu::TexelCopyTextureInfo {
                            texture: &*(*texture as *mut wgpu::Texture),
                            mip_level: *mip_level,
                            origin: wgpu::Origin3d {
                                x: *origin_x,
                                y: *origin_y,
                                z: 0,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        wgpu::Extent3d {
                            width: *width,
                            height: *height,
                            depth_or_array_layers: *depth,
                        },
                    );
                    idx += 1;
                }
                FineCmd::WriteTimestamp {
                    query_set,
                    query_index,
                } => {
                    if *query_set == 0 {
                        return Err("submit_ops: null query_set".into());
                    }
                    encoder.write_timestamp(
                        &*(*query_set as *mut wgpu::QuerySet),
                        *query_index,
                    );
                    idx += 1;
                }
                FineCmd::CopyTextureToTexture {
                    src,
                    src_mip,
                    src_ox,
                    src_oy,
                    src_oz,
                    dst,
                    dst_mip,
                    dst_ox,
                    dst_oy,
                    dst_oz,
                    width,
                    height,
                    depth,
                } => {
                    if *src == 0 || *dst == 0 || *width == 0 || *height == 0 || *depth == 0 {
                        return Err("submit_ops: bad copy_texture_to_texture args".into());
                    }
                    encoder.copy_texture_to_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &*(*src as *mut wgpu::Texture),
                            mip_level: *src_mip,
                            origin: wgpu::Origin3d {
                                x: *src_ox,
                                y: *src_oy,
                                z: *src_oz,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        wgpu::TexelCopyTextureInfo {
                            texture: &*(*dst as *mut wgpu::Texture),
                            mip_level: *dst_mip,
                            origin: wgpu::Origin3d {
                                x: *dst_ox,
                                y: *dst_oy,
                                z: *dst_oz,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        wgpu::Extent3d {
                            width: *width,
                            height: *height,
                            depth_or_array_layers: *depth,
                        },
                    );
                    idx += 1;
                }
                FineCmd::EndComputePass | FineCmd::EndRenderPass => {
                    return Err("submit_ops: end pass without begin".into());
                }
                FineCmd::SetComputePipeline(_)
                | FineCmd::SetRenderPipeline(_)
                | FineCmd::SetBindGroup(_, _)
                | FineCmd::Dispatch(_, _, _)
                | FineCmd::SetVertexBuffer { .. }
                | FineCmd::SetIndexBuffer { .. }
                | FineCmd::Draw { .. }
                | FineCmd::DrawIndexed { .. } => {
                    return Err("submit_ops: pass op outside pass".into());
                }
            }
        }
        queue.submit(Some(encoder.finish()));
        Ok(())
}

impl HeadlessCompute {
    /// 同步 map 读 MAP_READ buffer 全文到 out；返回字节数。
    ///
    /// # Safety
    /// `buffer` must be a live pointer from [`Self::create_buffer`] with `MAP_READ` usage.
    pub async unsafe fn map_read(
        &self,
        buffer: *mut wgpu::Buffer,
        out: &mut [u8],
    ) -> Result<usize, String> {
        if buffer.is_null() {
            return Err("map_read: null buffer".into());
        }
        let buf = &*buffer;
        let size = buf.size() as usize;
        if out.len() < size {
            return Err("map_read: out buffer too small".into());
        }
        let slice = buf.slice(..);
        map_buffer_sync(&self.device, slice).await?;
        let data = slice
            .get_mapped_range()
            .map_err(|e| format!("map_read: get_mapped_range: {e}"))?;
        out[..size].copy_from_slice(&data);
        drop(data);
        buf.unmap();
        Ok(size)
    }
}

enum FineCmd {
    BeginComputePass,
    SetComputePipeline(u64),
    SetBindGroup(u32, u64),
    Dispatch(u32, u32, u32),
    EndComputePass,
    CopyBuffer {
        src: u64,
        src_off: u64,
        dst: u64,
        dst_off: u64,
        size: u64,
    },
    BeginRenderPass {
        view: u64,
        load_op: u32,
        clear: [f32; 4],
        depth_view: u64,
        depth_load_op: u32,
        clear_depth: f32,
    },
    EndRenderPass,
    SetRenderPipeline(u64),
    SetVertexBuffer {
        slot: u32,
        buffer: u64,
        offset: u64,
    },
    SetIndexBuffer {
        buffer: u64,
        offset: u64,
        index_format: u32,
    },
    Draw {
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    },
    DrawIndexed {
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        base_vertex: i32,
        first_instance: u32,
    },
    CopyTextureToBuffer {
        texture: u64,
        mip_level: u32,
        origin_x: u32,
        origin_y: u32,
        buffer: u64,
        buffer_offset: u64,
        bytes_per_row: u32,
        rows_per_image: u32,
        width: u32,
        height: u32,
        depth: u32,
    },
    CopyBufferToTexture {
        buffer: u64,
        buffer_offset: u64,
        bytes_per_row: u32,
        rows_per_image: u32,
        texture: u64,
        mip_level: u32,
        origin_x: u32,
        origin_y: u32,
        width: u32,
        height: u32,
        depth: u32,
    },
    CopyTextureToTexture {
        src: u64,
        src_mip: u32,
        src_ox: u32,
        src_oy: u32,
        src_oz: u32,
        dst: u64,
        dst_mip: u32,
        dst_ox: u32,
        dst_oy: u32,
        dst_oz: u32,
        width: u32,
        height: u32,
        depth: u32,
    },
    WriteTimestamp {
        query_set: u64,
        query_index: u32,
    },
}

fn parse_fine_ops(ops: &[u8]) -> Result<Vec<FineCmd>, String> {
    let mut i = 0usize;
    let ver = crate::fine_api_ops::read_u32(ops, &mut i)?;
    if ver != crate::fine_api_ops::OPS_VERSION {
        return Err(format!("submit_ops: bad version {ver} (need v6)"));
    }
    let op_count = crate::fine_api_ops::read_u32(ops, &mut i)? as usize;
    let mut cmds = Vec::with_capacity(op_count);
    for _ in 0..op_count {
        let op = crate::fine_api_ops::read_u32(ops, &mut i)?;
        let cmd = match op {
            crate::fine_api_ops::OP_BEGIN_COMPUTE_PASS => FineCmd::BeginComputePass,
            crate::fine_api_ops::OP_SET_COMPUTE_PIPELINE => {
                FineCmd::SetComputePipeline(crate::fine_api_ops::read_u64(ops, &mut i)?)
            }
            crate::fine_api_ops::OP_SET_BIND_GROUP => FineCmd::SetBindGroup(
                crate::fine_api_ops::read_u32(ops, &mut i)?,
                crate::fine_api_ops::read_u64(ops, &mut i)?,
            ),
            crate::fine_api_ops::OP_DISPATCH => FineCmd::Dispatch(
                crate::fine_api_ops::read_u32(ops, &mut i)?,
                crate::fine_api_ops::read_u32(ops, &mut i)?,
                crate::fine_api_ops::read_u32(ops, &mut i)?,
            ),
            crate::fine_api_ops::OP_END_COMPUTE_PASS => FineCmd::EndComputePass,
            crate::fine_api_ops::OP_COPY_BUFFER_TO_BUFFER => FineCmd::CopyBuffer {
                src: crate::fine_api_ops::read_u64(ops, &mut i)?,
                src_off: crate::fine_api_ops::read_u64(ops, &mut i)?,
                dst: crate::fine_api_ops::read_u64(ops, &mut i)?,
                dst_off: crate::fine_api_ops::read_u64(ops, &mut i)?,
                size: crate::fine_api_ops::read_u64(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_BEGIN_RENDER_PASS => FineCmd::BeginRenderPass {
                view: crate::fine_api_ops::read_u64(ops, &mut i)?,
                load_op: crate::fine_api_ops::read_u32(ops, &mut i)?,
                clear: [
                    crate::fine_api_ops::read_f32(ops, &mut i)?,
                    crate::fine_api_ops::read_f32(ops, &mut i)?,
                    crate::fine_api_ops::read_f32(ops, &mut i)?,
                    crate::fine_api_ops::read_f32(ops, &mut i)?,
                ],
                depth_view: crate::fine_api_ops::read_u64(ops, &mut i)?,
                depth_load_op: crate::fine_api_ops::read_u32(ops, &mut i)?,
                clear_depth: crate::fine_api_ops::read_f32(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_END_RENDER_PASS => FineCmd::EndRenderPass,
            crate::fine_api_ops::OP_SET_RENDER_PIPELINE => {
                FineCmd::SetRenderPipeline(crate::fine_api_ops::read_u64(ops, &mut i)?)
            }
            crate::fine_api_ops::OP_SET_VERTEX_BUFFER => FineCmd::SetVertexBuffer {
                slot: crate::fine_api_ops::read_u32(ops, &mut i)?,
                buffer: crate::fine_api_ops::read_u64(ops, &mut i)?,
                offset: crate::fine_api_ops::read_u64(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_SET_INDEX_BUFFER => FineCmd::SetIndexBuffer {
                buffer: crate::fine_api_ops::read_u64(ops, &mut i)?,
                offset: crate::fine_api_ops::read_u64(ops, &mut i)?,
                index_format: crate::fine_api_ops::read_u32(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_DRAW => FineCmd::Draw {
                vertex_count: crate::fine_api_ops::read_u32(ops, &mut i)?,
                instance_count: crate::fine_api_ops::read_u32(ops, &mut i)?,
                first_vertex: crate::fine_api_ops::read_u32(ops, &mut i)?,
                first_instance: crate::fine_api_ops::read_u32(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_DRAW_INDEXED => FineCmd::DrawIndexed {
                index_count: crate::fine_api_ops::read_u32(ops, &mut i)?,
                instance_count: crate::fine_api_ops::read_u32(ops, &mut i)?,
                first_index: crate::fine_api_ops::read_u32(ops, &mut i)?,
                base_vertex: crate::fine_api_ops::read_u32(ops, &mut i)? as i32,
                first_instance: crate::fine_api_ops::read_u32(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_COPY_TEXTURE_TO_BUFFER => FineCmd::CopyTextureToBuffer {
                texture: crate::fine_api_ops::read_u64(ops, &mut i)?,
                mip_level: crate::fine_api_ops::read_u32(ops, &mut i)?,
                origin_x: crate::fine_api_ops::read_u32(ops, &mut i)?,
                origin_y: crate::fine_api_ops::read_u32(ops, &mut i)?,
                buffer: crate::fine_api_ops::read_u64(ops, &mut i)?,
                buffer_offset: crate::fine_api_ops::read_u64(ops, &mut i)?,
                bytes_per_row: crate::fine_api_ops::read_u32(ops, &mut i)?,
                rows_per_image: crate::fine_api_ops::read_u32(ops, &mut i)?,
                width: crate::fine_api_ops::read_u32(ops, &mut i)?,
                height: crate::fine_api_ops::read_u32(ops, &mut i)?,
                depth: crate::fine_api_ops::read_u32(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_COPY_BUFFER_TO_TEXTURE => FineCmd::CopyBufferToTexture {
                buffer: crate::fine_api_ops::read_u64(ops, &mut i)?,
                buffer_offset: crate::fine_api_ops::read_u64(ops, &mut i)?,
                bytes_per_row: crate::fine_api_ops::read_u32(ops, &mut i)?,
                rows_per_image: crate::fine_api_ops::read_u32(ops, &mut i)?,
                texture: crate::fine_api_ops::read_u64(ops, &mut i)?,
                mip_level: crate::fine_api_ops::read_u32(ops, &mut i)?,
                origin_x: crate::fine_api_ops::read_u32(ops, &mut i)?,
                origin_y: crate::fine_api_ops::read_u32(ops, &mut i)?,
                width: crate::fine_api_ops::read_u32(ops, &mut i)?,
                height: crate::fine_api_ops::read_u32(ops, &mut i)?,
                depth: crate::fine_api_ops::read_u32(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_COPY_TEXTURE_TO_TEXTURE => FineCmd::CopyTextureToTexture {
                src: crate::fine_api_ops::read_u64(ops, &mut i)?,
                src_mip: crate::fine_api_ops::read_u32(ops, &mut i)?,
                src_ox: crate::fine_api_ops::read_u32(ops, &mut i)?,
                src_oy: crate::fine_api_ops::read_u32(ops, &mut i)?,
                src_oz: crate::fine_api_ops::read_u32(ops, &mut i)?,
                dst: crate::fine_api_ops::read_u64(ops, &mut i)?,
                dst_mip: crate::fine_api_ops::read_u32(ops, &mut i)?,
                dst_ox: crate::fine_api_ops::read_u32(ops, &mut i)?,
                dst_oy: crate::fine_api_ops::read_u32(ops, &mut i)?,
                dst_oz: crate::fine_api_ops::read_u32(ops, &mut i)?,
                width: crate::fine_api_ops::read_u32(ops, &mut i)?,
                height: crate::fine_api_ops::read_u32(ops, &mut i)?,
                depth: crate::fine_api_ops::read_u32(ops, &mut i)?,
            },
            crate::fine_api_ops::OP_WRITE_TIMESTAMP => FineCmd::WriteTimestamp {
                query_set: crate::fine_api_ops::read_u64(ops, &mut i)?,
                query_index: crate::fine_api_ops::read_u32(ops, &mut i)?,
            },
            other => return Err(format!("submit_ops: unknown op {other}")),
        };
        cmds.push(cmd);
    }
    Ok(cmds)
}

fn map_buffer_usage(bits: u32) -> wgpu::BufferUsages {
    let mut u = wgpu::BufferUsages::empty();
    if bits & 0x1 != 0 {
        u |= wgpu::BufferUsages::MAP_READ;
    }
    if bits & 0x2 != 0 {
        u |= wgpu::BufferUsages::MAP_WRITE;
    }
    if bits & 0x4 != 0 {
        u |= wgpu::BufferUsages::COPY_SRC;
    }
    if bits & 0x8 != 0 {
        u |= wgpu::BufferUsages::COPY_DST;
    }
    if bits & 0x10 != 0 {
        u |= wgpu::BufferUsages::INDEX;
    }
    if bits & 0x20 != 0 {
        u |= wgpu::BufferUsages::VERTEX;
    }
    if bits & 0x40 != 0 {
        u |= wgpu::BufferUsages::UNIFORM;
    }
    if bits & 0x80 != 0 {
        u |= wgpu::BufferUsages::STORAGE;
    }
    // Kotlin BufferUsage.QUERY_RESOLVE = 0x200
    if bits & 0x200 != 0 {
        u |= wgpu::BufferUsages::QUERY_RESOLVE;
    }
    if u.is_empty() {
        u = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    }
    u
}

fn map_texture_usage(bits: u32) -> wgpu::TextureUsages {
    let mut u = wgpu::TextureUsages::empty();
    if bits & 0x01 != 0 {
        u |= wgpu::TextureUsages::COPY_SRC;
    }
    if bits & 0x02 != 0 {
        u |= wgpu::TextureUsages::COPY_DST;
    }
    if bits & 0x04 != 0 {
        u |= wgpu::TextureUsages::TEXTURE_BINDING;
    }
    if bits & 0x10 != 0 {
        u |= wgpu::TextureUsages::RENDER_ATTACHMENT;
    }
    u
}

fn map_filter_mode(v: u32) -> Result<wgpu::FilterMode, String> {
    match v {
        0 => Ok(wgpu::FilterMode::Nearest),
        1 => Ok(wgpu::FilterMode::Linear),
        other => Err(format!("bad filter mode {other}")),
    }
}

fn map_mipmap_filter_mode(v: u32) -> Result<wgpu::MipmapFilterMode, String> {
    match v {
        0 => Ok(wgpu::MipmapFilterMode::Nearest),
        1 => Ok(wgpu::MipmapFilterMode::Linear),
        other => Err(format!("bad mipmap filter mode {other}")),
    }
}

fn map_address_mode(v: u32) -> Result<wgpu::AddressMode, String> {
    match v {
        0 => Ok(wgpu::AddressMode::ClampToEdge),
        1 => Ok(wgpu::AddressMode::Repeat),
        2 => Ok(wgpu::AddressMode::MirrorRepeat),
        other => Err(format!("bad address mode {other}")),
    }
}

fn map_compare(v: u32) -> Result<Option<wgpu::CompareFunction>, String> {
    match v {
        0 => Ok(None),
        1 => Ok(Some(wgpu::CompareFunction::Never)),
        2 => Ok(Some(wgpu::CompareFunction::Less)),
        3 => Ok(Some(wgpu::CompareFunction::Equal)),
        4 => Ok(Some(wgpu::CompareFunction::LessEqual)),
        5 => Ok(Some(wgpu::CompareFunction::Greater)),
        6 => Ok(Some(wgpu::CompareFunction::NotEqual)),
        7 => Ok(Some(wgpu::CompareFunction::GreaterEqual)),
        8 => Ok(Some(wgpu::CompareFunction::Always)),
        other => Err(format!("bad compare function {other}")),
    }
}

fn map_texture_format(format: u32) -> Result<wgpu::TextureFormat, String> {
    match format {
        crate::fine_api_ops::TEX_FORMAT_RGBA8_UNORM => Ok(wgpu::TextureFormat::Rgba8Unorm),
        crate::fine_api_ops::TEX_FORMAT_RGBA8_UNORM_SRGB => Ok(wgpu::TextureFormat::Rgba8UnormSrgb),
        crate::fine_api_ops::TEX_FORMAT_DEPTH24_PLUS => Ok(wgpu::TextureFormat::Depth24Plus),
        crate::fine_api_ops::TEX_FORMAT_BGRA8_UNORM => Ok(wgpu::TextureFormat::Bgra8Unorm),
        crate::fine_api_ops::TEX_FORMAT_BGRA8_UNORM_SRGB => Ok(wgpu::TextureFormat::Bgra8UnormSrgb),
        crate::fine_api_ops::TEX_FORMAT_RGBA16_FLOAT => Ok(wgpu::TextureFormat::Rgba16Float),
        crate::fine_api_ops::TEX_FORMAT_DEPTH32_FLOAT => Ok(wgpu::TextureFormat::Depth32Float),
        crate::fine_api_ops::TEX_FORMAT_RG11B10_UFLOAT => Ok(wgpu::TextureFormat::Rg11b10Ufloat),
        other => Err(format!("unsupported texture format {other}")),
    }
}

fn map_vertex_format(format: u32) -> Result<wgpu::VertexFormat, String> {
    match format {
        crate::fine_api_ops::VF_FLOAT32 => Ok(wgpu::VertexFormat::Float32),
        crate::fine_api_ops::VF_FLOAT32X2 => Ok(wgpu::VertexFormat::Float32x2),
        crate::fine_api_ops::VF_FLOAT32X3 => Ok(wgpu::VertexFormat::Float32x3),
        crate::fine_api_ops::VF_FLOAT32X4 => Ok(wgpu::VertexFormat::Float32x4),
        other => Err(format!("unsupported vertex format {other}")),
    }
}

async fn map_buffer_sync(
    device: &wgpu::Device,
    slice: wgpu::BufferSlice<'_>,
) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let (tx, rx) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv()
            .map_err(|_| "compute_readback: map channel closed".to_string())?
            .map_err(|e| format!("compute_readback: map_async: {e}"))
    }
    #[cfg(target_arch = "wasm32")]
    {
        use std::cell::RefCell;
        use std::rc::Rc;
        let done: Rc<RefCell<Option<Result<(), wgpu::BufferAsyncError>>>> =
            Rc::new(RefCell::new(None));
        let done2 = done.clone();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            *done2.borrow_mut() = Some(r);
        });
        let mut spins = 0u32;
        loop {
            let _ = device.poll(wgpu::PollType::Poll);
            if let Some(r) = done.borrow_mut().take() {
                return r.map_err(|e| format!("compute_readback: map_async: {e}"));
            }
            spins += 1;
            if spins > 10_000 {
                return Err("compute_readback: map_async timeout".into());
            }
            // 让出事件循环，避免卡死浏览器
            let p = js_sys::Promise::new(&mut |resolve, _reject| {
                let _ = web_sys::window().map(|w| {
                    let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 0);
                });
            });
            let _ = wasm_bindgen_futures::JsFuture::from(p).await;
        }
    }
}

#[cfg(target_os = "android")]
#[derive(Debug)]
pub(crate) struct AndroidDisplayOwner;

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
pub(crate) struct OhosDisplayOwner;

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
