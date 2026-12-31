use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn op_device_destroy(args: &Val) -> Result<Vec<u8>, String> {
    let h = args.handle_field("device").ok_or("destroy: missing device")?;
    let dev = unsafe { get::<IdlDevice>(h, Kind::Device)? };
    dev.device.destroy();
    let _ = dev.device.poll(wgpu::PollType::Poll);
    Ok(ok_response(|w| w.begin_dict(0)))
}


pub(super) fn op_pipeline_get_bgl(args: &Val) -> Result<Vec<u8>, String> {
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


pub(super) fn op_device_poll_lost(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_device_take_uncaptured(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_push_error_scope(args: &Val) -> Result<Vec<u8>, String> {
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

pub(super) fn op_pop_error_scope(args: &Val) -> Result<Vec<u8>, String> {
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
