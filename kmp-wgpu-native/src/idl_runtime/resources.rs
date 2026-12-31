use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn op_create_buffer(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("buffer").ok_or("destroyBuffer: missing buffer")?;
    let buf = unsafe { take::<wgpu::Buffer>(h, Kind::Buffer)? };
    buf.destroy();
    Ok(ok_response(|w| {
        w.begin_dict(0);
    }))
}

pub(super) fn op_buffer_map_read(args: &Val) -> Result<Vec<u8>, String> {
    #[cfg(target_arch = "wasm32")]
    { return Err("mapAsync: use kmp_wgpu_idl_call_async on wasm32".into()); }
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
    let res = block_on_native(async {
        poll_wait(dev);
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

pub(super) fn op_buffer_unmap(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("buffer").ok_or("unmap: missing buffer")?;
    let buf = unsafe { get::<wgpu::Buffer>(h, Kind::Buffer)? };
    buf.unmap();
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_create_texture(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_texture(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_create_texture_view(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_texture_view(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("view").ok_or("destroyView: missing view")?;
    let _ = unsafe { take::<wgpu::TextureView>(h, Kind::TextureView)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_create_sampler(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_sampler(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("sampler").ok_or("destroySampler: missing sampler")?;
    let _ = unsafe { take::<wgpu::Sampler>(h, Kind::Sampler)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_create_shader_module(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_shader_module(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("module").ok_or("destroyShaderModule: missing module")?;
    let _ = unsafe { take::<wgpu::ShaderModule>(h, Kind::ShaderModule)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_shader_get_compilation_info(args: &Val) -> Result<Vec<u8>, String> {
    #[cfg(target_arch = "wasm32")]
    { return Err("getCompilationInfo: use kmp_wgpu_idl_call_async on wasm32".into()); }
    let h = args.handle_field("module").ok_or("getCompilationInfo: missing module")?;
    let module = unsafe { get::<wgpu::ShaderModule>(h, Kind::ShaderModule)? };
    let info = block_on_native(module.get_compilation_info());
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

pub(super) fn binding_type_from_layout_entry(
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

pub(super) fn op_create_bgl(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_bgl(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("layout").ok_or("destroyBindGroupLayout: missing layout")?;
    let _ = unsafe { take::<wgpu::BindGroupLayout>(h, Kind::Bgl)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_create_pipeline_layout(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_pipeline_layout(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_create_bind_group(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_bind_group(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("bindGroup").ok_or("destroyBindGroup: missing bind group")?;
    let _ = unsafe { take::<wgpu::BindGroup>(h, Kind::BindGroup)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn parse_constants(stage: &Val) -> Vec<(String, f64)> {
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

pub(super) fn op_create_compute_pipeline(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_compute_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("pipeline").ok_or("destroyComputePipeline: missing pipeline")?;
    let _ = unsafe { take::<IdlComputePipeline>(h, Kind::ComputePipeline)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_create_query_set(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_destroy_query_set(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("querySet").ok_or("destroyQuerySet: missing querySet")?;
    let qs = unsafe { take::<wgpu::QuerySet>(h, Kind::QuerySet)? };
    qs.destroy();
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_import_external_texture(_args: &Val) -> Result<Vec<u8>, String> {
    Err("importExternalTexture is not supported on this backend (upstream wgpu 30 native support is DX12/Metal only and in-progress)".into())
}
