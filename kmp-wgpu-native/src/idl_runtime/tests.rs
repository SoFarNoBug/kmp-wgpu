use super::*;
    use crate::idl_codec::decode;

    fn dict(entries: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
        // Build a dict by writing keys + raw pre-encoded values.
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
    fn dict_val(entries: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
        dict(entries)
    }

    fn unwrap_ok(bytes: &[u8]) -> Val {
        let v = decode(bytes).expect("response decode");
        if let Some(e) = v.str_field("err") {
            panic!("runtime error: {e}");
        }
        v.field("ok").cloned().unwrap_or(Val::Null)
    }

    #[test]
    fn compute_doubling_end_to_end_on_host() {
        // request adapter
        let adapter_resp = call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![("powerPreference", str_val("high-performance"))]));
        let r = unwrap_ok(&adapter_resp);
        let adapter = r.handle_field("adapter").expect("adapter handle");
        let dev_resp = call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        );
        let r = unwrap_ok(&dev_resp);
        let device = r.handle_field("device").expect("device handle");
        let caps = r.field("caps").expect("caps");
        assert!(caps.field("features").and_then(|v| v.as_list()).is_some());

        // buffers: input 16 bytes storage; output 16 bytes map-read + storage
        let create_buffer = |usage: u32, size: i64| -> u64 {
            let desc = dict_val(vec![
                ("size", int_val(size)),
                ("usage", int_val(usage as i64)),
                ("mappedAtCreation", bool_val(false)),
            ]);
            let resp = call_raw(
                OP_CREATE_BUFFER,
                &dict_val(vec![("device", handle_val(device)), ("descriptor", desc)]),
            );
            unwrap_ok(&resp).handle_field("buffer").expect("buffer handle")
        };
        // input: COPY_SRC|COPY_DST|STORAGE; output: COPY_SRC|STORAGE; readback: MAP_READ|COPY_DST
        let input = create_buffer(0x4 | 0x8 | 0x80, 16);
        let output = create_buffer(0x4 | 0x80, 16);
        let readback = create_buffer(0x1 | 0x8, 16);
        let input_data: [f32; 4] = [1.0, 2.0, 3.0, 4.0];
        let mut input_bytes = Vec::new();
        for f in input_data {
            input_bytes.extend_from_slice(&f.to_le_bytes());
        }
        let resp = call_raw(
            OP_QUEUE_WRITE_BUFFER,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(input)),
                ("bufferOffset", int_val(0)),
                ("data", bytes_val(&input_bytes)),
            ]),
        );
        unwrap_ok(&resp);

        // shader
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
        let shader_desc = dict_val(vec![("code", str_val(wgsl))]);
        let resp = call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", shader_desc)]),
        );
        let module = unwrap_ok(&resp).handle_field("module").expect("module");

        // BGL: binding 0 storage read-only-storage, binding 1 storage
        let bgl_entry = |binding: i64, ty: &str| -> Vec<u8> {
            let buf_layout = dict_val(vec![
                ("type", str_val(ty)),
                ("hasDynamicOffset", bool_val(false)),
                ("minBindingSize", int_val(0)),
            ]);
            dict_val(vec![
                ("binding", int_val(binding)),
                ("visibility", int_val(4)), // COMPUTE
                ("buffer", buf_layout),
            ])
        };
        let bgl_desc = dict_val(vec![("entries", list_val(vec![
            bgl_entry(0, "read-only-storage"),
            bgl_entry(1, "storage"),
        ]))]);
        let resp = call_raw(
            OP_CREATE_BGL,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", bgl_desc)]),
        );
        let bgl = unwrap_ok(&resp).handle_field("layout").expect("bgl");

        let pl_desc = dict_val(vec![("bindGroupLayouts", list_val(vec![handle_val(bgl)]))]);
        let resp = call_raw(
            OP_CREATE_PIPELINE_LAYOUT,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", pl_desc)]),
        );
        let pl = unwrap_ok(&resp).handle_field("layout").expect("pipeline layout");

        let stage = dict_val(vec![
            ("module", handle_val(module)),
            ("entryPoint", str_val("main")),
        ]);
        let cp_desc = dict_val(vec![
            ("layout", handle_val(pl)),
            ("compute", stage),
        ]);
        let resp = call_raw(
            OP_CREATE_COMPUTE_PIPELINE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", cp_desc)]),
        );
        let cp = unwrap_ok(&resp).handle_field("pipeline").expect("compute pipeline");
        let bgl_auto = unwrap_ok(&call_raw(
            OP_PIPELINE_GET_BGL,
            &dict_val(vec![("pipeline", handle_val(cp)), ("index", int_val(0))]),
        ))
        .handle_field("layout")
        .expect("auto bind group layout");

        // bind group entries with buffer binding shape
        let bg_entry = |binding: i64, buf: u64, size: i64| -> Vec<u8> {
            let res = dict_val(vec![
                ("buffer", handle_val(buf)),
                ("offset", int_val(0)),
                ("size", int_val(size)),
            ]);
            dict_val(vec![
                ("binding", int_val(binding)),
                ("resource", res),
            ])
        };
        let bg_desc = dict_val(vec![
            ("layout", handle_val(bgl)),
            ("entries", list_val(vec![bg_entry(0, input, 16), bg_entry(1, output, 16)])),
        ]);
        let resp = call_raw(
            OP_CREATE_BIND_GROUP,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", bg_desc)]),
        );
        let bg = unwrap_ok(&resp).handle_field("bindGroup").expect("bind group");

        let resp = call_raw(OP_ENCODER_CREATE, &dict_val(vec![("device", handle_val(device))]));
        let enc = unwrap_ok(&resp).handle_field("encoder").expect("encoder");
        let resp = call_raw(
            OP_ENCODER_BEGIN_COMPUTE_PASS,
            &dict_val(vec![("encoder", handle_val(enc))]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(
            OP_PASS_SET_PIPELINE,
            &dict_val(vec![("encoder", handle_val(enc)), ("pipeline", handle_val(cp))]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(
            OP_PASS_SET_BIND_GROUP,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("index", int_val(0)),
                ("bindGroup", handle_val(bg)),
            ]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(
            OP_PASS_DISPATCH,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("x", int_val(1)),
                ("y", int_val(1)),
                ("z", int_val(1)),
            ]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(OP_PASS_END, &dict_val(vec![("encoder", handle_val(enc))]));
        unwrap_ok(&resp);
        let resp = call_raw(
            OP_ENCODER_COPY_BUFFER_TO_BUFFER,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("source", handle_val(output)),
                ("sourceOffset", int_val(0)),
                ("destination", handle_val(readback)),
                ("destinationOffset", int_val(0)),
                ("size", int_val(16)),
            ]),
        );
        unwrap_ok(&resp);
        let resp = call_raw(OP_ENCODER_FINISH, &dict_val(vec![("encoder", handle_val(enc))]));
        let cb = unwrap_ok(&resp).handle_field("commandBuffer").expect("command buffer");
        let resp = call_raw(
            OP_QUEUE_SUBMIT,
            &dict_val(vec![("device", handle_val(device)), ("commandBuffers", list_val(vec![handle_val(cb)]))]),
        );
        unwrap_ok(&resp);

        let resp = call_raw(
            OP_BUFFER_MAP_READ,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(readback)),
                ("mode", int_val(1)),
            ]),
        );
        let r = unwrap_ok(&resp);
        let bytes = r.field("bytes").and_then(|v| v.as_bytes()).expect("mapped bytes");
        assert_eq!(bytes.len(), 16);
        let mut got = [0f32; 4];
        for i in 0..4 {
            got[i] = f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        }
        assert_eq!(got, [2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn render_triangle_pipeline_draw_on_host() {
        let r = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![])));
        let adapter = r.handle_field("adapter").unwrap();
        let device = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        ))
        .handle_field("device")
        .unwrap();
        let extent = dict_val(vec![("width", int_val(4)), ("height", int_val(4))]);
        let tex_desc = dict_val(vec![
            ("size", extent), ("format", str_val("rgba8unorm")), ("usage", int_val(0x11)),
        ]);
        let texture = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", tex_desc)]),
        ))
        .handle_field("texture").unwrap();
        let view = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE_VIEW,
            &dict_val(vec![("device", handle_val(device)), ("texture", handle_val(texture))]),
        ))
        .handle_field("view").unwrap();
        let rb_desc = dict_val(vec![("size", int_val(1024)), ("usage", int_val(9))]);
        let readback = unwrap_ok(&call_raw(
            OP_CREATE_BUFFER,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", rb_desc)]),
        ))
        .handle_field("buffer").unwrap();

        let wgsl = r#"
@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    var pos = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(pos[i], 0.0, 1.0);
}
@fragment
fn fs() -> @location(0) vec4f {
    return vec4f(0.0, 1.0, 0.0, 1.0);
}
"#;
        let module = unwrap_ok(&call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![("code", str_val(wgsl))])),
            ]),
        ))
        .handle_field("module").unwrap();

        let blend_comp = |op_: &str, src: &str, dst: &str| {
            dict_val(vec![
                ("operation", str_val(op_)),
                ("srcFactor", str_val(src)),
                ("dstFactor", str_val(dst)),
            ])
        };
        let blend = dict_val(vec![
            ("color", blend_comp("add", "src-alpha", "one-minus-src-alpha")),
            ("alpha", blend_comp("add", "one", "one-minus-src-alpha")),
        ]);
        let target = dict_val(vec![
            ("format", str_val("rgba8unorm")),
            ("blend", blend),
            ("writeMask", int_val(0xF)),
        ]);
        let vertex = dict_val(vec![
            ("module", handle_val(module)),
            ("entryPoint", str_val("vs")),
        ]);
        let fragment = dict_val(vec![
            ("module", handle_val(module)),
            ("entryPoint", str_val("fs")),
            ("targets", list_val(vec![target])),
        ]);
        let primitive = dict_val(vec![
            ("topology", str_val("triangle-list")),
            ("frontFace", str_val("ccw")),
            ("cullMode", str_val("none")),
        ]);
        let multisample = dict_val(vec![("count", int_val(1))]);
        let pl_desc = dict_val(vec![
            ("vertex", vertex),
            ("primitive", primitive),
            ("multisample", multisample),
            ("fragment", fragment),
        ]);
        let pipe = unwrap_ok(&call_raw(
            OP_CREATE_RENDER_PIPELINE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", pl_desc),
            ]),
        ))
        .handle_field("pipeline").expect("render pipeline");

        let enc = unwrap_ok(&call_raw(OP_ENCODER_CREATE, &dict_val(vec![("device", handle_val(device))])))
            .handle_field("encoder").unwrap();
        let view_ref = dict_val(vec![("kind", str_val("texture_view")), ("handle", handle_val(view))]);
        let mut cw = Writer::new();
        cw.begin_dict(4);
        cw.key("r"); cw.float(0.0);
        cw.key("g"); cw.float(0.0);
        cw.key("b"); cw.float(0.0);
        cw.key("a"); cw.float(1.0);
        let ca = dict_val(vec![
            ("view", view_ref),
            ("loadOp", str_val("clear")),
            ("storeOp", str_val("store")),
            ("clearValue", cw.into_bytes()),
        ]);
        unwrap_ok(&call_raw(
            OP_ENCODER_BEGIN_RENDER_PASS,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("descriptor", dict_val(vec![("colorAttachments", list_val(vec![ca]))])),
            ]),
        ));
        unwrap_ok(&call_raw(
            OP_PASS_SET_PIPELINE,
            &dict_val(vec![("encoder", handle_val(enc)), ("pipeline", handle_val(pipe))]),
        ));
        unwrap_ok(&call_raw(
            OP_RP_DRAW,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("vertexCount", int_val(3)),
                ("instanceCount", int_val(1)),
                ("firstVertex", int_val(0)),
                ("firstInstance", int_val(0)),
            ]),
        ));
        unwrap_ok(&call_raw(OP_PASS_END, &dict_val(vec![("encoder", handle_val(enc))])));
        let src = dict_val(vec![("texture", handle_val(texture))]);
        let dst = dict_val(vec![
            ("buffer", handle_val(readback)),
            ("bytesPerRow", int_val(256)),
            ("rowsPerImage", int_val(4)),
        ]);
        unwrap_ok(&call_raw(
            OP_ENCODER_COPY_TEXTURE_TO_BUFFER,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("source", src),
                ("destination", dst),
                ("copySize", list_val(vec![int_val(4), int_val(4), int_val(1)])),
            ]),
        ));
        let cb = unwrap_ok(&call_raw(OP_ENCODER_FINISH, &dict_val(vec![("encoder", handle_val(enc))])))
            .handle_field("commandBuffer").unwrap();
        unwrap_ok(&call_raw(
            OP_QUEUE_SUBMIT,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("commandBuffers", list_val(vec![handle_val(cb)])),
            ]),
        ));
        let bytes = unwrap_ok(&call_raw(
            OP_BUFFER_MAP_READ,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(readback)),
                ("mode", int_val(1)),
            ]),
        ));
        let b = bytes.field("bytes").and_then(|v| v.as_bytes()).unwrap();
        assert_eq!(&b[0..4], &[0, 255, 0, 255]);
    }

    #[test]
    fn error_scope_captures_validation_error_on_host() {
        let r = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![])));
        let adapter = r.handle_field("adapter").unwrap();
        let device = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        ))
        .handle_field("device")
        .unwrap();
        unwrap_ok(&call_raw(
            OP_PUSH_ERROR_SCOPE,
            &dict_val(vec![("device", handle_val(device)), ("filter", str_val("validation"))]),
        ));
        // invalid WGSL must surface as a validation error inside the scope
        let desc = dict_val(vec![("code", str_val("this is not valid wgsl"))]);
        let _ = call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", desc)]),
        );
        let r = unwrap_ok(&call_raw(
            OP_POP_ERROR_SCOPE,
            &dict_val(vec![("device", handle_val(device))]),
        ));
        let err = r.field("error").expect("captured error");
        assert_eq!(err.str_field("type"), Some("validation"));
        // empty stack fails cleanly
        let r = decode(&call_raw(OP_POP_ERROR_SCOPE, &dict_val(vec![("device", handle_val(device))]))).unwrap();
        assert!(r.str_field("err").is_some());
    }

    #[test]
    fn render_bundle_execute_on_host() {
        let adapter = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![])))
            .handle_field("adapter").unwrap();
        let device = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        ))
        .handle_field("device").unwrap();
        let texture = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![
                    ("size", dict_val(vec![("width", int_val(4)), ("height", int_val(4))])),
                    ("format", str_val("rgba8unorm")),
                    ("usage", int_val(0x11)),
                ])),
            ]),
        )).handle_field("texture").unwrap();
        let view = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE_VIEW,
            &dict_val(vec![("device", handle_val(device)), ("texture", handle_val(texture))]),
        )).handle_field("view").unwrap();
        let readback = unwrap_ok(&call_raw(
            OP_CREATE_BUFFER,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![("size", int_val(1024)), ("usage", int_val(9))])),
            ]),
        )).handle_field("buffer").unwrap();
        let wgsl = r#"
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    var p = array<vec2f,3>(vec2f(-1.,-1.), vec2f(3.,-1.), vec2f(-1.,3.));
    return vec4f(p[i], 0., 1.);
}
@fragment fn fs() -> @location(0) vec4f { return vec4f(0., 0., 1., 1.); }
"#;
        let module = unwrap_ok(&call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![("code", str_val(wgsl))])),
            ]),
        )).handle_field("module").unwrap();
        let target = dict_val(vec![("format", str_val("rgba8unorm"))]);
        let pl = dict_val(vec![
            ("vertex", dict_val(vec![("module", handle_val(module)), ("entryPoint", str_val("vs"))])),
            ("primitive", dict_val(vec![("topology", str_val("triangle-list"))])),
            ("fragment", dict_val(vec![
                ("module", handle_val(module)),
                ("entryPoint", str_val("fs")),
                ("targets", list_val(vec![target])),
            ])),
        ]);
        let pipe = unwrap_ok(&call_raw(
            OP_CREATE_RENDER_PIPELINE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", pl)]),
        )).handle_field("pipeline").unwrap();

        // bundle encoder
        let benc = unwrap_ok(&call_raw(
            OP_BUNDLE_CREATE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![
                    ("colorFormats", list_val(vec![str_val("rgba8unorm")])),
                    ("sampleCount", int_val(1)),
                ])),
            ]),
        )).handle_field("encoder").unwrap();
        unwrap_ok(&call_raw(
            OP_PASS_SET_PIPELINE,
            &dict_val(vec![("encoder", handle_val(benc)), ("pipeline", handle_val(pipe))]),
        ));
        unwrap_ok(&call_raw(
            OP_RP_DRAW,
            &dict_val(vec![("encoder", handle_val(benc)), ("vertexCount", int_val(3))]),
        ));
        let bundle = unwrap_ok(&call_raw(
            OP_BUNDLE_FINISH,
            &dict_val(vec![("encoder", handle_val(benc))]),
        )).handle_field("bundle").unwrap();

        // render pass executes bundle
        let enc = unwrap_ok(&call_raw(OP_ENCODER_CREATE, &dict_val(vec![("device", handle_val(device))])))
            .handle_field("encoder").unwrap();
        let mut cw = Writer::new();
        cw.begin_dict(4);
        cw.key("r"); cw.float(0.0);
        cw.key("g"); cw.float(0.0);
        cw.key("b"); cw.float(0.0);
        cw.key("a"); cw.float(1.0);
        let ca = dict_val(vec![
            ("view", dict_val(vec![("kind", str_val("texture_view")), ("handle", handle_val(view))])),
            ("loadOp", str_val("clear")),
            ("storeOp", str_val("store")),
            ("clearValue", cw.into_bytes()),
        ]);
        unwrap_ok(&call_raw(
            OP_ENCODER_BEGIN_RENDER_PASS,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("descriptor", dict_val(vec![("colorAttachments", list_val(vec![ca]))])),
            ]),
        ));
        unwrap_ok(&call_raw(
            OP_RP_EXECUTE_BUNDLES,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("bundles", list_val(vec![handle_val(bundle)])),
            ]),
        ));
        unwrap_ok(&call_raw(OP_PASS_END, &dict_val(vec![("encoder", handle_val(enc))])));
        unwrap_ok(&call_raw(
            OP_ENCODER_COPY_TEXTURE_TO_BUFFER,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("source", dict_val(vec![("texture", handle_val(texture))])),
                ("destination", dict_val(vec![
                    ("buffer", handle_val(readback)),
                    ("bytesPerRow", int_val(256)),
                    ("rowsPerImage", int_val(4)),
                ])),
                ("copySize", list_val(vec![int_val(4), int_val(4), int_val(1)])),
            ]),
        ));
        let cb = unwrap_ok(&call_raw(OP_ENCODER_FINISH, &dict_val(vec![("encoder", handle_val(enc))])))
            .handle_field("commandBuffer").unwrap();
        unwrap_ok(&call_raw(
            OP_QUEUE_SUBMIT,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("commandBuffers", list_val(vec![handle_val(cb)])),
            ]),
        ));
        let bytes = unwrap_ok(&call_raw(
            OP_BUFFER_MAP_READ,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(readback)),
                ("mode", int_val(1)),
            ]),
        ));
        let b = bytes.field("bytes").and_then(|v| v.as_bytes()).unwrap();
        assert_eq!(&b[0..4], &[0, 0, 255, 255]);
    }

    #[test]
    fn uncaptured_error_callback_and_lost_on_host() {
        let adapter = unwrap_ok(&call_raw(OP_REQUEST_ADAPTER, &dict_val(vec![])))
            .handle_field("adapter").unwrap();
        let device = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        )).handle_field("device").unwrap();
        // force an uncaptured validation error (bad WGSL, no error scope)
        let _ = call_raw(
            OP_CREATE_SHADER_MODULE,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("descriptor", dict_val(vec![("code", str_val("not wgsl"))])),
            ]),
        );
        let r = unwrap_ok(&call_raw(
            OP_DEVICE_TAKE_UNCAPTURED,
            &dict_val(vec![("device", handle_val(device))]),
        ));
        let err = r.field("error").expect("uncaptured error recorded");
        assert_eq!(err.str_field("type"), Some("validation"));
        // destroyed device reports lost reason destroyed after poll
        unwrap_ok(&call_raw(OP_DEVICE_DESTROY, &dict_val(vec![("device", handle_val(device))])));
        let r = unwrap_ok(&call_raw(
            OP_DEVICE_POLL_LOST,
            &dict_val(vec![("device", handle_val(device))]),
        ));
        let lost = r.field("lost").expect("lost info after destroy");
        assert_eq!(lost.str_field("reason"), Some("destroyed"));
    }

    #[test]
    fn unknown_op_and_bad_handle_fail_cleanly() {
        let r = decode(&call_raw(999, &[])).unwrap();
        assert!(r.str_field("err").is_some());
        let r = decode(&call_raw(OP_DESTROY_BUFFER, &dict_val(vec![("buffer", handle_val(123456))]))).unwrap();
        assert!(r.str_field("err").is_some());
        let r = decode(&call_raw(OP_IMPORT_EXTERNAL_TEXTURE, &dict_val(vec![]))).unwrap();
        assert!(r.str_field("err").unwrap().contains("not supported"));
    }

    #[test]
    fn render_clear_and_readback_on_host() {
        let r = unwrap_ok(&call_raw(
            OP_REQUEST_ADAPTER,
            &dict_val(vec![("powerPreference", str_val("high-performance"))]),
        ));
        let adapter = r.handle_field("adapter").unwrap();
        let r = unwrap_ok(&call_raw(
            OP_ADAPTER_REQUEST_DEVICE,
            &dict_val(vec![("adapter", handle_val(adapter))]),
        ));
        let device = r.handle_field("device").unwrap();

        // texture 4x4 RGBA8Unorm: RENDER_ATTACHMENT(0x10) | COPY_SRC(0x1)
        let extent = dict_val(vec![
            ("width", int_val(4)),
            ("height", int_val(4)),
            ("depthOrArrayLayers", int_val(1)),
        ]);
        let tex_desc = dict_val(vec![
            ("size", extent),
            ("format", str_val("rgba8unorm")),
            ("usage", int_val(0x11 as i64)),
        ]);
        let r = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", tex_desc)]),
        ));
        let texture = r.handle_field("texture").unwrap();
        let r = unwrap_ok(&call_raw(
            OP_CREATE_TEXTURE_VIEW,
            &dict_val(vec![("device", handle_val(device)), ("texture", handle_val(texture))]),
        ));
        let view = r.handle_field("view").unwrap();

        // readback buffer: MAP_READ(1)|COPY_DST(8), 256*4 bytes
        let rb_desc = dict_val(vec![
            ("size", int_val(1024)),
            ("usage", int_val(9)),
        ]);
        let r = unwrap_ok(&call_raw(
            OP_CREATE_BUFFER,
            &dict_val(vec![("device", handle_val(device)), ("descriptor", rb_desc)]),
        ));
        let readback = r.handle_field("buffer").unwrap();

        let enc = unwrap_ok(&call_raw(
            OP_ENCODER_CREATE,
            &dict_val(vec![("device", handle_val(device))]),
        ))
        .handle_field("encoder")
        .unwrap();
        let view_ref = dict_val(vec![("kind", str_val("texture_view")), ("handle", handle_val(view))]);
        let clear = dict_val(vec![
            ("r", dict_val(vec![])),
        ]);
        let _ = clear;
        let clear_val = {
            let mut w = Writer::new();
            w.begin_dict(4);
            w.key("r"); w.float(1.0);
            w.key("g"); w.float(0.25);
            w.key("b"); w.float(0.0);
            w.key("a"); w.float(1.0);
            w.into_bytes()
        };
        let ca = dict_val(vec![
            ("view", view_ref),
            ("loadOp", str_val("clear")),
            ("storeOp", str_val("store")),
            ("clearValue", clear_val),
        ]);
        let rp_desc = dict_val(vec![("colorAttachments", list_val(vec![ca]))]);
        unwrap_ok(&call_raw(
            OP_ENCODER_BEGIN_RENDER_PASS,
            &dict_val(vec![("encoder", handle_val(enc)), ("descriptor", rp_desc)]),
        ));
        unwrap_ok(&call_raw(OP_PASS_END, &dict_val(vec![("encoder", handle_val(enc))])));

        // copyTextureToBuffer
        let src = dict_val(vec![("texture", handle_val(texture))]);
        let dst = dict_val(vec![
            ("buffer", handle_val(readback)),
            ("bytesPerRow", int_val(256)),
            ("rowsPerImage", int_val(4)),
        ]);
        let size = list_val(vec![int_val(4), int_val(4), int_val(1)]);
        unwrap_ok(&call_raw(
            OP_ENCODER_COPY_TEXTURE_TO_BUFFER,
            &dict_val(vec![
                ("encoder", handle_val(enc)),
                ("source", src),
                ("destination", dst),
                ("copySize", size),
            ]),
        ));
        let cb = unwrap_ok(&call_raw(
            OP_ENCODER_FINISH,
            &dict_val(vec![("encoder", handle_val(enc))]),
        ))
        .handle_field("commandBuffer")
        .unwrap();
        unwrap_ok(&call_raw(
            OP_QUEUE_SUBMIT,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("commandBuffers", list_val(vec![handle_val(cb)])),
            ]),
        ));
        let r = unwrap_ok(&call_raw(
            OP_BUFFER_MAP_READ,
            &dict_val(vec![
                ("device", handle_val(device)),
                ("buffer", handle_val(readback)),
                ("mode", int_val(1)),
            ]),
        ));
        let bytes = r.field("bytes").and_then(|v| v.as_bytes()).unwrap();
        assert_eq!(&bytes[0..4], &[255, 64, 0, 255]);
        // last pixel of the first row is also cleared
        assert_eq!(&bytes[12..16], &[255, 64, 0, 255]);
    }
