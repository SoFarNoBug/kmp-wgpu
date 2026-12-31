//! TLV decoder for the Kotlin-side IDL binary encoding (ADR 0011 / 0.9).
//!
//! Wire format (little-endian):
//! - tag u8 followed by payload:
//!   0 null, 1 bool(u8), 2 i64, 3 f64(bits), 4 string(u32 len + utf8),
//!   5 list(u32 count + values), 6 dict(u32 count + (raw string key, value)*),
//!   7 handle(u64), 8 bytes(u32 len + raw)
//! - dict keys are raw strings (u32 length + utf8, no tag).
//! - lists/dicts do not carry an end marker; counts bound the elements.

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<Val>),
    Dict(Vec<(String, Val)>),
    Handle(u64),
    Bytes(Vec<u8>),
}

pub const TAG_NULL: u8 = 0;
pub const TAG_BOOL: u8 = 1;
pub const TAG_INT: u8 = 2;
pub const TAG_FLOAT: u8 = 3;
pub const TAG_STR: u8 = 4;
pub const TAG_LIST: u8 = 5;
pub const TAG_DICT: u8 = 6;
pub const TAG_HANDLE: u8 = 7;
pub const TAG_BYTES: u8 = 8;

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn need(&self, n: usize) -> Result<(), String> {
        if self.pos + n > self.data.len() {
            Err(format!(
                "truncated IDL blob at {} (need {}, len {})",
                self.pos,
                n,
                self.data.len()
            ))
        } else {
            Ok(())
        }
    }

    fn u8(&mut self) -> Result<u8, String> {
        self.need(1)?;
        let v = self.data[self.pos];
        self.pos += 1;
        Ok(v)
    }

    fn u32(&mut self) -> Result<u32, String> {
        self.need(4)?;
        let mut v = 0u32;
        for i in 0..4 {
            v |= (self.data[self.pos + i] as u32) << (i * 8);
        }
        self.pos += 4;
        Ok(v)
    }

    fn i64(&mut self) -> Result<i64, String> {
        self.need(8)?;
        let mut v = 0i64;
        for i in 0..8 {
            v |= (self.data[self.pos + i] as i64) << (i * 8);
        }
        self.pos += 8;
        Ok(v)
    }

    fn raw_string(&mut self) -> Result<String, String> {
        let n = self.u32()? as usize;
        self.need(n)?;
        let s = std::str::from_utf8(&self.data[self.pos..self.pos + n])
            .map_err(|e| format!("bad utf8 in IDL blob: {e}"))?
            .to_string();
        self.pos += n;
        Ok(s)
    }

    fn bytes(&mut self) -> Result<Vec<u8>, String> {
        let n = self.u32()? as usize;
        self.need(n)?;
        let v = self.data[self.pos..self.pos + n].to_vec();
        self.pos += n;
        Ok(v)
    }

    fn val(&mut self, depth: usize) -> Result<Val, String> {
        if depth > 64 {
            return Err("IDL blob nested too deeply".to_string());
        }
        let tag = self.u8()?;
        match tag {
            TAG_NULL => Ok(Val::Null),
            TAG_BOOL => Ok(Val::Bool(self.u8()? != 0)),
            TAG_INT => Ok(Val::Int(self.i64()?)),
            TAG_FLOAT => Ok(Val::Float(f64::from_bits(self.i64()? as u64))),
            TAG_STR => Ok(Val::Str(self.raw_string()?)),
            TAG_LIST => {
                let n = self.u32()? as usize;
                if n > 1_000_000 {
                    return Err(format!("IDL list too long: {n}"));
                }
                let mut out = Vec::with_capacity(n);
                for _ in 0..n {
                    out.push(self.val(depth + 1)?);
                }
                Ok(Val::List(out))
            }
            TAG_DICT => {
                let n = self.u32()? as usize;
                if n > 1_000_000 {
                    return Err(format!("IDL dict too long: {n}"));
                }
                let mut out = Vec::with_capacity(n);
                for _ in 0..n {
                    let key = self.raw_string()?;
                    let v = self.val(depth + 1)?;
                    out.push((key, v));
                }
                Ok(Val::Dict(out))
            }
            TAG_HANDLE => Ok(Val::Handle(self.i64()? as u64)),
            TAG_BYTES => Ok(Val::Bytes(self.bytes()?)),
            other => Err(format!("unknown IDL tag {other}")),
        }
    }
}

/// Decode one TLV value; trailing bytes are an error (strict).
pub fn decode(data: &[u8]) -> Result<Val, String> {
    let mut c = Cursor { data, pos: 0 };
    let v = c.val(0)?;
    if c.pos != data.len() {
        return Err(format!(
            "trailing bytes in IDL blob: at {} of {}",
            c.pos,
            data.len()
        ));
    }
    Ok(v)
}

impl Val {
    pub fn get(&self, key: &str) -> Option<&Val> {
        match self {
            Val::Dict(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Val::Int(v) => Some(*v as f64),
            Val::Float(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Val::Int(v) => Some(*v),
            Val::Float(v) => Some(*v as i64),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        self.as_i64().map(|v| v.max(0) as u64)
    }

    pub fn as_u32(&self) -> Option<u32> {
        self.as_i64().map(|v| v.max(0) as u32)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Val::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Val::Str(v) => Some(v.as_str()),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Val]> {
        match self {
            Val::List(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    pub fn as_handles(&self) -> Vec<u64> {
        match self {
            Val::List(items) => items
                .iter()
                .filter_map(|v| match v {
                    Val::Handle(h) => Some(*h),
                    _ => None,
                })
                .collect(),
            Val::Handle(h) => vec![*h],
            _ => Vec::new(),
        }
    }

    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Val::Bytes(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    /// Field helpers: absent or null both become None.
    pub fn field(&self, key: &str) -> Option<&Val> {
        match self.get(key) {
            None | Some(Val::Null) => None,
            Some(v) => Some(v),
        }
    }

    pub fn str_field(&self, key: &str) -> Option<&str> {
        self.field(key).and_then(|v| v.as_str())
    }

    pub fn u64_field(&self, key: &str) -> Option<u64> {
        self.field(key).and_then(|v| v.as_u64())
    }

    pub fn u32_field(&self, key: &str) -> Option<u32> {
        self.field(key).and_then(|v| v.as_u32())
    }

    pub fn f64_field(&self, key: &str) -> Option<f64> {
        self.field(key).and_then(|v| v.as_f64())
    }

    pub fn bool_field(&self, key: &str) -> Option<bool> {
        self.field(key).and_then(|v| v.as_bool())
    }

    pub fn handle_field(&self, key: &str) -> Option<u64> {
        self.field(key).and_then(|v| match v {
            Val::Handle(h) => Some(*h),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc_str(out: &mut Vec<u8>, s: &str) {
        out.extend_from_slice(&(s.len() as u32).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn decodes_nested_descriptor_blob() {
        // GPUDeviceDescriptor { label: "dev", requiredFeatures: ["timestamp-query"],
        //   requiredLimits: { maxBufferSize: 1024 }, defaultQueue: { label: "" } }
        let mut b = Vec::new();
        b.push(TAG_DICT);
        b.extend_from_slice(&4u32.to_le_bytes());
        enc_str(&mut b, "label");
        b.push(TAG_STR);
        enc_str(&mut b, "dev");
        enc_str(&mut b, "requiredFeatures");
        b.push(TAG_LIST);
        b.extend_from_slice(&1u32.to_le_bytes());
        b.push(TAG_STR);
        enc_str(&mut b, "timestamp-query");
        enc_str(&mut b, "requiredLimits");
        b.push(TAG_DICT);
        b.extend_from_slice(&1u32.to_le_bytes());
        enc_str(&mut b, "maxBufferSize");
        b.push(TAG_INT);
        b.extend_from_slice(&1024i64.to_le_bytes());
        enc_str(&mut b, "defaultQueue");
        b.push(TAG_DICT);
        b.extend_from_slice(&1u32.to_le_bytes());
        enc_str(&mut b, "label");
        b.push(TAG_STR);
        enc_str(&mut b, "");

        let v = decode(&b).expect("decode");
        assert_eq!(v.str_field("label"), Some("dev"));
        let feats = v.field("requiredFeatures").and_then(|x| x.as_list()).unwrap();
        assert_eq!(feats.len(), 1);
        assert_eq!(feats[0].as_str(), Some("timestamp-query"));
        assert_eq!(v.field("requiredLimits").unwrap().u64_field("maxBufferSize"), Some(1024));
        assert_eq!(v.field("defaultQueue").unwrap().str_field("label"), Some(""));
        assert!(v.field("missing").is_none());
    }

    #[test]
    fn primitives_and_handles_round_trip() {
        let mut b = Vec::new();
        b.push(TAG_DICT);
        b.extend_from_slice(&4u32.to_le_bytes());
        enc_str(&mut b, "flag");
        b.push(TAG_BOOL); b.push(1);
        enc_str(&mut b, "half");
        b.push(TAG_FLOAT); b.extend_from_slice(&(1.5f64.to_bits() as i64).to_le_bytes());
        enc_str(&mut b, "handle");
        b.push(TAG_HANDLE); b.extend_from_slice(&42u64.to_le_bytes());
        enc_str(&mut b, "bytes");
        b.push(TAG_BYTES); b.extend_from_slice(&3u32.to_le_bytes()); b.extend_from_slice(&[1, 2, 3]);

        let v = decode(&b).expect("decode");
        assert_eq!(v.bool_field("flag"), Some(true));
        assert_eq!(v.f64_field("half"), Some(1.5));
        assert_eq!(v.handle_field("handle"), Some(42));
        assert_eq!(v.field("bytes").unwrap().as_bytes(), Some(&[1u8, 2, 3][..]));
    }

    #[test]
    fn rejects_truncated_and_trailing() {
        assert!(decode(&[TAG_STR, 5, 0, 0, 0, b'a']).is_err());
        assert!(decode(&[TAG_NULL, 0]).is_err());
        assert!(decode(&[99]).is_err());
    }

    #[test]
    fn writer_round_trips_through_decode() {
        let mut w = Writer::new();
        w.begin_dict(2);
        w.kv_str("kind", "ok");
        w.key("value");
        w.begin_list(1);
        w.handle(7);
        let bytes = w.into_bytes();
        let v = decode(&bytes).expect("decode");
        assert_eq!(v.str_field("kind"), Some("ok"));
        assert_eq!(v.field("value").unwrap().as_handles(), vec![7u64]);
    }
}

/// TLV encoder matching the Kotlin `IdlBinary.Writer` wire format.
#[derive(Default)]
pub struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    fn raw_str(&mut self, s: &str) {
        self.buf.extend_from_slice(&(s.len() as u32).to_le_bytes());
        self.buf.extend_from_slice(s.as_bytes());
    }

    pub fn null(&mut self) {
        self.u8(TAG_NULL);
    }

    pub fn bool(&mut self, v: bool) {
        self.u8(TAG_BOOL);
        self.u8(if v { 1 } else { 0 });
    }

    pub fn int(&mut self, v: i64) {
        self.u8(TAG_INT);
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn float(&mut self, v: f64) {
        self.u8(TAG_FLOAT);
        self.buf.extend_from_slice(&v.to_bits().to_le_bytes());
    }

    pub fn str(&mut self, s: &str) {
        self.u8(TAG_STR);
        self.raw_str(s);
    }

    pub fn handle(&mut self, h: u64) {
        self.u8(TAG_HANDLE);
        self.buf.extend_from_slice(&(h as i64).to_le_bytes());
    }

    pub fn bytes(&mut self, b: &[u8]) {
        self.u8(TAG_BYTES);
        self.buf.extend_from_slice(&(b.len() as u32).to_le_bytes());
        self.buf.extend_from_slice(b);
    }

    pub fn begin_list(&mut self, n: usize) {
        self.u8(TAG_LIST);
        self.buf.extend_from_slice(&(n as u32).to_le_bytes());
    }

    pub fn begin_dict(&mut self, n: usize) {
        self.u8(TAG_DICT);
        self.buf.extend_from_slice(&(n as u32).to_le_bytes());
    }

    /// dict key (raw string, no tag)
    pub fn key(&mut self, k: &str) {
        self.raw_str(k);
    }

    pub fn kv_int(&mut self, k: &str, v: i64) {
        self.key(k);
        self.int(v);
    }

    pub fn kv_u64(&mut self, k: &str, v: u64) {
        self.key(k);
        self.int(v as i64);
    }

    pub fn kv_str(&mut self, k: &str, v: &str) {
        self.key(k);
        self.str(v);
    }

    pub fn kv_handle(&mut self, k: &str, v: u64) {
        self.key(k);
        self.handle(v);
    }
}
