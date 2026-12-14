//! 无窗口 GPU（细 API Device + ComputeReadback 糖共用）。
//!
//! 无 Surface；一次 `run_f32` = pipeline + dispatch + map 回读（粗块糖）。

use std::borrow::Cow;

#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc;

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
    device: wgpu::Device,
    queue: wgpu::Queue,
    pub backend_id: &'static str,
}

impl HeadlessCompute {
    pub async fn create(downlevel_limits: bool) -> Result<Self, String> {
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

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("kmp-wgpu-headless"),
                required_features: wgpu::Features::empty(),
                required_limits,
                memory_hints: Default::default(),
                trace: Default::default(),
                experimental_features: Default::default(),
            })
            .await
            .map_err(|e| format!("request_device (headless): {e}"))?;

        Ok(Self {
            device,
            queue,
            backend_id,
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
        if size_bytes == 0 {
            return Err("create_buffer: size_bytes must be >= 1".into());
        }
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
        if wgsl.is_empty() {
            return Err("create_shader_module: empty wgsl".into());
        }
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("kmp-wgpu-cs"),
                source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(wgsl)),
            });
        Ok(Box::into_raw(Box::new(module)))
    }

    /// # Safety
    /// `module` must be null, or a unique pointer from [`Self::create_shader_module`] not previously destroyed.
    pub unsafe fn destroy_shader_module(module: *mut wgpu::ShaderModule) {
        if module.is_null() {
            return;
        }
        drop(Box::from_raw(module));
    }

    /// entries blob: u32 count; then (binding u32, visibility u32 ignored, kind u32)×count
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
            let _visibility = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
            let kind = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
            let ty = match kind {
                crate::fine_api_ops::BGL_STORAGE_RO => wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                crate::fine_api_ops::BGL_STORAGE_RW => wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                crate::fine_api_ops::BGL_UNIFORM => wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                _ => return Err(format!("create_bind_group_layout: unknown kind {kind}")),
            };
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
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
        let mut i = 0usize;
        let count = crate::fine_api_ops::read_u32(layouts_blob, &mut i)? as usize;
        if count == 0 || count > 4 {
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

    /// entries blob: u32 count; then (binding u32, buffer u64, offset u64, size u64)×count
    /// size==0 → whole buffer
    ///
    /// # Safety
    /// `layout` and every buffer handle in `entries_blob` must be live create_* pointers.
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
        let mut parsed: Vec<(u32, *mut wgpu::Buffer, u64, u64)> = Vec::with_capacity(count);
        for _ in 0..count {
            let binding = crate::fine_api_ops::read_u32(entries_blob, &mut i)?;
            let buf = crate::fine_api_ops::read_u64(entries_blob, &mut i)? as *mut wgpu::Buffer;
            let offset = crate::fine_api_ops::read_u64(entries_blob, &mut i)?;
            let size = crate::fine_api_ops::read_u64(entries_blob, &mut i)?;
            if buf.is_null() {
                return Err("create_bind_group: null buffer".into());
            }
            parsed.push((binding, buf, offset, size));
        }
        let wgpu_entries: Vec<wgpu::BindGroupEntry> = parsed
            .iter()
            .map(|(binding, buf, offset, size)| {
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
            })
            .collect();
        let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kmp-wgpu-bg"),
            layout: &*layout,
            entries: &wgpu_entries,
        });
        Ok(Box::into_raw(Box::new(bg)))
    }

    /// # Safety
    /// `bg` must be null, or a unique pointer from [`Self::create_bind_group`] not previously destroyed.
    pub unsafe fn destroy_bind_group(bg: *mut wgpu::BindGroup) {
        if bg.is_null() {
            return;
        }
        drop(Box::from_raw(bg));
    }

    /// 回放 Kotlin Encoder 命令包并 submit。
    ///
    /// # Safety
    /// Every pipeline / bind-group / buffer handle encoded in `ops` must be live create_* pointers.
    pub unsafe fn submit_ops(&self, ops: &[u8]) -> Result<(), String> {
        let cmds = parse_fine_ops(ops)?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kmp-wgpu-fine-enc"),
            });
        let mut idx = 0usize;
        while idx < cmds.len() {
            match cmds[idx] {
                FineCmd::BeginPass => {
                    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                        label: Some("kmp-wgpu-fine-pass"),
                        timestamp_writes: None,
                    });
                    idx += 1;
                    let mut ended = false;
                    while idx < cmds.len() {
                        match cmds[idx] {
                            FineCmd::SetPipeline(h) => {
                                if h == 0 {
                                    return Err("submit_ops: null pipeline".into());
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
                            FineCmd::EndPass => {
                                ended = true;
                                idx += 1;
                                break;
                            }
                            FineCmd::BeginPass => {
                                return Err("submit_ops: nested compute pass".into());
                            }
                            FineCmd::Copy { .. } => {
                                return Err("submit_ops: copy inside compute pass".into());
                            }
                        }
                        idx += 1;
                    }
                    drop(pass);
                    if !ended {
                        return Err("submit_ops: compute pass not ended".into());
                    }
                }
                FineCmd::Copy {
                    src,
                    src_off,
                    dst,
                    dst_off,
                    size,
                } => {
                    if src == 0 || dst == 0 || size == 0 {
                        return Err("submit_ops: bad copy args".into());
                    }
                    encoder.copy_buffer_to_buffer(
                        &*(src as *mut wgpu::Buffer),
                        src_off,
                        &*(dst as *mut wgpu::Buffer),
                        dst_off,
                        size,
                    );
                    idx += 1;
                }
                FineCmd::EndPass => return Err("submit_ops: end_compute_pass without begin".into()),
                FineCmd::SetPipeline(_) | FineCmd::SetBindGroup(_, _) | FineCmd::Dispatch(_, _, _) => {
                    return Err("submit_ops: compute op outside pass".into());
                }
            }
        }
        self.queue.submit(Some(encoder.finish()));
        Ok(())
    }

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
    BeginPass,
    SetPipeline(u64),
    SetBindGroup(u32, u64),
    Dispatch(u32, u32, u32),
    EndPass,
    Copy {
        src: u64,
        src_off: u64,
        dst: u64,
        dst_off: u64,
        size: u64,
    },
}

fn parse_fine_ops(ops: &[u8]) -> Result<Vec<FineCmd>, String> {
    let mut i = 0usize;
    let ver = crate::fine_api_ops::read_u32(ops, &mut i)?;
    if ver != crate::fine_api_ops::OPS_VERSION {
        return Err(format!("submit_ops: bad version {ver}"));
    }
    let op_count = crate::fine_api_ops::read_u32(ops, &mut i)? as usize;
    let mut cmds = Vec::with_capacity(op_count);
    for _ in 0..op_count {
        let op = crate::fine_api_ops::read_u32(ops, &mut i)?;
        let cmd = match op {
            crate::fine_api_ops::OP_BEGIN_COMPUTE_PASS => FineCmd::BeginPass,
            crate::fine_api_ops::OP_SET_PIPELINE => {
                FineCmd::SetPipeline(crate::fine_api_ops::read_u64(ops, &mut i)?)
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
            crate::fine_api_ops::OP_END_COMPUTE_PASS => FineCmd::EndPass,
            crate::fine_api_ops::OP_COPY_BUFFER_TO_BUFFER => FineCmd::Copy {
                src: crate::fine_api_ops::read_u64(ops, &mut i)?,
                src_off: crate::fine_api_ops::read_u64(ops, &mut i)?,
                dst: crate::fine_api_ops::read_u64(ops, &mut i)?,
                dst_off: crate::fine_api_ops::read_u64(ops, &mut i)?,
                size: crate::fine_api_ops::read_u64(ops, &mut i)?,
            },
            other => return Err(format!("submit_ops: unknown op {other}")),
        };
        cmds.push(cmd);
    }
    Ok(cmds)
}

fn map_buffer_usage(bits: u32) -> wgpu::BufferUsages {
    let mut u = wgpu::BufferUsages::empty();
    // 与 Kotlin BufferUsage 对齐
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
    if bits & 0x40 != 0 {
        u |= wgpu::BufferUsages::UNIFORM;
    }
    if bits & 0x80 != 0 {
        u |= wgpu::BufferUsages::STORAGE;
    }
    if u.is_empty() {
        // 默认可写可拷贝，避免空 usage 创建失败
        u = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    }
    u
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
