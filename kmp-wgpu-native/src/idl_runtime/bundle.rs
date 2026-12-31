use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn op_bundle_create(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn replay_bundle_commands<'a>(be: &mut wgpu::RenderBundleEncoder<'a>, cmds: &[RenderCmdData]) -> Result<(), String> {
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

pub(super) fn op_bundle_finish(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn with_render_cmds<R>(h: u64, op: &str, f: impl FnOnce(&mut Vec<RenderCmdData>) -> R) -> Result<R, String> {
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

pub(super) fn op_bundle_set_pipeline(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("encoder").ok_or("setPipeline: missing encoder")?;
    let pipe = args.handle_field("pipeline").ok_or("setPipeline: missing pipeline")?;
    with_render_cmds(h, "setPipeline", |cmds| cmds.push(RenderCmdData::SetPipeline(pipe)))?;
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_bundle_set_bind_group(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_bundle_debug(args: &Val) -> Result<Vec<u8>, String> {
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
