use super::*;
use crate::idl_codec::{decode, Writer};

fn dict(entries: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut header = Writer::new();
    header.begin_dict(entries.len());
    out.extend_from_slice(&header.into_bytes());
    for (k, v) in entries {
        let mut kw = Writer::new();
        kw.key(k);
        out.extend_from_slice(&kw.into_bytes());
        out.extend_from_slice(&v);
    }
    out
}
fn int_val(v: i64) -> Vec<u8> {
    let mut w = Writer::new();
    w.int(v);
    w.into_bytes()
}
fn str_val(s: &str) -> Vec<u8> {
    let mut w = Writer::new();
    w.str(s);
    w.into_bytes()
}
fn handle_val(h: u64) -> Vec<u8> {
    let mut w = Writer::new();
    w.handle(h);
    w.into_bytes()
}
fn bool_val(b: bool) -> Vec<u8> {
    let mut w = Writer::new();
    w.bool(b);
    w.into_bytes()
}
fn bytes_val(b: &[u8]) -> Vec<u8> {
    let mut w = Writer::new();
    w.bytes(b);
    w.into_bytes()
}
fn list_val(items: Vec<Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut w = Writer::new();
    w.begin_list(items.len());
    out.extend_from_slice(&w.into_bytes());
    for it in items {
        out.extend_from_slice(&it);
    }
    out
}
fn unwrap_ok(bytes: &[u8]) -> Val {
    let v = decode(bytes).expect("response decode");
    if let Some(e) = v.str_field("err") {
        panic!("runtime error: {e}");
    }
    v.field("ok").cloned().unwrap_or(Val::Null)
}
fn cmd(op: u32, args: Vec<u8>) -> Vec<u8> {
    dict(vec![("op", int_val(op as i64)), ("args", bytes_val(&args))])
}

#[test]
fn batch_runs_compute_and_copy_in_order_on_host() {
    let adapter = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict(vec![])))
        .handle_field("adapter")
        .expect("adapter");
    let device = unwrap_ok(&call_raw(
        OP_ADAPTER_REQUEST_DEVICE,
        &dict(vec![("adapter", handle_val(adapter))]),
    ))
    .handle_field("device")
    .expect("device");

    let create_buffer = |usage: i64, size: i64| -> u64 {
        let desc = dict(vec![
            ("size", int_val(size)),
            ("usage", int_val(usage)),
            ("mappedAtCreation", bool_val(false)),
        ]);
        unwrap_ok(&call_raw(
            OP_CREATE_BUFFER,
            &dict(vec![("device", handle_val(device)), ("descriptor", desc)]),
        ))
        .handle_field("buffer")
        .expect("buffer")
    };
    let input = create_buffer(0x4 | 0x8 | 0x80, 16);
    let output = create_buffer(0x4 | 0x80, 16);
    let readback = create_buffer(0x1 | 0x8, 16);
    let mut input_bytes = Vec::new();
    for f in [1.0f32, 2.0, 3.0, 4.0] {
        input_bytes.extend_from_slice(&f.to_le_bytes());
    }
    unwrap_ok(&call_raw(
        OP_QUEUE_WRITE_BUFFER,
        &dict(vec![
            ("device", handle_val(device)),
            ("buffer", handle_val(input)),
            ("bufferOffset", int_val(0)),
            ("data", bytes_val(&input_bytes)),
        ]),
    ));

    let wgsl = r#"
@group(0) @binding(0) var<storage, read> inp: array<f32>;
@group(0) @binding(1) var<storage, read_write> out: array<f32>;
@compute @workgroup_size(4)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= arrayLength(&inp)) { return; }
    out[i] = inp[i] * 2.0;
}
"#;
    let module = unwrap_ok(&call_raw(
        OP_CREATE_SHADER_MODULE,
        &dict(vec![
            ("device", handle_val(device)),
            ("descriptor", dict(vec![("code", str_val(wgsl))])),
        ]),
    ))
    .handle_field("module")
    .expect("module");
    let bgl_entry = |binding: i64, ty: &str| -> Vec<u8> {
        dict(vec![
            ("binding", int_val(binding)),
            ("visibility", int_val(4)),
            (
                "buffer",
                dict(vec![
                    ("type", str_val(ty)),
                    ("hasDynamicOffset", bool_val(false)),
                    ("minBindingSize", int_val(0)),
                ]),
            ),
        ])
    };
    let bgl = unwrap_ok(&call_raw(
        OP_CREATE_BGL,
        &dict(vec![
            ("device", handle_val(device)),
            (
                "descriptor",
                dict(vec![(
                    "entries",
                    list_val(vec![
                        bgl_entry(0, "read-only-storage"),
                        bgl_entry(1, "storage"),
                    ]),
                )]),
            ),
        ]),
    ))
    .handle_field("layout")
    .expect("bgl");
    let pl = unwrap_ok(&call_raw(
        OP_CREATE_PIPELINE_LAYOUT,
        &dict(vec![
            ("device", handle_val(device)),
            (
                "descriptor",
                dict(vec![("bindGroupLayouts", list_val(vec![handle_val(bgl)]))]),
            ),
        ]),
    ))
    .handle_field("layout")
    .expect("layout");
    let pipeline = unwrap_ok(&call_raw(
        OP_CREATE_COMPUTE_PIPELINE,
        &dict(vec![
            ("device", handle_val(device)),
            (
                "descriptor",
                dict(vec![
                    ("layout", handle_val(pl)),
                    (
                        "compute",
                        dict(vec![
                            ("module", handle_val(module)),
                            ("entryPoint", str_val("main")),
                        ]),
                    ),
                ]),
            ),
        ]),
    ))
    .handle_field("pipeline")
    .expect("pipeline");
    let bg_entry = |binding: i64, buf: u64| -> Vec<u8> {
        dict(vec![
            ("binding", int_val(binding)),
            (
                "resource",
                dict(vec![
                    ("buffer", handle_val(buf)),
                    ("offset", int_val(0)),
                    ("size", int_val(16)),
                ]),
            ),
        ])
    };
    let bg = unwrap_ok(&call_raw(
        OP_CREATE_BIND_GROUP,
        &dict(vec![
            ("device", handle_val(device)),
            (
                "descriptor",
                dict(vec![
                    ("layout", handle_val(bgl)),
                    (
                        "entries",
                        list_val(vec![bg_entry(0, input), bg_entry(1, output)]),
                    ),
                ]),
            ),
        ]),
    ))
    .handle_field("bindGroup")
    .expect("bind group");

    let enc = unwrap_ok(&call_raw(
        OP_ENCODER_CREATE,
        &dict(vec![("device", handle_val(device))]),
    ))
    .handle_field("encoder")
    .expect("encoder");

    let cmds = list_val(vec![
        cmd(
            OP_ENCODER_BEGIN_COMPUTE_PASS,
            dict(vec![("encoder", handle_val(enc))]),
        ),
        cmd(
            OP_PASS_SET_PIPELINE,
            dict(vec![
                ("encoder", handle_val(enc)),
                ("pipeline", handle_val(pipeline)),
            ]),
        ),
        cmd(
            OP_PASS_SET_BIND_GROUP,
            dict(vec![
                ("encoder", handle_val(enc)),
                ("index", int_val(0)),
                ("bindGroup", handle_val(bg)),
            ]),
        ),
        cmd(
            OP_PASS_DISPATCH,
            dict(vec![
                ("encoder", handle_val(enc)),
                ("x", int_val(1)),
                ("y", int_val(1)),
                ("z", int_val(1)),
            ]),
        ),
        cmd(OP_PASS_END, dict(vec![("encoder", handle_val(enc))])),
        cmd(
            OP_ENCODER_COPY_BUFFER_TO_BUFFER,
            dict(vec![
                ("encoder", handle_val(enc)),
                ("source", handle_val(output)),
                ("sourceOffset", int_val(0)),
                ("destination", handle_val(readback)),
                ("destinationOffset", int_val(0)),
                ("size", int_val(16)),
            ]),
        ),
    ]);
    unwrap_ok(&call_raw(
        OP_BATCH,
        &dict(vec![("cmds", cmds)]),
    ));
    let cb = unwrap_ok(&call_raw(
        OP_ENCODER_FINISH,
        &dict(vec![("encoder", handle_val(enc))]),
    ))
    .handle_field("commandBuffer")
    .expect("command buffer");
    unwrap_ok(&call_raw(
        OP_QUEUE_SUBMIT,
        &dict(vec![
            ("device", handle_val(device)),
            ("commandBuffers", list_val(vec![handle_val(cb)])),
        ]),
    ));
    let bytes = unwrap_ok(&call_raw(
        OP_BUFFER_MAP_READ,
        &dict(vec![
            ("device", handle_val(device)),
            ("buffer", handle_val(readback)),
            ("mode", int_val(1)),
        ]),
    ))
    .field("bytes")
    .and_then(|v| v.as_bytes())
    .expect("bytes")
    .to_vec();
    let mut got = [0f32; 4];
    for i in 0..4 {
        got[i] = f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
    }
    assert_eq!(got, [2.0, 4.0, 6.0, 8.0]);
}

#[test]
fn batch_reports_failing_command_index() {
    let cmds = list_val(vec![
        cmd(OP_BUFFER_UNMAP, dict(vec![("buffer", handle_val(99))])),
        cmd(424242, dict(vec![])),
    ]);
    let resp = call_raw(OP_BATCH, &dict(vec![("cmds", cmds)]));
    let v = decode(&resp).expect("decode");
    let err = v.str_field("err").expect("batch must fail");
    assert!(err.contains("batch cmd #0"), "unexpected err: {err}");
    assert!(err.contains("bad Buffer handle"), "unexpected err: {err}");

    let cmds_ok_then_bad = list_val(vec![
        cmd(OP_DEVICE_DESTROY, dict(vec![("device", handle_val(99))])),
    ]);
    let resp2 = call_raw(OP_BATCH, &dict(vec![("cmds", cmds_ok_then_bad)]));
    let v2 = decode(&resp2).expect("decode");
    assert!(v2.str_field("err").unwrap().contains("batch cmd #0"));
}
