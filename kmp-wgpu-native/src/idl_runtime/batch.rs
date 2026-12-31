use super::*;
use crate::idl_codec::decode;

/// OP_BATCH (300): run a list of encoder-scoped commands in one native call.
///
/// `args = { cmds: [ { op: int, args: bytes }, ... ] }`. Each inner `args` is the same TLV
/// payload that would have been passed to the individual op. Commands execute sequentially on
/// the same native handles (pass encoders share the encoder handle), preserving exact order.
/// The first failing command aborts the batch and reports its index.
pub(super) fn op_batch(args: &Val) -> Result<Vec<u8>, String> {
    let cmds = args
        .field("cmds")
        .and_then(|v| v.as_list())
        .ok_or("batch: missing cmds list")?;
    for (i, cmd) in cmds.iter().enumerate() {
        let op = cmd
            .u32_field("op")
            .ok_or_else(|| format!("batch cmd #{i}: missing op"))?;
        if op == OP_BATCH {
            return Err(format!("batch cmd #{i}: nested batch is not allowed"));
        }
        let raw = cmd.field("args").and_then(|v| v.as_bytes()).unwrap_or(&[]);
        let resp = dispatch(op, raw);
        let rv = decode(&resp)
            .map_err(|e| format!("batch cmd #{i} (op {op}): bad response: {e}"))?;
        if let Some(err) = rv.str_field("err") {
            return Err(format!("batch cmd #{i} (op {op}): {err}"));
        }
    }
    Ok(ok_response(|w| w.begin_dict(0)))
}
