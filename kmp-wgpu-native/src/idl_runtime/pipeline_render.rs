use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn parse_color(v: Option<&Val>) -> [f64; 4] {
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

pub(super) fn parse_blend_component(v: &Val) -> Result<wgpu::BlendComponent, String> {
    Ok(wgpu::BlendComponent {
        src_factor: cv::blend_factor(v.str_field("srcFactor").unwrap_or("one"))?,
        dst_factor: cv::blend_factor(v.str_field("dstFactor").unwrap_or("zero"))?,
        operation: cv::blend_operation(v.str_field("operation").unwrap_or("add"))?,
    })
}

pub(super) fn parse_color_target(v: &Val) -> Result<wgpu::ColorTargetState, String> {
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

pub(super) fn parse_stencil_face(v: Option<&Val>) -> Result<wgpu::StencilFaceState, String> {
    let Some(v) = v else { return Ok(wgpu::StencilFaceState::IGNORE) };
    if let Val::Null = v { return Ok(wgpu::StencilFaceState::IGNORE); }
    Ok(wgpu::StencilFaceState {
        compare: cv::compare_function(v.str_field("compare").unwrap_or("always"))?,
        fail_op: cv::stencil_operation(v.str_field("failOp").unwrap_or("keep"))?,
        depth_fail_op: cv::stencil_operation(v.str_field("depthFailOp").unwrap_or("keep"))?,
        pass_op: cv::stencil_operation(v.str_field("passOp").unwrap_or("keep"))?,
    })
}

pub(super) fn parse_depth_stencil(v: &Val) -> Result<wgpu::DepthStencilState, String> {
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

pub(super) fn parse_constants_owned(stage: &Val) -> Vec<(String, f64)> {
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

pub(super) fn parse_entry_point(v: Option<&str>) -> Option<&str> {
    v.filter(|s| !s.is_empty())
}

pub(super) fn op_create_render_pipeline(args: &Val) -> Result<Vec<u8>, String> {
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
        // WebGPU mask is u32; Kotlin Int 0xFFFFFFFF arrives as i64 -1 -> reinterpret low 32 bits.
        mask: ms_val
            .and_then(|m| m.field("mask"))
            .and_then(|v| v.as_i64())
            .map(|v| (v as u32) as u64)
            .unwrap_or(0xFFFF_FFFF),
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

pub(super) fn op_destroy_render_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("pipeline").ok_or("destroyRenderPipeline: missing pipeline")?;
    let _ = unsafe { take::<IdlRenderPipeline>(h, Kind::RenderPipeline)? };
    Ok(ok_response(|w| w.begin_dict(0)))
}
