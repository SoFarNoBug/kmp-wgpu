use super::*;
use crate::idl_codec::{decode, Val, Writer};
use crate::idl_convert as cv;
use crate::idl_features;

pub(super) fn op_encoder_create(args: &Val) -> Result<Vec<u8>, String> {
    let device_h = args.handle_field("device").ok_or("createCommandEncoder: missing device")?;
    let _ = unsafe { get::<IdlDevice>(device_h, Kind::Device)? };
    let enc = IdlEncoder { device: device_h, cmds: Vec::new(), open_compute: None, open_render: None };
    let id = register(Box::new(enc), Kind::Encoder);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("encoder", id);
    }))
}


pub(super) fn parse_color_formats(v: Option<&Val>) -> Result<Vec<Option<wgpu::TextureFormat>>, String> {
    let mut out = Vec::new();
    if let Some(list) = v.and_then(|x| x.as_list()) {
        for item in list {
            match item {
                Val::Null => out.push(None),
                other => out.push(Some(cv::texture_format(other.as_str().ok_or("colorFormats: expected string")?)?)),
            }
        }
    }
    Ok(out)
}


pub(super) fn parse_timestamp_writes(v: Option<&Val>) -> Result<Option<TimestampWritesData>, String> {
    let Some(v) = v else { return Ok(None) };
    if let Val::Null = v { return Ok(None); }
    Ok(Some(TimestampWritesData {
        query_set: v.handle_field("querySet").ok_or("timestampWrites: missing querySet")?,
        begin: v.u32_field("beginningOfPassWriteIndex"),
        end: v.u32_field("endOfPassWriteIndex"),
    }))
}

pub(super) fn op_encoder_begin_compute_pass(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("beginComputePass: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() || enc.open_render.is_some() {
        return Err("beginComputePass: another pass is already open".into());
    }
    let desc = args.field("descriptor");
    let ts = desc.and_then(|d| d.field("timestampWrites")).map(Some).unwrap_or(None);
    let tw = parse_timestamp_writes(ts)?;
    enc.open_compute = Some(ComputePassData { timestamp_writes: tw, cmds: Vec::new() });
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("encoder", enc_h);
    }))
}

pub(super) fn op_begin_render_pass_unsupported(_args: &Val) -> Result<Vec<u8>, String> {
    Err("beginRenderPass: render pass commands not wired in this runtime slice yet".into())
}

pub(super) unsafe fn get_mut<'a, T>(h: u64, kind: Kind) -> Result<&'a mut T, String> {
    let k = with_kinds(|m| m.get(&h).copied());
    if k != Some(kind) {
        return Err(format!("bad {:?} handle {h}", kind));
    }
    Ok(&mut *(h as *mut T))
}

pub(super) fn op_encoder_finish(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("finish: missing encoder")?;
    let mut enc = unsafe { take::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() || enc.open_render.is_some() {
        return Err("finish: a pass is still open".into());
    }
    let dev = unsafe { get::<IdlDevice>(enc.device, Kind::Device)? };
    let mut ce = dev.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("kmp-wgpu-idl") });
    for cmd in enc.cmds.drain(..) {
        match cmd {
            EncCmd::BeginComputePass(pass) => {
                replay_compute_pass(&mut ce, &pass)?;
            }
            EncCmd::BeginRenderPass(pass) => {
                replay_render_pass(&mut ce, &pass)?;
            }
            EncCmd::CopyBufferToBuffer { src, src_offset, dst, dst_offset, size } => {
                let s = unsafe { get::<wgpu::Buffer>(src, Kind::Buffer)? };
                let d = unsafe { get::<wgpu::Buffer>(dst, Kind::Buffer)? };
                let n = size.unwrap_or_else(|| s.size().saturating_sub(src_offset));
                ce.copy_buffer_to_buffer(s, src_offset, d, dst_offset, n);
            }
            EncCmd::CopyBufferToTexture { src, dst, size } => {
                let s = unsafe { get::<wgpu::Buffer>(src.buffer, Kind::Buffer)? };
                let t = unsafe { get::<wgpu::Texture>(dst.texture, Kind::Texture)? };
                ce.copy_buffer_to_texture(
                    wgpu::TexelCopyBufferInfo {
                        buffer: s,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: src.offset,
                            bytes_per_row: src.bytes_per_row,
                            rows_per_image: src.rows_per_image,
                        },
                    },
                    wgpu::TexelCopyTextureInfo {
                        texture: t,
                        mip_level: dst.mip_level,
                        origin: wgpu::Origin3d { x: dst.origin[0], y: dst.origin[1], z: dst.origin[2] },
                        aspect: dst.aspect,
                    },
                    wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
                );
            }
            EncCmd::CopyTextureToBuffer { src, dst, size } => {
                let t = unsafe { get::<wgpu::Texture>(src.texture, Kind::Texture)? };
                let d = unsafe { get::<wgpu::Buffer>(dst.buffer, Kind::Buffer)? };
                ce.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo {
                        texture: t,
                        mip_level: src.mip_level,
                        origin: wgpu::Origin3d { x: src.origin[0], y: src.origin[1], z: src.origin[2] },
                        aspect: src.aspect,
                    },
                    wgpu::TexelCopyBufferInfo {
                        buffer: d,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: dst.offset,
                            bytes_per_row: dst.bytes_per_row,
                            rows_per_image: dst.rows_per_image,
                        },
                    },
                    wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
                );
            }
            EncCmd::CopyTextureToTexture { src, dst, size } => {
                let s = unsafe { get::<wgpu::Texture>(src.texture, Kind::Texture)? };
                let d = unsafe { get::<wgpu::Texture>(dst.texture, Kind::Texture)? };
                ce.copy_texture_to_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: s,
                        mip_level: src.mip_level,
                        origin: wgpu::Origin3d { x: src.origin[0], y: src.origin[1], z: src.origin[2] },
                        aspect: src.aspect,
                    },
                    wgpu::TexelCopyTextureInfo {
                        texture: d,
                        mip_level: dst.mip_level,
                        origin: wgpu::Origin3d { x: dst.origin[0], y: dst.origin[1], z: dst.origin[2] },
                        aspect: dst.aspect,
                    },
                    wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
                );
            }
            EncCmd::ClearBuffer { buffer, offset, size } => {
                let b = unsafe { get::<wgpu::Buffer>(buffer, Kind::Buffer)? };
                let n = size.unwrap_or_else(|| b.size().saturating_sub(offset));
                ce.clear_buffer(b, offset, Some(n));
            }
            EncCmd::ResolveQuerySet { query_set, first_query, query_count, destination, destination_offset } => {
                let q = unsafe { get::<wgpu::QuerySet>(query_set, Kind::QuerySet)? };
                let d = unsafe { get::<wgpu::Buffer>(destination, Kind::Buffer)? };
                ce.resolve_query_set(q, first_query..first_query + query_count, d, destination_offset);
            }
        }
    }
    let cb = ce.finish();
    let id = register(Box::new(cb), Kind::CommandBuffer);
    Ok(ok_response(|w| {
        w.begin_dict(1);
        w.kv_handle("commandBuffer", id);
    }))
}

pub(super) fn replay_compute_pass(ce: &mut wgpu::CommandEncoder, pass: &ComputePassData) -> Result<(), String> {
    // Resolve timestamp writes
    let mut qs_holder: Option<&wgpu::QuerySet> = None;
    if let Some(tw) = &pass.timestamp_writes {
        qs_holder = Some(unsafe { get::<wgpu::QuerySet>(tw.query_set, Kind::QuerySet)? });
    }
    let tw_ref = qs_holder.map(|qs| wgpu::ComputePassTimestampWrites {
        query_set: qs,
        beginning_of_pass_write_index: pass.timestamp_writes.as_ref().and_then(|t| t.begin),
        end_of_pass_write_index: pass.timestamp_writes.as_ref().and_then(|t| t.end),
    });
    let desc = wgpu::ComputePassDescriptor {
        label: Some("kmp-wgpu-idl-compute"),
        timestamp_writes: tw_ref,
    };
    let mut p = ce.begin_compute_pass(&desc);
    for c in &pass.cmds {
        match c {
            ComputeCmd::SetPipeline(h) => {
                let pipe = unsafe { get::<IdlComputePipeline>(*h, Kind::ComputePipeline)? };
                p.set_pipeline(&pipe.pipeline);
            }
            ComputeCmd::SetBindGroup { index, group, dynamic_offsets } => {
                let bg = match group {
                    Some(h) => Some(unsafe { get::<wgpu::BindGroup>(*h, Kind::BindGroup)? }),
                    None => None,
                };
                p.set_bind_group(*index, bg, dynamic_offsets);
            }
            ComputeCmd::Dispatch(x, y, z) => p.dispatch_workgroups(*x, *y, *z),
            ComputeCmd::DispatchIndirect { buffer, offset } => {
                let b = unsafe { get::<wgpu::Buffer>(*buffer, Kind::Buffer)? };
                p.dispatch_workgroups_indirect(b, *offset);
            }
            ComputeCmd::SetImmediates { offset, data } => {
                p.set_immediates(*offset, data);
            }
            ComputeCmd::PushDebugGroup(s) => p.push_debug_group(s),
            ComputeCmd::PopDebugGroup => p.pop_debug_group(),
            ComputeCmd::InsertDebugMarker(s) => p.insert_debug_marker(s),
            ComputeCmd::End => {}
        }
    }
    drop(p);
    Ok(())
}


pub(super) fn op_encoder_copy_buffer_to_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("copyBufferToBuffer: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("copyBufferToBuffer: pass is open".into());
    }
    enc.cmds.push(EncCmd::CopyBufferToBuffer {
        src: args.handle_field("source").ok_or("copyBufferToBuffer: source")?,
        src_offset: args.u64_field("sourceOffset").unwrap_or(0),
        dst: args.handle_field("destination").ok_or("copyBufferToBuffer: destination")?,
        dst_offset: args.u64_field("destinationOffset").unwrap_or(0),
        size: args.u64_field("size"),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_encoder_copy_buffer_to_texture(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("copyBufferToTexture: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("copyBufferToTexture: pass is open".into());
    }
    enc.cmds.push(EncCmd::CopyBufferToTexture {
        src: parse_texel_copy_buffer(args.field("source").ok_or("copyBufferToTexture: source")?)?,
        dst: parse_texel_copy_texture(args.field("destination").ok_or("copyBufferToTexture: destination")?)?,
        size: parse_vec3_u32(args.field("copySize"), [1, 1, 1]),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_encoder_copy_texture_to_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("copyTextureToBuffer: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("copyTextureToBuffer: pass is open".into());
    }
    enc.cmds.push(EncCmd::CopyTextureToBuffer {
        src: parse_texel_copy_texture(args.field("source").ok_or("copyTextureToBuffer: source")?)?,
        dst: parse_texel_copy_buffer(args.field("destination").ok_or("copyTextureToBuffer: destination")?)?,
        size: parse_vec3_u32(args.field("copySize"), [1, 1, 1]),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_encoder_copy_texture_to_texture(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("copyTextureToTexture: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("copyTextureToTexture: pass is open".into());
    }
    enc.cmds.push(EncCmd::CopyTextureToTexture {
        src: parse_texel_copy_texture(args.field("source").ok_or("copyTextureToTexture: source")?)?,
        dst: parse_texel_copy_texture(args.field("destination").ok_or("copyTextureToTexture: destination")?)?,
        size: parse_vec3_u32(args.field("copySize"), [1, 1, 1]),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_encoder_clear_buffer(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("clearBuffer: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("clearBuffer: pass is open".into());
    }
    enc.cmds.push(EncCmd::ClearBuffer {
        buffer: args.handle_field("buffer").ok_or("clearBuffer: buffer")?,
        offset: args.u64_field("offset").unwrap_or(0),
        size: args.u64_field("size"),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}

pub(super) fn op_encoder_resolve_query_set(args: &Val) -> Result<Vec<u8>, String> {
    let enc_h = args.handle_field("encoder").ok_or("resolveQuerySet: missing encoder")?;
    let enc = unsafe { get_mut::<IdlEncoder>(enc_h, Kind::Encoder)? };
    if enc.open_compute.is_some() {
        return Err("resolveQuerySet: pass is open".into());
    }
    enc.cmds.push(EncCmd::ResolveQuerySet {
        query_set: args.handle_field("querySet").ok_or("resolveQuerySet: querySet")?,
        first_query: args.u32_field("firstQuery").unwrap_or(0),
        query_count: args.u32_field("queryCount").ok_or("resolveQuerySet: queryCount")?,
        destination: args.handle_field("destination").ok_or("resolveQuerySet: destination")?,
        destination_offset: args.u64_field("destinationOffset").unwrap_or(0),
    });
    Ok(ok_response(|w| w.begin_dict(0)))
}
