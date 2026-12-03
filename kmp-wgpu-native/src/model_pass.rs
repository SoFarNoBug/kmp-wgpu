//! ModelPass — 独立网格 Present（非 FullscreenPass）。ADR 0021/0022：UV+bary + baseColor + MR + displayMode。

use crate::error_bridge::{install_uncaptured_handler, ErrorSink, CODE_SURFACE};
use crate::fullscreen_pass::backend_label;

const MAX_LIGHTS: usize = 8;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ModelFrameUniforms {
    pub mvp: [[f32; 4]; 4],
    pub color: [f32; 4],
    pub eye_pos: [f32; 4], // xyz + use_tex in w
    pub mr_lit_count: [f32; 4], // metallic, roughness, lit, light_count
    pub light_dirs: [[f32; 4]; MAX_LIGHTS],
    pub light_cols: [[f32; 4]; MAX_LIGHTS], // rgb + intensity
    pub mode_params: [f32; 4], // x=displayMode 0 textured / 1 solid / 2 wireframe
}

unsafe impl bytemuck::Pod for ModelFrameUniforms {}
unsafe impl bytemuck::Zeroable for ModelFrameUniforms {}

const MODEL_WGSL: &str = r#"
struct Uniforms {
  mvp: mat4x4<f32>,
  color: vec4<f32>,
  eye_pos: vec4<f32>,
  mr_lit_count: vec4<f32>,
  light_dirs: array<vec4<f32>, 8>,
  light_cols: array<vec4<f32>, 8>,
  mode_params: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var base_tex: texture_2d<f32>;
@group(0) @binding(2) var base_samp: sampler;

struct VsIn {
  @location(0) pos: vec3<f32>,
  @location(1) nrm: vec3<f32>,
  @location(2) uv: vec2<f32>,
  @location(3) bary: vec3<f32>,
};
struct VsOut {
  @builtin(position) clip: vec4<f32>,
  @location(0) nrm: vec3<f32>,
  @location(1) pos: vec3<f32>,
  @location(2) uv: vec2<f32>,
  @location(3) bary: vec3<f32>,
};

@vertex
fn vs_main(v: VsIn) -> VsOut {
  var o: VsOut;
  o.clip = u.mvp * vec4<f32>(v.pos, 1.0);
  o.nrm = v.nrm;
  o.pos = v.pos;
  o.uv = v.uv;
  o.bary = v.bary;
  return o;
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
  return f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - cos_theta, 5.0);
}
fn distribution_ggx(n: vec3<f32>, h: vec3<f32>, roughness: f32) -> f32 {
  let a = roughness * roughness;
  let a2 = a * a;
  let nh = max(dot(n, h), 0.0);
  let nh2 = nh * nh;
  let denom = (nh2 * (a2 - 1.0) + 1.0);
  return a2 / (3.14159265 * denom * denom);
}
fn geometry_schlick_ggx(nv: f32, roughness: f32) -> f32 {
  let r = roughness + 1.0;
  let k = (r * r) / 8.0;
  return nv / (nv * (1.0 - k) + k);
}
fn geometry_smith(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, roughness: f32) -> f32 {
  let ndotv = max(dot(n, v), 0.0);
  let ndotl = max(dot(n, l), 0.0);
  return geometry_schlick_ggx(ndotv, roughness) * geometry_schlick_ggx(ndotl, roughness);
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  // mode: 0 textured / 1 solid / 2 wireframe — textured 必须采样，勿依赖 eye_pos.w（热切易丢）
  if (u.mode_params.x > 1.5) {
    let e = min(min(i.bary.x, i.bary.y), i.bary.z);
    if (e > 0.02) { discard; }
    return vec4<f32>(0.75, 0.75, 0.78, 1.0);
  }
  var base = u.color;
  if (u.mode_params.x < 0.5) {
    base = textureSample(base_tex, base_samp, i.uv) * u.color;
  }
  if (u.mr_lit_count.z < 0.5) {
    return base;
  }
  let n = normalize(i.nrm);
  let v = normalize(u.eye_pos.xyz - i.pos);
  let metallic = clamp(u.mr_lit_count.x, 0.0, 1.0);
  let roughness = clamp(u.mr_lit_count.y, 0.04, 1.0);
  let f0 = mix(vec3<f32>(0.04), base.rgb, metallic);
  var accum = vec3<f32>(0.0);
  let count = i32(u.mr_lit_count.w);
  for (var idx = 0; idx < 8; idx++) {
    if (idx >= count) { break; }
    let l = normalize(-u.light_dirs[idx].xyz);
    let h = normalize(v + l);
    let ndotl = max(dot(n, l), 0.0);
    let radiance = u.light_cols[idx].xyz * u.light_cols[idx].w;
    let ndf = distribution_ggx(n, h, roughness);
    let g = geometry_smith(n, v, l, roughness);
    let f = fresnel_schlick(max(dot(h, v), 0.0), f0);
    let specular = (ndf * g * f) / max(4.0 * max(dot(n, v), 0.0) * ndotl, 0.001);
    let kd = (vec3<f32>(1.0) - f) * (1.0 - metallic);
    accum += (kd * base.rgb / 3.14159265 + specular) * radiance * ndotl;
  }
  accum += base.rgb * 0.03;
  return vec4<f32>(accum, base.a);
}
"#;

/// 对齐 H5 WebGL `antialias: true`：4x MSAA → resolve 到 swapchain（线框 discard 边更干净）。
const MODEL_MSAA_SAMPLES: u32 = 4;

pub struct ModelSessionCore {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
    pub sample_count: u32,
    pub msaa_color_tex: Option<wgpu::Texture>,
    pub msaa_color_view: Option<wgpu::TextureView>,
    pub depth_tex: wgpu::Texture,
    pub depth_view: wgpu::TextureView,
    pub uniform_buf: wgpu::Buffer,
    pub bind_group_layout: wgpu::BindGroupLayout,
    pub bind_group: wgpu::BindGroup,
    pub pipeline: wgpu::RenderPipeline,
    pub sampler: wgpu::Sampler,
    pub base_tex: wgpu::Texture,
    pub base_view: wgpu::TextureView,
    pub vertex_buf: Option<wgpu::Buffer>,
    pub index_buf: Option<wgpu::Buffer>,
    pub index_count: u32,
    pub frame: ModelFrameUniforms,
    pub playing: bool,
    pub backend_id: &'static str,
    pub error_sink: ErrorSink,
}

fn identity_mvp() -> [[f32; 4]; 4] {
    let mut m = [[0.0f32; 4]; 4];
    m[0][0] = 1.0;
    m[1][1] = 1.0;
    m[2][2] = 1.0;
    m[3][3] = 1.0;
    m
}

fn default_frame() -> ModelFrameUniforms {
    ModelFrameUniforms {
        mvp: identity_mvp(),
        color: [0.72, 0.72, 0.74, 1.0],
        eye_pos: [0.0, 0.0, 3.0, 0.0],
        mr_lit_count: [0.0, 1.0, 0.0, 0.0],
        light_dirs: [[0.0; 4]; MAX_LIGHTS],
        light_cols: [[1.0, 1.0, 1.0, 1.0]; MAX_LIGHTS],
        mode_params: [0.0, 0.0, 0.0, 0.0],
    }
}

impl ModelSessionCore {
    pub async fn create_with_surface(
        instance: wgpu::Instance,
        surface: wgpu::Surface<'static>,
        width: u32,
        height: u32,
        downlevel_limits: bool,
    ) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| format!("no wgpu adapter: {e}"))?;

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
                label: Some("kmp-wgpu-model-session"),
                required_features: wgpu::Features::empty(),
                required_limits,
                memory_hints: Default::default(),
                trace: Default::default(),
                experimental_features: Default::default(),
            })
            .await
            .map_err(|e| format!("request_device: {e}"))?;

        let error_sink = ErrorSink::new();
        install_uncaptured_handler(&device, error_sink.clone());

        let caps = surface.get_capabilities(&adapter);
        // 对齐 FullscreenPass / GLES：优先非 sRGB，避免与 WebGL/GL_RGBA 双轨偏暗偏色
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or_else(|| caps.formats.iter().copied().find(|f| f.is_srgb()))
            .unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: width.max(1),
            height: height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        // 表面格式是否支持 4x + resolve：不支持则回落 1（仍可画，线框无 MSAA）
        let sample_count = {
            let feats = adapter.get_texture_format_features(format);
            let msaa_ok = feats.flags.sample_count_supported(MODEL_MSAA_SAMPLES)
                && feats
                    .flags
                    .contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE);
            if msaa_ok {
                MODEL_MSAA_SAMPLES
            } else {
                1
            }
        };
        let (msaa_color_tex, msaa_color_view) = if sample_count > 1 {
            let (t, v) =
                Self::make_msaa_color(&device, format, config.width, config.height, sample_count);
            (Some(t), Some(v))
        } else {
            (None, None)
        };
        let (depth_tex, depth_view) =
            Self::make_depth(&device, config.width, config.height, sample_count);

        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kmp-model-ubo"),
            size: std::mem::size_of::<ModelFrameUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kmp-model-samp"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let (base_tex, base_view) = Self::make_white_tex(&device, &queue);

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kmp-model-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let bind_group = Self::make_bind_group(
            &device,
            &bind_group_layout,
            &uniform_buf,
            &base_view,
            &sampler,
        );
        let pipe_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kmp-model-pipe-layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kmp-model-shader"),
            source: wgpu::ShaderSource::Wgsl(MODEL_WGSL.into()),
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kmp-model-pipeline"),
            layout: Some(&pipe_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 44,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                        wgpu::VertexAttribute {
                            offset: 12,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                        wgpu::VertexAttribute {
                            offset: 24,
                            shader_location: 2,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                        wgpu::VertexAttribute {
                            offset: 32,
                            shader_location: 3,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                    ],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: sample_count,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        Ok(Self {
            device,
            queue,
            surface,
            config,
            sample_count,
            msaa_color_tex,
            msaa_color_view,
            depth_tex,
            depth_view,
            uniform_buf,
            bind_group_layout,
            bind_group,
            pipeline,
            sampler,
            base_tex,
            base_view,
            vertex_buf: None,
            index_buf: None,
            index_count: 0,
            frame: default_frame(),
            playing: true,
            backend_id,
            error_sink,
        })
    }

    fn make_bind_group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        uniform_buf: &wgpu::Buffer,
        view: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kmp-model-bg"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    fn make_white_tex(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kmp-model-white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // 与 baseColor 同 Unorm：对齐 GLES GL_RGBA（勿 UnormSrgb + 非 sRGB surface 再偏一档）
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8, 255, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        (tex, view)
    }

    fn make_msaa_color(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        sample_count: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kmp-model-msaa-color"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        (tex, view)
    }

    fn make_depth(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        sample_count: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kmp-model-depth"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        (tex, view)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.config.width == w && self.config.height == h {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        if self.sample_count > 1 {
            let (t, v) = Self::make_msaa_color(
                &self.device,
                self.config.format,
                w,
                h,
                self.sample_count,
            );
            self.msaa_color_tex = Some(t);
            self.msaa_color_view = Some(v);
        }
        let (tex, view) = Self::make_depth(&self.device, w, h, self.sample_count);
        self.depth_tex = tex;
        self.depth_view = view;
    }

    pub fn set_meshes(&mut self, verts: &[f32], indices: &[u32]) -> Result<(), String> {
        if verts.is_empty() || indices.is_empty() {
            self.vertex_buf = None;
            self.index_buf = None;
            self.index_count = 0;
            return Ok(());
        }
        if verts.len() % 11 != 0 {
            return Err("verts must be interleaved pos3+nrm3+uv2+bary3".into());
        }
        let vbuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kmp-model-vbo"),
            size: (verts.len() * 4) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue
            .write_buffer(&vbuf, 0, bytemuck::cast_slice(verts));
        let ibuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kmp-model-ibo"),
            size: (indices.len() * 4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue
            .write_buffer(&ibuf, 0, bytemuck::cast_slice(indices));
        self.vertex_buf = Some(vbuf);
        self.index_buf = Some(ibuf);
        self.index_count = indices.len() as u32;
        Ok(())
    }

    /// 兼容旧 JNI：单灯 + 无贴图/MR 默认。
    pub fn set_frame(
        &mut self,
        mvp: &[f32; 16],
        color: &[f32; 4],
        lit: bool,
        light_dir: &[f32; 3],
    ) {
        for c in 0..4 {
            for r in 0..4 {
                self.frame.mvp[c][r] = mvp[c * 4 + r];
            }
        }
        self.frame.color = *color;
        self.frame.mr_lit_count[2] = if lit { 1.0 } else { 0.0 };
        self.frame.mr_lit_count[3] = if lit { 1.0 } else { 0.0 };
        self.frame.light_dirs[0] = [light_dir[0], light_dir[1], light_dir[2], 0.0];
        self.frame.light_cols[0] = [1.0, 1.0, 1.0, 1.0];
    }

    pub fn set_material(&mut self, metallic: f32, roughness: f32) {
        self.frame.mr_lit_count[0] = metallic.clamp(0.0, 1.0);
        self.frame.mr_lit_count[1] = roughness.clamp(0.0, 1.0);
    }

    pub fn set_eye(&mut self, eye: &[f32; 3]) {
        self.frame.eye_pos[0] = eye[0];
        self.frame.eye_pos[1] = eye[1];
        self.frame.eye_pos[2] = eye[2];
    }

    /// xyz + optional use_tex（len≥4 时写 eye_pos.w；mode 热切主路径）。
    pub fn set_eye_with_use_tex(&mut self, eye: &[f32]) {
        if eye.len() < 3 {
            return;
        }
        self.frame.eye_pos[0] = eye[0];
        self.frame.eye_pos[1] = eye[1];
        self.frame.eye_pos[2] = eye[2];
        if eye.len() >= 4 {
            self.set_use_texture(eye[3] > 0.5);
        }
    }

    pub fn set_use_texture(&mut self, use_tex: bool) {
        self.frame.eye_pos[3] = if use_tex { 1.0 } else { 0.0 };
    }

    /// 0=textured, 1=solid, 2=wireframe (ADR 0022).
    /// solid/wire 关采样；切回 textured 由 set_base_color_rgba / set_use_texture 再打开（勿依赖清贴图）。
    pub fn set_display_mode(&mut self, mode: u32) {
        let m = mode.min(2) as f32;
        self.frame.mode_params[0] = m;
        if mode != 0 {
            self.set_use_texture(false);
        }
        if mode >= 2 {
            self.frame.mr_lit_count[2] = 0.0;
            self.frame.mr_lit_count[3] = 0.0;
        }
    }

    pub fn set_lights(
        &mut self,
        dirs: &[[f32; 3]],
        colors: &[[f32; 3]],
        intensities: &[f32],
    ) {
        let n = dirs
            .len()
            .min(colors.len())
            .min(intensities.len())
            .min(MAX_LIGHTS);
        self.frame.mr_lit_count[2] = if n > 0 { 1.0 } else { 0.0 };
        self.frame.mr_lit_count[3] = n as f32;
        for i in 0..MAX_LIGHTS {
            if i < n {
                self.frame.light_dirs[i] = [dirs[i][0], dirs[i][1], dirs[i][2], 0.0];
                self.frame.light_cols[i] = [
                    colors[i][0],
                    colors[i][1],
                    colors[i][2],
                    intensities[i].max(0.0),
                ];
            } else {
                self.frame.light_dirs[i] = [0.0; 4];
                self.frame.light_cols[i] = [1.0, 1.0, 1.0, 0.0];
            }
        }
    }

    pub fn set_base_color_rgba(&mut self, rgba: &[u8], width: u32, height: u32) -> Result<(), String> {
        if width == 0 || height == 0 {
            return Err("texture size 0".into());
        }
        let expected = (width as usize) * (height as usize) * 4;
        if rgba.len() < expected {
            return Err("rgba short".into());
        }
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kmp-model-base"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // 对齐 GLES GL_RGBA：按字节直采（与双轨 Present 观感一致；真线性 glTF 另单）
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba[..expected],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        self.base_tex = tex;
        self.base_view = view;
        self.bind_group = Self::make_bind_group(
            &self.device,
            &self.bind_group_layout,
            &self.uniform_buf,
            &self.base_view,
            &self.sampler,
        );
        self.set_use_texture(true);
        Ok(())
    }

    pub fn clear_base_color_texture(&mut self) {
        let (tex, view) = Self::make_white_tex(&self.device, &self.queue);
        self.base_tex = tex;
        self.base_view = view;
        self.bind_group = Self::make_bind_group(
            &self.device,
            &self.bind_group_layout,
            &self.uniform_buf,
            &self.base_view,
            &self.sampler,
        );
        self.set_use_texture(false);
    }

    pub fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
    }

    pub fn last_error(&self) -> (String, String) {
        self.error_sink.last()
    }

    pub fn drain_errors(&self) -> Vec<(String, String)> {
        self.error_sink.drain()
    }

    pub fn tick(&mut self, _dt_secs: f32) -> Result<(), String> {
        if !self.playing {
            return Ok(());
        }
        self.queue
            .write_buffer(&self.uniform_buf, 0, bytemuck::bytes_of(&self.frame));

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                t
            }
            other => {
                let msg = format!("get_current_texture: {other:?}");
                self.error_sink.emit(CODE_SURFACE, &msg);
                return Err(msg);
            }
        };
        let swap_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kmp-model-tick"),
            });
        {
            let clear = wgpu::Color {
                r: 0.02,
                g: 0.08,
                b: 0.18,
                a: 1.0,
            };
            let color_attachment = if let Some(msaa_view) = self.msaa_color_view.as_ref() {
                wgpu::RenderPassColorAttachment {
                    view: msaa_view,
                    resolve_target: Some(&swap_view),
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Discard,
                    },
                }
            } else {
                wgpu::RenderPassColorAttachment {
                    view: &swap_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                }
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kmp-model-pass"),
                color_attachments: &[Some(color_attachment)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let (Some(vb), Some(ib)) = (self.vertex_buf.as_ref(), self.index_buf.as_ref()) {
                if self.index_count > 0 {
                    pass.set_pipeline(&self.pipeline);
                    pass.set_bind_group(0, Some(&self.bind_group), &[]);
                    pass.set_vertex_buffer(0, vb.slice(..));
                    pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..self.index_count, 0, 0..1);
                }
            }
        }
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
        Ok(())
    }
}
