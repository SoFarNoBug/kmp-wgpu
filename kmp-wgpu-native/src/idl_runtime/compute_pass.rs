use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn op_pass_set_pipeline(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_pass_set_bind_group(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_pass_dispatch(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("dispatch: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    let x = args.u32_field("x").ok_or("dispatch: x")?;
    let y = args.u32_field("y").unwrap_or(1);
    let z = args.u32_field("z").unwrap_or(1);
    let pass = enc.open_compute.as_mut().ok_or("dispatch: no open compute pass")?;
    pass.cmds.push(ComputeCmd::Dispatch(x, y, z));
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_pass_dispatch_indirect(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("dispatchIndirect: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    let buffer = args.handle_field("buffer").ok_or("dispatchIndirect: buffer")?;
    let offset = args.u64_field("offset").unwrap_or(0);
    let pass = enc.open_compute.as_mut().ok_or("dispatchIndirect: no open compute pass")?;
    pass.cmds.push(ComputeCmd::DispatchIndirect { buffer, offset });
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_pass_debug(args: &Val, kind: u8) -> Result<Vec<u8>, String> {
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

pub(super) fn op_pass_end(args: &Val) -> Result<Vec<u8>, String> {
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
