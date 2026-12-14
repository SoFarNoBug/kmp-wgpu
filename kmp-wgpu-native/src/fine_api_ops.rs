//! P1 命令包（Kotlin Encoder 累积 → native 一次回放）。
//! 小端；version=1。

pub const OPS_VERSION: u32 = 1;

pub const OP_BEGIN_COMPUTE_PASS: u32 = 1;
pub const OP_SET_PIPELINE: u32 = 2;
pub const OP_SET_BIND_GROUP: u32 = 3;
pub const OP_DISPATCH: u32 = 4;
pub const OP_END_COMPUTE_PASS: u32 = 5;
pub const OP_COPY_BUFFER_TO_BUFFER: u32 = 6;

/// BindGroupLayout entry kind（与 Kotlin BindingType 对齐）。
pub const BGL_STORAGE_RO: u32 = 0;
pub const BGL_STORAGE_RW: u32 = 1;
pub const BGL_UNIFORM: u32 = 2;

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
