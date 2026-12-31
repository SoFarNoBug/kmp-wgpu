//! Android JNI bridge for the 0.9 IDL runtime (ADR 0011/0012).
//! Only generic TLV dispatch + native canvas creation live here; old 0.8 JNI symbols were removed.

use jni::objects::{JByteArray, JClass, JObject};
use jni::sys::{jbyteArray, jint, jlong};
use jni::JNIEnv;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn log_e(env: &mut JNIEnv, msg: &str) {
    let Ok(tag) = env.new_string("kmp-wgpu-native") else {
        return;
    };
    let Ok(jmsg) = env.new_string(msg) else {
        return;
    };
    let _ = env.call_static_method(
        "android/util/Log",
        "e",
        "(Ljava/lang/String;Ljava/lang/String;)I",
        &[jni::objects::JValue::Object(&tag), jni::objects::JValue::Object(&jmsg)],
    );
}

fn release_window(ptr: *mut ndk_sys::ANativeWindow) {
    if !ptr.is_null() {
        unsafe { ndk_sys::ANativeWindow_release(ptr) };
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidIdlNative_nativeAbiVersion<'local>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jint {
    crate::abi_version_inner() as jint
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidIdlNative_nativeHasWgpu<'local>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jint {
    crate::has_wgpu_inner() as jint
}

/// ADR 0011: generic IDL TLV dispatch (0.9). Input/output are TLV bytes; never panics across FFI.
#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidIdlNative_nativeIdlCall<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    op: jint,
    args: JByteArray<'local>,
) -> jbyteArray {
    let input = if args.is_null() {
        Vec::new()
    } else {
        env.convert_byte_array(&args).unwrap_or_default()
    };
    let out = catch_unwind(AssertUnwindSafe(|| {
        crate::idl_runtime::call_raw(op.max(0) as u32, &input)
    }))
    .unwrap_or_else(|e| {
        let detail = if let Some(s) = e.downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = e.downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic".to_string()
        };
        let mut w = crate::idl_codec::Writer::new();
        w.begin_dict(1);
        w.kv_str("err", &format!("native panic in IDL runtime: {detail}"));
        w.into_bytes()
    });
    env.byte_array_from_slice(&out)
        .map(|a| a.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

/// ADR 0011/0012: create an IDL canvas handle bound to an `android.view.Surface`.
/// Takes ownership of one `ANativeWindow_fromSurface` reference (released when the canvas drops).
#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_surface_AndroidSurfaces_nativeIdlCanvasCreate(
    mut env: JNIEnv,
    _class: JClass,
    surface: JObject,
    width: jint,
    height: jint,
) -> jlong {
    if surface.is_null() {
        log_e(&mut env, "nativeIdlCanvasCreate: surface is null");
        return 0;
    }
    let window_ptr =
        unsafe { ndk_sys::ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
    if window_ptr.is_null() {
        log_e(&mut env, "nativeIdlCanvasCreate: ANativeWindow_fromSurface null");
        return 0;
    }
    let w = width.max(1) as u32;
    let h = height.max(1) as u32;
    let r = catch_unwind(AssertUnwindSafe(|| {
        crate::idl_runtime::register_canvas_from_android_window(
            window_ptr as *mut std::ffi::c_void,
            w,
            h,
        )
    }));
    match r {
        Ok(Ok(handle)) => handle as jlong,
        Ok(Err(e)) => {
            log_e(&mut env, &format!("nativeIdlCanvasCreate failed: {e}"));
            release_window(window_ptr);
            0
        }
        Err(_) => {
            log_e(&mut env, "nativeIdlCanvasCreate panic");
            release_window(window_ptr);
            0
        }
    }
}
