use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn op_queue_write_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("writeBuffer: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let buf_h = args.handle_field("buffer").ok_or("writeBuffer: missing buffer")?;
    let buf = unsafe { get::<wgpu::Buffer>(buf_h, Kind::Buffer)? };
    let offset = args.u64_field("bufferOffset").ok_or("writeBuffer: bufferOffset")?;
    let data = args.field("data").and_then(|v| v.as_bytes()).ok_or("writeBuffer: data")?;
    let data_offset = args.u64_field("dataOffset").unwrap_or(0) as usize;
    let size = args.u64_field("size").map(|s| s as usize);
    let slice_end = size.map(|s| data_offset + s).unwrap_or(data.len());
    if data_offset > data.len() || slice_end > data.len() {
        return Err("writeBuffer: data range out of bounds".into());
    }
    dev.queue.write_buffer(buf, offset, &data[data_offset..slice_end]);
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_queue_write_texture(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("writeTexture: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let dst = parse_texel_copy_texture(args.field("destination").ok_or("writeTexture: destination")?)?;
    let tex = unsafe { get::<wgpu::Texture>(dst.texture, Kind::Texture)? };
    let data = args.field("data").and_then(|v| v.as_bytes()).ok_or("writeTexture: data")?;
    let layout = args.field("dataLayout").ok_or("writeTexture: dataLayout")?;
    let size = parse_vec3_u32(args.field("size"), [1, 1, 1]);
    let bpr = layout.u32_field("bytesPerRow");
    let rpi = layout.u32_field("rowsPerImage");
    dev.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: dst.mip_level,
            origin: wgpu::Origin3d { x: dst.origin[0], y: dst.origin[1], z: dst.origin[2] },
            aspect: dst.aspect,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: layout.u64_field("offset").unwrap_or(0),
            bytes_per_row: bpr,
            rows_per_image: rpi,
        },
        wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
    );
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_queue_submit(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("submit: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let list = args.field("commandBuffers").map(|v| v.as_handles()).unwrap_or_default();
    let mut cbs = Vec::with_capacity(list.len());
    for h in &list {
        let cb = unsafe { take::<wgpu::CommandBuffer>(*h, Kind::CommandBuffer)? };
        cbs.push(*cb);
    }
    dev.queue.submit(cbs);
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_queue_on_submitted_work_done(args: &Val) -> Result<Vec<u8>, String> {
    #[cfg(target_arch = "wasm32")]
    { return Err("onSubmittedWorkDone: use kmp_wgpu_idl_call_async on wasm32".into()); }
    let device_h = args.handle_field("device").ok_or("onSubmittedWorkDone: missing device")?;
    let dev = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    dev.queue.on_submitted_work_done(move || {
        let _ = tx.send(());
    });
    poll_wait(dev);
    let _ = rx.recv();
    Ok(ok_response(|w| w.begin_dict(0)))
}
