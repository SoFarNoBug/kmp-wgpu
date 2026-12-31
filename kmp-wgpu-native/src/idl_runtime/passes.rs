use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn parse_view_handle(v: &Val) -> Result<u64, String> {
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

pub(super) fn parse_color_attachment(v: &Val) -> Result<ColorAttData, String> {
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

pub(super) fn parse_depth_stencil_attachment(v: &Val) -> Result<DepthStencilAttData, String> {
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

pub(super) fn op_encoder_begin_render_pass(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn replay_render_pass(ce: &mut wgpu::CommandEncoder, pass: &RenderPassData) -> Result<(), String> {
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

pub(super) fn open_render_mut<'a>(enc: &'a mut IdlEncoder, op: &str) -> Result<&'a mut RenderPassData, String> {
    enc.open_render.as_mut().ok_or_else(|| format!("{op}: no open render pass"))
}

pub(super) fn push_pipeline_pass(enc: &mut IdlEncoder, pipe: u64) -> Result<(), String> {
    if let Some(p) = enc.open_compute.as_mut() {
        p.cmds.push(ComputeCmd::SetPipeline(pipe));
        return Ok(());
    }
    let rp = open_render_mut(enc, "setPipeline")?;
    rp.cmds.push(RenderCmdData::SetPipeline(pipe));
    Ok(())
}

pub(super) fn route_or_fail(h: u64, op: &str, cmd: RenderCmdData) -> Result<(), String> {
    with_render_cmds(h, op, |cmds| cmds.push(cmd)).map(|_| ())
}

pub(super) fn op_rp_set_viewport(args: &Val) -> Result<Vec<u8>, String> {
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
pub(super) fn op_rp_set_scissor(args: &Val) -> Result<Vec<u8>, String> {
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
pub(super) fn op_rp_set_vertex_buffer(args: &Val) -> Result<Vec<u8>, String> {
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
pub(super) fn op_rp_set_index_buffer(args: &Val) -> Result<Vec<u8>, String> {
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
pub(super) fn op_rp_draw(args: &Val, indexed: bool, indirect: bool) -> Result<Vec<u8>, String> {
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
pub(super) fn op_rp_set_blend_constant(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setBlendConstant: encoder")?;
    let c = parse_color(args.field("color"));
    with_render_cmds(enc_h, "setBlendConstant", |cmds| cmds.push(RenderCmdData::SetBlendConstant(wgpu::Color { r: c[0], g: c[1], b: c[2], a: c[3] })))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
pub(super) fn op_rp_set_stencil_reference(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("setStencilReference: encoder")?;
    let r = args.u32_field("reference").unwrap_or(0);
    with_render_cmds(enc_h, "setStencilReference", |cmds| cmds.push(RenderCmdData::SetStencilReference(r)))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
pub(super) fn op_rp_occlusion(args: &Val, begin: bool) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("occlusion: encoder")?;
    let cmd = if begin { RenderCmdData::BeginOcclusionQuery(args.u32_field("queryIndex").unwrap_or(0)) } else { RenderCmdData::EndOcclusionQuery };
    with_render_cmds(enc_h, "occlusion", |cmds| cmds.push(cmd))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
pub(super) fn op_rp_execute_bundles(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("executeBundles: encoder")?;
    let bundles = args.field("bundles").map(|v| v.as_handles()).unwrap_or_default();
    with_render_cmds(enc_h, "executeBundles", |cmds| cmds.push(RenderCmdData::ExecuteBundles(bundles)))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}
pub(super) fn op_pass_set_immediates(args: &Val) -> Result<Vec<u8>, String> {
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
