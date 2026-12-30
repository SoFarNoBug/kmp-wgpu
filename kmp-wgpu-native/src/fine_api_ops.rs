//! 细 API 命令包（Kotlin Encoder 累积 → native 一次回放）。
//! 小端；**version=6 唯一**（v6 增 `COPY_TEXTURE_TO_TEXTURE`；已删 v5 及更早解析）。

pub const OPS_VERSION: u32 = 6;

pub const OP_BEGIN_COMPUTE_PASS: u32 = 1;
pub const OP_SET_COMPUTE_PIPELINE: u32 = 2;
pub const OP_SET_BIND_GROUP: u32 = 3;
pub const OP_DISPATCH: u32 = 4;
pub const OP_END_COMPUTE_PASS: u32 = 5;
pub const OP_COPY_BUFFER_TO_BUFFER: u32 = 6;
pub const OP_BEGIN_RENDER_PASS: u32 = 7;
pub const OP_END_RENDER_PASS: u32 = 8;
pub const OP_SET_RENDER_PIPELINE: u32 = 9;
pub const OP_SET_VERTEX_BUFFER: u32 = 10;
pub const OP_SET_INDEX_BUFFER: u32 = 11;
pub const OP_DRAW: u32 = 12;
pub const OP_DRAW_INDEXED: u32 = 13;
pub const OP_COPY_TEXTURE_TO_BUFFER: u32 = 14;
pub const OP_COPY_BUFFER_TO_TEXTURE: u32 = 15;
/// ADR 0010：texture→texture（mipgen / atlas）。
pub const OP_COPY_TEXTURE_TO_TEXTURE: u32 = 16;
/// 编码器写时间戳（需 TIMESTAMP_QUERY；也可走 pass timestamp_writes）。
pub const OP_WRITE_TIMESTAMP: u32 = 17;

/// BindGroupLayout resource kind。
pub const BGL_RES_BUFFER: u32 = 0;
pub const BGL_RES_TEXTURE: u32 = 1;
pub const BGL_RES_SAMPLER: u32 = 2;

/// Buffer binding type（与 Kotlin BufferBindingType 对齐）。
pub const BGL_STORAGE_RO: u32 = 0;
pub const BGL_STORAGE_RW: u32 = 1;
pub const BGL_UNIFORM: u32 = 2;

pub const SHADER_VERTEX: u32 = 0x1;
pub const SHADER_FRAGMENT: u32 = 0x2;
pub const SHADER_COMPUTE: u32 = 0x4;

pub const TEX_SAMPLE_FLOAT: u32 = 0;
/// 深度采样（阴影比较；配对 SAMPLER_COMPARISON）。
pub const TEX_SAMPLE_DEPTH: u32 = 1;
/// 不可过滤 float（HDR / 部分整数路径）。
pub const TEX_SAMPLE_UNFILTERABLE_FLOAT: u32 = 2;
pub const TEX_DIM_2D: u32 = 0;
pub const TEX_DIM_CUBE: u32 = 1;
pub const TEX_DIM_2D_ARRAY: u32 = 2;

/// QuerySet 类型（与 Kotlin QueryType 对齐）。
pub const QUERY_TYPE_OCCLUSION: u32 = 0;
pub const QUERY_TYPE_TIMESTAMP: u32 = 1;

pub const SAMPLER_FILTERING: u32 = 0;
pub const SAMPLER_NON_FILTERING: u32 = 1;
pub const SAMPLER_COMPARISON: u32 = 2;

/// Texture format（P2/P3 / Engine depth / ADR 0010 HDR）。
pub const TEX_FORMAT_RGBA8_UNORM: u32 = 0;
pub const TEX_FORMAT_RGBA8_UNORM_SRGB: u32 = 1;
pub const TEX_FORMAT_DEPTH24_PLUS: u32 = 2;
pub const TEX_FORMAT_BGRA8_UNORM: u32 = 3;
pub const TEX_FORMAT_BGRA8_UNORM_SRGB: u32 = 4;
pub const TEX_FORMAT_RGBA16_FLOAT: u32 = 5;
pub const TEX_FORMAT_DEPTH32_FLOAT: u32 = 6;
pub const TEX_FORMAT_RG11B10_UFLOAT: u32 = 7;

/// loadOp。
pub const LOAD_OP_CLEAR: u32 = 0;
pub const LOAD_OP_LOAD: u32 = 1;

/// Index format。
pub const INDEX_UINT16: u32 = 0;
pub const INDEX_UINT32: u32 = 1;

/// Vertex attribute format。
pub const VF_FLOAT32: u32 = 0;
pub const VF_FLOAT32X2: u32 = 1;
pub const VF_FLOAT32X3: u32 = 2;
pub const VF_FLOAT32X4: u32 = 3;

pub fn read_u32(data: &[u8], i: &mut usize) -> Result<u32, String> {
    if *i + 4 > data.len() {
        return Err("ops: truncated u32".into());
    }
    let v = u32::from_le_bytes(
        data[*i..*i + 4]
            .try_into()
            .expect("len checked: 4 bytes"),
    );
    *i += 4;
    Ok(v)
}

pub fn read_u64(data: &[u8], i: &mut usize) -> Result<u64, String> {
    if *i + 8 > data.len() {
        return Err("ops: truncated u64".into());
    }
    let v = u64::from_le_bytes(
        data[*i..*i + 8]
            .try_into()
            .expect("len checked: 8 bytes"),
    );
    *i += 8;
    Ok(v)
}

pub fn read_f32(data: &[u8], i: &mut usize) -> Result<f32, String> {
    Ok(f32::from_bits(read_u32(data, i)?))
}
