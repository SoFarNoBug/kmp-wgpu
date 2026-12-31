//! Android JNI：从 `android.view.Surface` 建 Session，供 Kotlin 外泵 tick。
//! Headless Compute（v1.1）句柄与 Surface Session **分表**，勿混用 tick/setCustomFs。

use crate::compute_readback::{FineGpu, HeadlessCompute};
use crate::fullscreen_pass::FullscreenSessionCore;
use crate::model_pass::ModelSessionCore;
use jni::objects::{
    JByteArray, JClass, JFloatArray, JIntArray, JObject, JString, JValue, ReleaseMode,
};
use jni::sys::{jboolean, jbyteArray, jfloat, jint, jlong, jlongArray, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, DisplayHandle, HandleError, HasDisplayHandle,
    HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::NonNull;
use std::sync::Mutex;

static LAST_CREATE_ERROR: Mutex<String> = Mutex::new(String::new());

fn set_last_create_error(msg: impl Into<String>) {
    if let Ok(mut g) = LAST_CREATE_ERROR.lock() {
        *g = msg.into();
    }
}

fn clear_last_create_error() {
    if let Ok(mut g) = LAST_CREATE_ERROR.lock() {
        g.clear();
    }
}

fn log_e(env: &mut JNIEnv, msg: &str) {
    let Ok(tag) = env.new_string("kmp-wgpu-native") else {
        return;
    };
    let Ok(text) = env.new_string(msg) else {
        return;
    };
    let _ = env.call_static_method(
        "android/util/Log",
        "e",
        "(Ljava/lang/String;Ljava/lang/String;)I",
        &[JValue::Object(&tag), JValue::Object(&text)],
    );
}

/// Some older Exynos/Mali devices (e.g. SM-A505F / exynos9610) create a Vulkan Present
/// session successfully but crash during the first rendered frame. Prefer GLES there.
fn android_prefer_gl(env: &mut JNIEnv) -> bool {
    let read_build = |env: &mut JNIEnv, name: &str| -> String {
        let Ok(obj) = env.get_static_field("android/os/Build", name, "Ljava/lang/String;") else {
            return String::new();
        };
        let Ok(obj) = obj.l() else { return String::new() };
        let js = JString::from(obj);
        env.get_string(&js).map(|s| s.into()).unwrap_or_default()
    };
    let hw = read_build(env, "HARDWARE").to_lowercase();
    let board = read_build(env, "BOARD").to_lowercase();
    hw.contains("exynos") || board.contains("exynos") || board.contains("universal9610")
}

fn log_i(env: &mut JNIEnv, msg: &str) {
    let Ok(tag) = env.new_string("kmp-wgpu-native") else {
        return;
    };
    let Ok(text) = env.new_string(msg) else {
        return;
    };
    let _ = env.call_static_method(
        "android/util/Log",
        "i",
        "(Ljava/lang/String;Ljava/lang/String;)I",
        &[JValue::Object(&tag), JValue::Object(&text)],
    );
}

/// Android Present：分后端尝试。部分 Mali/Exynos（如 A50）在 `VULKAN|GL` 联合枚举时
/// 会于 adapter sort 空指针 SIGSEGV；须单独枚举。顺序固定：先 Vulkan，失败再 GL。
fn try_fullscreen_with_backends(
    target: &AndroidSurfaceTarget,
    w: u32,
    h: u32,
    required_features_mask: u32,
    backends: wgpu::Backends,
) -> Result<FullscreenSessionCore, String> {
    let mut desc =
        wgpu::InstanceDescriptor::new_with_display_handle(Box::new(AndroidDisplayOwner));
    desc.backends = backends;
    let instance = wgpu::Instance::new(desc);
    let target_unsafe = unsafe { wgpu::SurfaceTargetUnsafe::from_display_and_window(target, target) }
        .map_err(|e| format!("surface_target: {e}"))?;
    let surface = unsafe { instance.create_surface_unsafe(target_unsafe) }
        .map_err(|e| format!("create_surface: {e}"))?;
    pollster::block_on(FullscreenSessionCore::create_with_surface(
        instance,
        surface,
        w,
        h,
        false,
        required_features_mask,
    ))
}

fn try_model_with_backends(
    target: &AndroidSurfaceTarget,
    w: u32,
    h: u32,
    backends: wgpu::Backends,
) -> Result<ModelSessionCore, String> {
    let mut desc =
        wgpu::InstanceDescriptor::new_with_display_handle(Box::new(AndroidDisplayOwner));
    desc.backends = backends;
    let instance = wgpu::Instance::new(desc);
    let target_unsafe = unsafe { wgpu::SurfaceTargetUnsafe::from_display_and_window(target, target) }
        .map_err(|e| format!("surface_target: {e}"))?;
    let surface = unsafe { instance.create_surface_unsafe(target_unsafe) }
        .map_err(|e| format!("create_surface: {e}"))?;
    pollster::block_on(ModelSessionCore::create_with_surface(
        instance, surface, w, h, false,
    ))
}

struct AndroidWindowPtr(*mut ndk_sys::ANativeWindow);

// Safety: ANativeWindow 与 create/destroy 配对；Session 仅在 Holm 渲染线程使用。
unsafe impl Send for AndroidWindowPtr {}
unsafe impl Sync for AndroidWindowPtr {}

/// wgpu 30：`InstanceDescriptor::display` 与 `create_surface` 都需要 DisplayHandle。
/// Android 无独立 display 连接，用空的 `AndroidDisplayHandle` 作平台标记（须与 surface 侧一致）。
#[derive(Debug)]
struct AndroidDisplayOwner;

impl HasDisplayHandle for AndroidDisplayOwner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe {
            DisplayHandle::borrow_raw(RawDisplayHandle::Android(AndroidDisplayHandle::new()))
        })
    }
}

struct AndroidSurfaceTarget {
    window: AndroidWindowPtr,
}

impl HasWindowHandle for AndroidSurfaceTarget {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let ptr = NonNull::new(self.window.0 as *mut _).ok_or(HandleError::Unavailable)?;
        let handle = AndroidNdkWindowHandle::new(ptr);
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::AndroidNdk(handle)) })
    }
}

impl HasDisplayHandle for AndroidSurfaceTarget {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let handle = AndroidDisplayHandle::new();
        Ok(unsafe { DisplayHandle::borrow_raw(RawDisplayHandle::Android(handle)) })
    }
}

struct NativeSession {
    core: FullscreenSessionCore,
    window: AndroidWindowPtr,
}

fn box_session(session: NativeSession) -> jlong {
    Box::into_raw(Box::new(session)) as jlong
}

unsafe fn from_handle<'a>(handle: jlong) -> Option<&'a mut NativeSession> {
    if handle == 0 {
        return None;
    }
    Some(&mut *(handle as *mut NativeSession))
}

fn release_window(ptr: *mut ndk_sys::ANativeWindow) {
    if !ptr.is_null() {
        unsafe { ndk_sys::ANativeWindow_release(ptr) };
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeAbiVersion(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    crate::abi_version_inner() as jint
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeHasWgpu(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    crate::has_wgpu_inner() as jint
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreate(
    mut env: JNIEnv,
    _class: JClass,
    surface: JObject,
    width: jint,
    height: jint,
    required_features_mask: jint,
) -> jlong {
    if surface.is_null() {
        set_last_create_error("surface is null");
        log_e(&mut env, "nativeCreate: surface is null");
        return 0;
    }
    // fromSurface already acquires; release once in destroy
    let window_ptr =
        unsafe { ndk_sys::ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
    if window_ptr.is_null() {
        set_last_create_error("ANativeWindow_fromSurface returned null");
        log_e(&mut env, "nativeCreate: ANativeWindow_fromSurface null");
        return 0;
    }

    let w = width.max(1) as u32;
    let h = height.max(1) as u32;
    let target = AndroidSurfaceTarget {
        window: AndroidWindowPtr(window_ptr),
    };
    let mask = required_features_mask as u32;

    // from_window 会把 display 置 None → MissingDisplayHandle；须 Instance.display + from_display_and_window。
    // 先 Vulkan 再 GL：避免 VULKAN|GL 联合枚举在部分 Mali 上 SIGSEGV（进程级，catch_unwind 救不了）。
    let prefer_gl = android_prefer_gl(&mut env);
    let created = catch_unwind(AssertUnwindSafe(|| {
        if prefer_gl {
            match try_fullscreen_with_backends(&target, w, h, mask, wgpu::Backends::GL) {
                Ok(core) => Ok(("GL", core)),
                Err(gl_err) => match try_fullscreen_with_backends(
                    &target,
                    w,
                    h,
                    mask,
                    wgpu::Backends::VULKAN,
                ) {
                    Ok(core) => Ok(("VULKAN", core)),
                    Err(vk_err) => Err(format!("GL: {gl_err}; VULKAN: {vk_err}")),
                },
            }
        } else {
            match try_fullscreen_with_backends(&target, w, h, mask, wgpu::Backends::VULKAN) {
                Ok(core) => Ok(("VULKAN", core)),
                Err(vk_err) => match try_fullscreen_with_backends(
                    &target,
                    w,
                    h,
                    mask,
                    wgpu::Backends::GL,
                ) {
                    Ok(core) => Ok(("GL", core)),
                    Err(gl_err) => Err(format!("VULKAN: {vk_err}; GL: {gl_err}")),
                },
            }
        }
    }));

    match created {
        Ok(Ok((backend, core))) => {
            clear_last_create_error();
            log_i(&mut env, &format!("nativeCreate ok backend={backend} {w}x{h}"));
            let h = box_session(NativeSession {
                core,
                window: AndroidWindowPtr(window_ptr),
            });
            crate::handle_kind::register(h as u64, crate::handle_kind::HandleKind::Present);
            h
        }
        Ok(Err(e)) => {
            set_last_create_error(&e);
            log_e(&mut env, &format!("nativeCreate failed: {e}"));
            release_window(window_ptr);
            0
        }
        Err(panic) => {
            let msg = format!("nativeCreate panic: {panic:?}");
            set_last_create_error(&msg);
            log_e(&mut env, &msg);
            release_window(window_ptr);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeLastCreateError(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let msg = LAST_CREATE_ERROR
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    env.new_string(msg)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }
    crate::handle_kind::unregister(handle as u64);
    let boxed = unsafe { Box::from_raw(handle as *mut NativeSession) };
    let ptr = boxed.window.0;
    drop(boxed);
    release_window(ptr);
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeResize(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    width: jint,
    height: jint,
) {
    if let Some(s) = unsafe { from_handle(handle) } {
        s.core.resize(width.max(1) as u32, height.max(1) as u32);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetFragmentShader(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    fs: JString,
) -> jboolean {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return JNI_FALSE;
    };
    let Ok(src) = env.get_string(&fs) else {
        return JNI_FALSE;
    };
    match s.core.set_fragment_shader(&src.to_string_lossy()) {
        Ok(()) => JNI_TRUE,
        Err(_) => JNI_FALSE,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetPlaying(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    playing: jboolean,
) {
    if let Some(s) = unsafe { from_handle(handle) } {
        s.core.set_playing(playing != JNI_FALSE);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeTick(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    dt_secs: jfloat,
) -> jboolean {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return JNI_FALSE;
    };
    match s.core.tick(dt_secs) {
        Ok(()) => JNI_TRUE,
        Err(_) => JNI_FALSE,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeGetCurrentTexture(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jboolean {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return JNI_FALSE;
    };
    match s.core.get_current_texture_fine() {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            s.core.error_sink.emit(crate::error_bridge::CODE_SURFACE, &e);
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateCurrentView(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jlong {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return 0;
    };
    match s.core.create_current_view() {
        Ok(p) => p as jlong,
        Err(e) => {
            s.core.error_sink.emit(crate::error_bridge::CODE_SURFACE, &e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativePresent(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jboolean {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return JNI_FALSE;
    };
    match s.core.present_frame() {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            s.core.error_sink.emit(crate::error_bridge::CODE_SURFACE, &e);
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativePreferredFormat(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jint {
    unsafe { from_handle(handle) }
        .map(|s| s.core.preferred_format_code() as jint)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSubmitOpsSurface<'local>(
    env: JNIEnv<'local>,
    _class: JClass,
    handle: jlong,
    ops: JByteArray<'local>,
) -> jboolean {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return JNI_FALSE;
    };
    let Ok(bytes) = env.convert_byte_array(&ops) else {
        return JNI_FALSE;
    };
    match unsafe { s.core.submit_ops_fine(&bytes) } {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            s.core.error_sink.emit(crate::error_bridge::CODE_SURFACE, &e);
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeResetDriveMode(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jboolean {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return JNI_FALSE;
    };
    match s.core.reset_drive_mode() {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            s.core.error_sink.emit(crate::error_bridge::CODE_SURFACE, &e);
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSurfaceAvailableFeatures(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jint {
    unsafe { from_handle(handle) }
        .map(|s| s.core.caps.available_features as jint)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSurfaceEnabledFeatures(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jint {
    unsafe { from_handle(handle) }
        .map(|s| s.core.caps.enabled_features as jint)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSurfaceLimits(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jlongArray {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return std::ptr::null_mut();
    };
    let flat = s.core.caps.limits_flat();
    let Ok(arr) = env.new_long_array(4) else {
        return std::ptr::null_mut();
    };
    let vals = [
        flat[0] as jlong,
        flat[1] as jlong,
        flat[2] as jlong,
        flat[3] as jlong,
    ];
    if env.set_long_array_region(&arr, 0, &vals).is_err() {
        return std::ptr::null_mut();
    }
    arr.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeBackendId(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let id = unsafe { from_handle(handle) }
        .map(|s| s.core.backend_id)
        .unwrap_or("wgpu-blocked");
    env.new_string(id)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeLastErrorCode(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let (code, _) = unsafe { from_handle(handle) }
        .map(|s| s.core.last_error())
        .unwrap_or_default();
    env.new_string(code)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeLastErrorMessage(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let (_, msg) = unsafe { from_handle(handle) }
        .map(|s| s.core.last_error())
        .unwrap_or_default();
    env.new_string(msg)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

/// 返回 String[]：code, message, code, message, …
#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDrainErrors<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jni::sys::jobjectArray {
    let Some(s) = (unsafe { from_handle(handle) }) else {
        return env
            .new_object_array(0, "java/lang/String", JObject::null())
            .map(|a| a.into_raw())
            .unwrap_or(std::ptr::null_mut());
    };
    let errs = s.core.drain_errors();
    let len = (errs.len() * 2) as i32;
    let Ok(arr) = env.new_object_array(len, "java/lang/String", JObject::null()) else {
        return env
            .new_object_array(0, "java/lang/String", JObject::null())
            .map(|a| a.into_raw())
            .unwrap_or(std::ptr::null_mut());
    };
    for (i, (code, msg)) in errs.into_iter().enumerate() {
        let Ok(jc) = env.new_string(&code) else {
            continue;
        };
        let Ok(jm) = env.new_string(&msg) else {
            continue;
        };
        let _ = env.set_object_array_element(&arr, (i * 2) as i32, jc);
        let _ = env.set_object_array_element(&arr, (i * 2 + 1) as i32, jm);
    }
    arr.into_raw()
}

// --- Offscreen Device（细 API + ComputeReadback 糖）· 与 NativeSession 分表 ---

fn box_offscreen(session: HeadlessCompute) -> jlong {
    Box::into_raw(Box::new(session)) as jlong
}

/// # Safety
/// `handle` must be 0, or a live `Box::into_raw` pointer to `HeadlessCompute` not yet destroyed.
unsafe fn from_offscreen<'a>(handle: jlong) -> Option<&'a mut HeadlessCompute> {
    if handle == 0 {
        return None;
    }
    Some(&mut *(handle as *mut HeadlessCompute))
}


unsafe fn fine_from_handle<'a>(handle: jlong) -> Option<crate::compute_readback::FineGpu<'a>> {
    match crate::handle_kind::kind_of(handle as u64) {
        Some(crate::handle_kind::HandleKind::Offscreen) => {
            from_offscreen(handle).map(|s| s.fine())
        }
        Some(crate::handle_kind::HandleKind::Present) => {
            from_handle(handle).map(|s| s.core.fine())
        }
        None => None,
    }
}


#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateOffscreenDevice(
    mut env: JNIEnv,
    _class: JClass,
    required_features_mask: jint,
) -> jlong {
    let created = catch_unwind(AssertUnwindSafe(|| {
        pollster::block_on(HeadlessCompute::create(
            false,
            required_features_mask as u32,
        ))
    }));
    match created {
        Ok(Ok(session)) => {
            clear_last_create_error();
            let h = box_offscreen(session);
            crate::handle_kind::register(h as u64, crate::handle_kind::HandleKind::Offscreen);
            h
        }
        Ok(Err(e)) => {
            set_last_create_error(&e);
            log_e(&mut env, &format!("nativeCreateOffscreenDevice failed: {e}"));
            0
        }
        Err(panic) => {
            let msg = format!("nativeCreateOffscreenDevice panic: {panic:?}");
            set_last_create_error(&msg);
            log_e(&mut env, &msg);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyOffscreenDevice(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }
    crate::handle_kind::unregister(handle as u64);
    let _ = unsafe { Box::from_raw(handle as *mut HeadlessCompute) };
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeOffscreenBackendId(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let id = unsafe { from_offscreen(handle) }
        .map(|s| s.backend_id)
        .unwrap_or("wgpu-blocked");
    env.new_string(id)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDeviceAvailableFeatures(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jint {
    unsafe { from_offscreen(handle) }
        .map(|s| s.caps.available_features as jint)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDeviceEnabledFeatures(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jint {
    unsafe { from_offscreen(handle) }
        .map(|s| s.caps.enabled_features as jint)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDeviceLimits(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jlongArray {
    let Some(s) = (unsafe { from_offscreen(handle) }) else {
        return std::ptr::null_mut();
    };
    let flat = s.caps.limits_flat();
    let Ok(arr) = env.new_long_array(4) else {
        return std::ptr::null_mut();
    };
    let vals = [
        flat[0] as jlong,
        flat[1] as jlong,
        flat[2] as jlong,
        flat[3] as jlong,
    ];
    if env.set_long_array_region(&arr, 0, &vals).is_err() {
        return std::ptr::null_mut();
    }
    arr.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateBuffer(
    _env: JNIEnv,
    _class: JClass,
    device_handle: jlong,
    size_bytes: jlong,
    usage: jint,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateBuffer: bad device/surface handle");
        return 0;
    };
    match fine.create_buffer(size_bytes.max(0) as u64, usage as u32) {
        Ok(ptr) => {
            clear_last_create_error();
            ptr as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeWriteBuffer<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    buffer_handle: jlong,
    offset: jlong,
    data: jni::objects::JByteArray<'local>,
) -> jni::sys::jboolean {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeWriteBuffer: bad device/surface handle");
        return jni::sys::JNI_FALSE;
    };
    if buffer_handle == 0 {
        set_last_create_error("nativeWriteBuffer: bad buffer handle");
        return jni::sys::JNI_FALSE;
    }
    let Ok(bytes) = env.convert_byte_array(&data) else {
        set_last_create_error("nativeWriteBuffer: convert_byte_array failed");
        return jni::sys::JNI_FALSE;
    };
    match unsafe {
        fine.write_buffer(
            buffer_handle as *mut wgpu::Buffer,
            offset.max(0) as u64,
            &bytes,
        )
    } {
        Ok(()) => {
            clear_last_create_error();
            jni::sys::JNI_TRUE
        }
        Err(e) => {
            set_last_create_error(&e);
            jni::sys::JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyBuffer(
    _env: JNIEnv,
    _class: JClass,
    _device_handle: jlong,
    buffer_handle: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_buffer(buffer_handle as *mut wgpu::Buffer);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateShaderModule<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    wgsl: JString<'local>,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateShaderModule: bad device");
        return 0;
    };
    let Ok(src) = env.get_string(&wgsl) else {
        set_last_create_error("nativeCreateShaderModule: bad wgsl");
        return 0;
    };
    let wgsl_str: String = src.into();
    match fine.create_shader_module(&wgsl_str) {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyShaderModule(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    module: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_shader_module(module as *mut wgpu::ShaderModule);
    }));
}

fn jbytes<'local>(env: &JNIEnv<'local>, data: &JByteArray<'local>) -> Result<Vec<u8>, String> {
    env.convert_byte_array(data)
        .map_err(|_| "convert_byte_array failed".to_string())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateBindGroupLayout<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    blob: JByteArray<'local>,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateBindGroupLayout: bad device");
        return 0;
    };
    let Ok(bytes) = jbytes(&env, &blob) else {
        set_last_create_error("nativeCreateBindGroupLayout: bad blob");
        return 0;
    };
    match fine.create_bind_group_layout(&bytes) {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyBindGroupLayout(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    layout: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_bind_group_layout(layout as *mut wgpu::BindGroupLayout);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreatePipelineLayout<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    blob: JByteArray<'local>,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreatePipelineLayout: bad device");
        return 0;
    };
    let Ok(bytes) = jbytes(&env, &blob) else {
        set_last_create_error("nativeCreatePipelineLayout: bad blob");
        return 0;
    };
    match unsafe { fine.create_pipeline_layout(&bytes) } {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyPipelineLayout(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    layout: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_pipeline_layout(layout as *mut wgpu::PipelineLayout);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateComputePipeline<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    layout: jlong,
    module: jlong,
    entry: JString<'local>,
) -> jlong {
    let Some(session) = (unsafe { from_offscreen(device_handle) }) else {
        set_last_create_error("nativeCreateComputePipeline: bad device");
        return 0;
    };
    let entry_owned = env.get_string(&entry).ok().map(|s| String::from(s));
    let entry_ref = entry_owned.as_deref().unwrap_or("main");
    match unsafe {
        session.create_compute_pipeline(
            layout as *mut wgpu::PipelineLayout,
            module as *mut wgpu::ShaderModule,
            entry_ref,
        )
    } {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyComputePipeline(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    pipeline: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_compute_pipeline(pipeline as *mut wgpu::ComputePipeline);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateBindGroup<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    layout: jlong,
    blob: JByteArray<'local>,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateBindGroup: bad device");
        return 0;
    };
    let Ok(bytes) = jbytes(&env, &blob) else {
        set_last_create_error("nativeCreateBindGroup: bad blob");
        return 0;
    };
    match unsafe { fine.create_bind_group(layout as *mut wgpu::BindGroupLayout, &bytes) } {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyBindGroup(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    group: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_bind_group(group as *mut wgpu::BindGroup);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSubmitOps<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    ops: JByteArray<'local>,
) -> jboolean {
    let Some(session) = (unsafe { from_offscreen(device_handle) }) else {
        set_last_create_error("nativeSubmitOps: bad device");
        return JNI_FALSE;
    };
    let Ok(bytes) = jbytes(&env, &ops) else {
        set_last_create_error("nativeSubmitOps: bad ops");
        return JNI_FALSE;
    };
    match unsafe { session.submit_ops(&bytes) } {
        Ok(()) => {
            clear_last_create_error();
            JNI_TRUE
        }
        Err(e) => {
            set_last_create_error(&e);
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeMapRead<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    buffer_handle: jlong,
    out: JByteArray<'local>,
) -> jint {
    let Some(session) = (unsafe { from_offscreen(device_handle) }) else {
        set_last_create_error("nativeMapRead: bad device");
        return -1;
    };
    let Ok(len) = env.get_array_length(&out) else {
        set_last_create_error("nativeMapRead: bad out");
        return -1;
    };
    if len <= 0 || buffer_handle == 0 {
        set_last_create_error("nativeMapRead: bad args");
        return -1;
    }
    let mut buf = vec![0u8; len as usize];
    match pollster::block_on(unsafe {
        session.map_read(buffer_handle as *mut wgpu::Buffer, &mut buf)
    }) {
        Ok(n) => {
            let signed: Vec<i8> = buf[..n].iter().map(|b| *b as i8).collect();
            if env.set_byte_array_region(&out, 0, &signed).is_err() {
                set_last_create_error("nativeMapRead: set_byte_array_region");
                return -1;
            }
            clear_last_create_error();
            n as jint
        }
        Err(e) => {
            set_last_create_error(&e);
            -1
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateTexture(
    _env: JNIEnv,
    _class: JClass,
    device_handle: jlong,
    width: jint,
    height: jint,
    format: jint,
    usage: jint,
    mip_level_count: jint,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateTexture: bad device");
        return 0;
    };
    match unsafe {
        fine.create_texture(
            width.max(0) as u32,
            height.max(0) as u32,
            format as u32,
            usage as u32,
            mip_level_count.max(1) as u32,
        )
    } {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateTextureEx(
    _env: JNIEnv,
    _class: JClass,
    device_handle: jlong,
    width: jint,
    height: jint,
    format: jint,
    usage: jint,
    mip_level_count: jint,
    depth_or_array_layers: jint,
    view_dimension: jint,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateTextureEx: bad device");
        return 0;
    };
    match unsafe {
        fine.create_texture_ex(
            width.max(0) as u32,
            height.max(0) as u32,
            format as u32,
            usage as u32,
            mip_level_count.max(1) as u32,
            depth_or_array_layers.max(1) as u32,
            view_dimension.max(0) as u32,
        )
    } {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyTexture(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    texture: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_texture(texture as *mut wgpu::Texture);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateTextureView(
    _env: JNIEnv,
    _class: JClass,
    device_handle: jlong,
    texture: jlong,
    base_mip_level: jint,
    mip_level_count: jint,
) -> jlong {
    Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateTextureViewEx(
        _env,
        _class,
        device_handle,
        texture,
        base_mip_level,
        mip_level_count,
        0,
        0,
        crate::fine_api_ops::TEX_DIM_2D as jint,
    )
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateTextureViewEx(
    _env: JNIEnv,
    _class: JClass,
    device_handle: jlong,
    texture: jlong,
    base_mip_level: jint,
    mip_level_count: jint,
    base_array_layer: jint,
    array_layer_count: jint,
    dimension: jint,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateTextureViewEx: bad device");
        return 0;
    };
    match unsafe {
        fine.create_texture_view_ex(
            texture as *mut wgpu::Texture,
            base_mip_level.max(0) as u32,
            mip_level_count.max(0) as u32,
            base_array_layer.max(0) as u32,
            array_layer_count.max(0) as u32,
            dimension.max(0) as u32,
        )
    } {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateQuerySet(
    _env: JNIEnv,
    _class: JClass,
    device_handle: jlong,
    ty: jint,
    count: jint,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateQuerySet: bad device");
        return 0;
    };
    match unsafe { fine.create_query_set(ty.max(0) as u32, count.max(0) as u32) } {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyQuerySet(
    _env: JNIEnv,
    _class: JClass,
    _device_handle: jlong,
    query_set: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        FineGpu::destroy_query_set(query_set as *mut wgpu::QuerySet);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeResolveQuerySet(
    _env: JNIEnv,
    _class: JClass,
    device_handle: jlong,
    query_set: jlong,
    first_query: jint,
    query_count: jint,
    destination: jlong,
    destination_offset: jlong,
) -> jboolean {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeResolveQuerySet: bad device");
        return jni::sys::JNI_FALSE;
    };
    match unsafe {
        fine.resolve_query_set(
            query_set as *mut wgpu::QuerySet,
            first_query.max(0) as u32,
            query_count.max(0) as u32,
            destination as *mut wgpu::Buffer,
            destination_offset.max(0) as u64,
        )
    } {
        Ok(()) => {
            clear_last_create_error();
            jni::sys::JNI_TRUE
        }
        Err(e) => {
            set_last_create_error(&e);
            jni::sys::JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeTimestampPeriod(
    _env: JNIEnv,
    _class: JClass,
    device_handle: jlong,
) -> jni::sys::jfloat {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        return 0f32;
    };
    fine.timestamp_period_ns()
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeWriteTexture<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    texture: jlong,
    mip_level: jint,
    origin_x: jint,
    origin_y: jint,
    width: jint,
    height: jint,
    depth: jint,
    data: jni::objects::JByteArray<'local>,
    data_offset: jlong,
    bytes_per_row: jint,
    rows_per_image: jint,
) -> jboolean {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeWriteTexture: bad device");
        return jni::sys::JNI_FALSE;
    };
    let bytes = match env.convert_byte_array(&data) {
        Ok(b) => b,
        Err(_) => {
            set_last_create_error("nativeWriteTexture: bad data");
            return jni::sys::JNI_FALSE;
        }
    };
    let off = data_offset.max(0) as usize;
    if off > bytes.len() {
        set_last_create_error("nativeWriteTexture: data_offset out of range");
        return jni::sys::JNI_FALSE;
    }
    match unsafe {
        fine.write_texture(
            texture as *mut wgpu::Texture,
            mip_level.max(0) as u32,
            origin_x.max(0) as u32,
            origin_y.max(0) as u32,
            width.max(0) as u32,
            height.max(0) as u32,
            depth.max(1) as u32,
            &bytes[off..],
            bytes_per_row.max(0) as u32,
            rows_per_image.max(0) as u32,
        )
    } {
        Ok(()) => {
            clear_last_create_error();
            jni::sys::JNI_TRUE
        }
        Err(e) => {
            set_last_create_error(&e);
            jni::sys::JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateSampler<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    blob: jni::objects::JByteArray<'local>,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateSampler: bad device");
        return 0;
    };
    let bytes = match env.convert_byte_array(&blob) {
        Ok(b) => b,
        Err(_) => {
            set_last_create_error("nativeCreateSampler: bad blob");
            return 0;
        }
    };
    match fine.create_sampler(&bytes) {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroySampler(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    sampler: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_sampler(sampler as *mut wgpu::Sampler);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyTextureView(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    view: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_texture_view(view as *mut wgpu::TextureView);
    }));
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateRenderPipeline<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    device_handle: jlong,
    layout: jlong,
    vs: jlong,
    vs_entry: JString<'local>,
    fs: jlong,
    fs_entry: JString<'local>,
    color_format: jint,
    vertex_blob: JByteArray<'local>,
) -> jlong {
    let Some(fine) = (unsafe { fine_from_handle(device_handle) }) else {
        set_last_create_error("nativeCreateRenderPipeline: bad device");
        return 0;
    };
    let vs_owned = env.get_string(&vs_entry).ok().map(|s| String::from(s));
    let fs_owned = env.get_string(&fs_entry).ok().map(|s| String::from(s));
    let vs_ref = vs_owned.as_deref().unwrap_or("vs_main");
    let fs_ref = fs_owned.as_deref().unwrap_or("fs_main");
    let Ok(bytes) = jbytes(&env, &vertex_blob) else {
        set_last_create_error("nativeCreateRenderPipeline: bad vertex blob");
        return 0;
    };
    match unsafe {
        fine.create_render_pipeline(
            layout as *mut wgpu::PipelineLayout,
            vs as *mut wgpu::ShaderModule,
            vs_ref,
            fs as *mut wgpu::ShaderModule,
            fs_ref,
            color_format as u32,
            &bytes,
        )
    } {
        Ok(p) => {
            clear_last_create_error();
            p as jlong
        }
        Err(e) => {
            set_last_create_error(&e);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyRenderPipeline(
    _env: JNIEnv,
    _class: JClass,
    _device: jlong,
    pipeline: jlong,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        HeadlessCompute::destroy_render_pipeline(pipeline as *mut wgpu::RenderPipeline);
    }));
}

/// 粗块：WGSL compute + f32[] 回读。失败返回 null，文案进 lastCreateError。
#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeComputeReadback<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    handle: jlong,
    wgsl: JString<'local>,
    input: JFloatArray<'local>,
    workgroup_count_x: jint,
) -> jni::sys::jfloatArray {
    let Some(session) = (unsafe { from_offscreen(handle) }) else {
        set_last_create_error("nativeComputeReadback: bad device handle");
        return std::ptr::null_mut();
    };
    let Ok(src) = env.get_string(&wgsl) else {
        set_last_create_error("nativeComputeReadback: bad wgsl");
        return std::ptr::null_mut();
    };
    let Ok(elems) = env.get_array_length(&input) else {
        set_last_create_error("nativeComputeReadback: bad input length");
        return std::ptr::null_mut();
    };
    if elems <= 0 {
        set_last_create_error("nativeComputeReadback: empty input");
        return std::ptr::null_mut();
    }
    let Ok(auto) = (unsafe { env.get_array_elements(&input, ReleaseMode::NoCopyBack) }) else {
        set_last_create_error("nativeComputeReadback: get_array_elements failed");
        return std::ptr::null_mut();
    };
    let input_vec: Vec<f32> = auto.iter().copied().collect();
    drop(auto);

    let wg = workgroup_count_x.max(1) as u32;
    let result = catch_unwind(AssertUnwindSafe(|| {
        pollster::block_on(session.run_f32(&src.to_string_lossy(), &input_vec, wg))
    }));
    match result {
        Ok(Ok(out)) => {
            clear_last_create_error();
            let Ok(arr) = env.new_float_array(out.len() as i32) else {
                set_last_create_error("nativeComputeReadback: new_float_array failed");
                return std::ptr::null_mut();
            };
            if env.set_float_array_region(&arr, 0, &out).is_err() {
                set_last_create_error("nativeComputeReadback: set_float_array_region failed");
                return std::ptr::null_mut();
            }
            arr.into_raw()
        }
        Ok(Err(e)) => {
            set_last_create_error(&e);
            log_e(&mut env, &format!("nativeComputeReadback failed: {e}"));
            std::ptr::null_mut()
        }
        Err(panic) => {
            let msg = format!("nativeComputeReadback panic: {panic:?}");
            set_last_create_error(&msg);
            log_e(&mut env, &msg);
            std::ptr::null_mut()
        }
    }
}

// --- ModelPass · 与 Fullscreen NativeSession 分表 ---

struct ModelNativeSession {
    core: ModelSessionCore,
    window: AndroidWindowPtr,
}

fn box_model(session: ModelNativeSession) -> jlong {
    Box::into_raw(Box::new(session)) as jlong
}

unsafe fn from_model<'a>(handle: jlong) -> Option<&'a mut ModelNativeSession> {
    if handle == 0 {
        return None;
    }
    Some(&mut *(handle as *mut ModelNativeSession))
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeCreateModel(
    mut env: JNIEnv,
    _class: JClass,
    surface: JObject,
    width: jint,
    height: jint,
) -> jlong {
    if surface.is_null() {
        set_last_create_error("surface is null");
        log_e(&mut env, "nativeCreateModel: surface is null");
        return 0;
    }
    let window_ptr =
        unsafe { ndk_sys::ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
    if window_ptr.is_null() {
        set_last_create_error("ANativeWindow_fromSurface returned null");
        log_e(&mut env, "nativeCreateModel: ANativeWindow_fromSurface null");
        return 0;
    }

    let w = width.max(1) as u32;
    let h = height.max(1) as u32;
    let target = AndroidSurfaceTarget {
        window: AndroidWindowPtr(window_ptr),
    };

    let prefer_gl = android_prefer_gl(&mut env);
    let created = catch_unwind(AssertUnwindSafe(|| {
        if prefer_gl {
            match try_model_with_backends(&target, w, h, wgpu::Backends::GL) {
                Ok(core) => Ok(("GL", core)),
                Err(gl_err) => match try_model_with_backends(&target, w, h, wgpu::Backends::VULKAN) {
                    Ok(core) => Ok(("VULKAN", core)),
                    Err(vk_err) => Err(format!("GL: {gl_err}; VULKAN: {vk_err}")),
                },
            }
        } else {
            match try_model_with_backends(&target, w, h, wgpu::Backends::VULKAN) {
                Ok(core) => Ok(("VULKAN", core)),
                Err(vk_err) => match try_model_with_backends(&target, w, h, wgpu::Backends::GL) {
                    Ok(core) => Ok(("GL", core)),
                    Err(gl_err) => Err(format!("VULKAN: {vk_err}; GL: {gl_err}")),
                },
            }
        }
    }));

    match created {
        Ok(Ok((backend, core))) => {
            clear_last_create_error();
            log_i(
                &mut env,
                &format!("nativeCreateModel ok backend={backend} {w}x{h}"),
            );
            box_model(ModelNativeSession {
                core,
                window: AndroidWindowPtr(window_ptr),
            })
        }
        Ok(Err(e)) => {
            set_last_create_error(&e);
            log_e(&mut env, &format!("nativeCreateModel failed: {e}"));
            release_window(window_ptr);
            0
        }
        Err(panic) => {
            let msg = format!("nativeCreateModel panic: {panic:?}");
            set_last_create_error(&msg);
            log_e(&mut env, &msg);
            release_window(window_ptr);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDestroyModel(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle == 0 {
        return;
    }
    let boxed = unsafe { Box::from_raw(handle as *mut ModelNativeSession) };
    let ptr = boxed.window.0;
    drop(boxed);
    release_window(ptr);
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeResizeModel(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    width: jint,
    height: jint,
) {
    if let Some(s) = unsafe { from_model(handle) } {
        s.core.resize(width.max(1) as u32, height.max(1) as u32);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetMeshes(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    verts: JFloatArray,
    indices: JIntArray,
) -> jboolean {
    let Some(s) = (unsafe { from_model(handle) }) else {
        return JNI_FALSE;
    };
    let Ok(v_auto) = (unsafe { env.get_array_elements(&verts, ReleaseMode::NoCopyBack) }) else {
        return JNI_FALSE;
    };
    let verts_vec: Vec<f32> = v_auto.iter().copied().collect();
    drop(v_auto);
    let Ok(i_auto) = (unsafe { env.get_array_elements(&indices, ReleaseMode::NoCopyBack) }) else {
        return JNI_FALSE;
    };
    let indices_vec: Vec<u32> = i_auto.iter().map(|x| *x as u32).collect();
    drop(i_auto);
    match s.core.set_meshes(&verts_vec, &indices_vec) {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            log_e(&mut env, &format!("nativeSetMeshes: {e}"));
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetFrame(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    mvp: JFloatArray,
    color: JFloatArray,
    lit: jboolean,
    light_dir: JFloatArray,
) {
    let Some(s) = (unsafe { from_model(handle) }) else {
        return;
    };
    let Ok(mvp_a) = (unsafe { env.get_array_elements(&mvp, ReleaseMode::NoCopyBack) }) else {
        return;
    };
    if mvp_a.len() < 16 {
        return;
    }
    let mut mvp16 = [0.0f32; 16];
    mvp16.copy_from_slice(&mvp_a[..16]);
    drop(mvp_a);
    let Ok(c_a) = (unsafe { env.get_array_elements(&color, ReleaseMode::NoCopyBack) }) else {
        return;
    };
    if c_a.len() < 4 {
        return;
    }
    let mut color4 = [0.0f32; 4];
    color4.copy_from_slice(&c_a[..4]);
    drop(c_a);
    let Ok(l_a) = (unsafe { env.get_array_elements(&light_dir, ReleaseMode::NoCopyBack) }) else {
        return;
    };
    if l_a.len() < 3 {
        return;
    }
    let mut ld = [0.0f32; 3];
    ld.copy_from_slice(&l_a[..3]);
    drop(l_a);
    s.core
        .set_frame(&mvp16, &color4, lit != JNI_FALSE, &ld);
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetModelMaterial(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    metallic: jfloat,
    roughness: jfloat,
) {
    if let Some(s) = unsafe { from_model(handle) } {
        s.core.set_material(metallic, roughness);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetModelEye(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    eye: JFloatArray,
) {
    let Some(s) = (unsafe { from_model(handle) }) else {
        return;
    };
    let Ok(a) = (unsafe { env.get_array_elements(&eye, ReleaseMode::NoCopyBack) }) else {
        return;
    };
    if a.len() < 3 {
        return;
    }
    let e = [a[0], a[1], a[2]];
    drop(a);
    s.core.set_eye(&e);
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetModelLights(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    dirs: JFloatArray,
    colors: JFloatArray,
    intensities: JFloatArray,
) {
    let Some(s) = (unsafe { from_model(handle) }) else {
        return;
    };
    let Ok(d_a) = (unsafe { env.get_array_elements(&dirs, ReleaseMode::NoCopyBack) }) else {
        return;
    };
    let Ok(c_a) = (unsafe { env.get_array_elements(&colors, ReleaseMode::NoCopyBack) }) else {
        return;
    };
    let Ok(i_a) = (unsafe { env.get_array_elements(&intensities, ReleaseMode::NoCopyBack) }) else {
        return;
    };
    let n = (d_a.len() / 3).min(c_a.len() / 3).min(i_a.len()).min(8);
    let mut ds = Vec::with_capacity(n);
    let mut cs = Vec::with_capacity(n);
    let mut is = Vec::with_capacity(n);
    for i in 0..n {
        ds.push([d_a[i * 3], d_a[i * 3 + 1], d_a[i * 3 + 2]]);
        cs.push([c_a[i * 3], c_a[i * 3 + 1], c_a[i * 3 + 2]]);
        is.push(i_a[i]);
    }
    drop(d_a);
    drop(c_a);
    drop(i_a);
    s.core.set_lights(&ds, &cs, &is);
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetModelBaseColorRgba(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    rgba: JByteArray,
    width: jint,
    height: jint,
) -> jboolean {
    let Some(s) = (unsafe { from_model(handle) }) else {
        return JNI_FALSE;
    };
    let Ok(bytes) = env.convert_byte_array(&rgba) else {
        return JNI_FALSE;
    };
    match s
        .core
        .set_base_color_rgba(&bytes, width.max(1) as u32, height.max(1) as u32)
    {
        Ok(()) => JNI_TRUE,
        Err(e) => {
            log_e(&mut env, &format!("nativeSetModelBaseColorRgba: {e}"));
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeClearModelBaseColor(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if let Some(s) = unsafe { from_model(handle) } {
        s.core.clear_base_color_texture();
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeSetPlayingModel(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    playing: jboolean,
) {
    if let Some(s) = unsafe { from_model(handle) } {
        s.core.set_playing(playing != JNI_FALSE);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeTickModel(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
    dt_secs: jfloat,
) -> jboolean {
    let Some(s) = (unsafe { from_model(handle) }) else {
        return JNI_FALSE;
    };
    match s.core.tick(dt_secs) {
        Ok(()) => JNI_TRUE,
        Err(_) => JNI_FALSE,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeBackendIdModel(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let id = unsafe { from_model(handle) }
        .map(|s| s.core.backend_id)
        .unwrap_or("wgpu-blocked");
    env.new_string(id)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeLastErrorCodeModel(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let (code, _) = unsafe { from_model(handle) }
        .map(|s| s.core.last_error())
        .unwrap_or_default();
    env.new_string(code)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeLastErrorMessageModel(
    env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let (_, msg) = unsafe { from_model(handle) }
        .map(|s| s.core.last_error())
        .unwrap_or_default();
    env.new_string(msg)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeDrainErrorsModel<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> jni::sys::jobjectArray {
    let Some(s) = (unsafe { from_model(handle) }) else {
        return env
            .new_object_array(0, "java/lang/String", JObject::null())
            .map(|a| a.into_raw())
            .unwrap_or(std::ptr::null_mut());
    };
    let errs = s.core.drain_errors();
    let len = (errs.len() * 2) as i32;
    let Ok(arr) = env.new_object_array(len, "java/lang/String", JObject::null()) else {
        return env
            .new_object_array(0, "java/lang/String", JObject::null())
            .map(|a| a.into_raw())
            .unwrap_or(std::ptr::null_mut());
    };
    for (i, (code, msg)) in errs.into_iter().enumerate() {
        let Ok(jc) = env.new_string(&code) else {
            continue;
        };
        let Ok(jm) = env.new_string(&msg) else {
            continue;
        };
        let _ = env.set_object_array_element(&arr, (i * 2) as i32, jc);
        let _ = env.set_object_array_element(&arr, (i * 2 + 1) as i32, jm);
    }
    arr.into_raw()
}

/// ADR 0011: generic IDL TLV dispatch (0.9). Input/output are TLV bytes; never panics across FFI.
#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeIdlCall<'local>(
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
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::idl_runtime::call_raw(op.max(0) as u32, &input)
    }))
    .unwrap_or_else(|_| {
        let mut w = crate::idl_codec::Writer::new();
        w.begin_dict(1);
        w.kv_str("err", "native panic in IDL runtime");
        w.into_bytes()
    });
    env.byte_array_from_slice(&out)
        .map(|a| a.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

/// ADR 0011: create an IDL canvas handle bound to an `android.view.Surface`.
/// Takes ownership of one `ANativeWindow_fromSurface` reference (released when the canvas drops).
#[no_mangle]
pub extern "system" fn Java_com_jlj_kmp_wgpu_AndroidWgpuPlatform_nativeIdlCanvasCreate(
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
