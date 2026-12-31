#ifndef KMP_WGPU_NATIVE_H
#define KMP_WGPU_NATIVE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** ABI version (3); bump when C Session layout/semantics break. */
uint32_t kmp_wgpu_abi_version(void);

/** 1 if wgpu backend compiled in; 0 otherwise. */
uint32_t kmp_wgpu_has_wgpu(void);

/**
 * Create a Present Session bound to a CAMetalLayer (iOS).
 * @param metal_layer  CAMetalLayer* (not retained by Rust; must outlive the session)
 * @param width        pixel width (>=1)
 * @param height       pixel height (>=1)
 * @param required_features_mask  ADR 0008 Feature 位旗（可 0）
 * @return opaque handle, or 0 on failure
 */
uint64_t kmp_wgpu_session_create_metal(
    void *metal_layer,
    uint32_t width,
    uint32_t height,
    uint32_t required_features_mask);

/**
 * Create a Present Session bound to an OHNativeWindow (HarmonyOS / ADR 0010).
 * @param native_window  OHNativeWindow* from XComponent OnSurfaceCreated (must outlive session)
 * @param width          pixel width (>=1)
 * @param height         pixel height (>=1)
 * @param required_features_mask  ADR 0008 Feature 位旗（可 0）
 * @return opaque handle, or 0 on failure
 */
uint64_t kmp_wgpu_session_create_ohos(
    void *native_window,
    uint32_t width,
    uint32_t height,
    uint32_t required_features_mask);

/**
 * Last create_metal / create_ohos / create_android failure reason (NUL-terminated UTF-8).
 * Empty if the last create succeeded. Independent of session handle.
 */
uint32_t kmp_wgpu_last_create_error(char *out_buf, uint32_t out_len);

void kmp_wgpu_session_destroy(uint64_t handle);

void kmp_wgpu_session_resize(uint64_t handle, uint32_t width, uint32_t height);

/**
 * Set WGSL fragment body (shell provides vs_main + uniforms).
 * Empty / NULL clears fragment; tick then clear-only.
 * @return 1 on success, 0 on failure
 */
uint32_t kmp_wgpu_session_set_fragment_shader(uint64_t handle, const char *fs);

void kmp_wgpu_session_set_playing(uint64_t handle, uint32_t playing);

/**
 * Advance one frame.
 * @return 1 on success, 0 on failure / invalid handle
 */
uint32_t kmp_wgpu_session_tick(uint64_t handle, float dt_secs);

/**
 * P4 细 Present（ADR 0006）：acquire swap 纹理；成功后须 create_current_view + submit_ops + present。
 * @return 1=ok 0=fail（与 Fullscreen tick 互斥）
 */
uint32_t kmp_wgpu_session_get_current_texture(uint64_t handle);

/** 对当前 pending 帧建 TextureView；0=失败。 */
uint64_t kmp_wgpu_session_create_current_view(uint64_t handle);

/** present 当前 pending 帧；1=ok 0=fail。 */
uint32_t kmp_wgpu_session_present(uint64_t handle);

/** 表面 preferred format：0=RGBA8Unorm 1=RGBA8UnormSrgb（近似）。 */
uint32_t kmp_wgpu_session_preferred_format(uint64_t handle);

/** Present Session 上重放 Encoder ops（version=4）；1=ok 0=fail。 */
uint32_t kmp_wgpu_session_submit_ops(uint64_t handle, const uint8_t *ops, uint32_t len);

/**
 * 停旧泵：drive_mode → Idle（Fine ↔ Fullscreen 切换前调用）。
 * pending 未 present 时失败。1=ok 0=fail。
 */
uint32_t kmp_wgpu_session_reset_drive_mode(uint64_t handle);

/**
 * P5 caps（Present / SurfaceDevice）：精选 feature 位旗；
 * out_limits[4] = maxTextureDimension2D, maxBufferSize, maxBindGroups, maxComputeWorkgroupsPerDimension。
 * limits 返回 1=ok 0=fail。
 */
uint32_t kmp_wgpu_session_available_features(uint64_t handle);
uint32_t kmp_wgpu_session_enabled_features(uint64_t handle);
uint32_t kmp_wgpu_session_limits(uint64_t handle, uint64_t *out_limits);

/**
 * Copy backend id into out_buf (NUL-terminated). Truncates if needed.
 * @return bytes written excluding NUL, or 0
 */
uint32_t kmp_wgpu_session_backend_id(uint64_t handle, char *out_buf, uint32_t out_len);

/**
 * Last error code / message after failed set_fragment_shader / tick / uncaptured wgpu.
 * Copies NUL-terminated UTF-8; truncates if needed.
 * @return bytes written excluding NUL, or 0
 */
uint32_t kmp_wgpu_session_last_error_code(uint64_t handle, char *out_buf, uint32_t out_len);
uint32_t kmp_wgpu_session_last_error_message(uint64_t handle, char *out_buf, uint32_t out_len);

/**
 * Offscreen Device（细 API Device / ComputeReadback 糖）：无 Surface；与 Present Session 分表。
 * @param required_features_mask  ADR 0008 Feature 位旗（可 0）
 * @return opaque handle, or 0 on failure（文案见 kmp_wgpu_last_create_error）
 */
uint64_t kmp_wgpu_device_create(uint32_t required_features_mask);

void kmp_wgpu_device_destroy(uint64_t handle);

uint32_t kmp_wgpu_device_backend_id(uint64_t handle, char *out_buf, uint32_t out_len);

/** P5 caps（离屏 Device）。语义同 session_*。 */
uint32_t kmp_wgpu_device_available_features(uint64_t handle);
uint32_t kmp_wgpu_device_enabled_features(uint64_t handle);
uint32_t kmp_wgpu_device_limits(uint64_t handle, uint64_t *out_limits);

/** P0 Buffer：返回 buffer opaque handle；0 = 失败。usage 位旗对齐 Kotlin BufferUsage。 */
uint64_t kmp_wgpu_device_create_buffer(uint64_t device, uint64_t size_bytes, uint32_t usage);

/** 写入 buffer；1=ok 0=fail。 */
uint32_t kmp_wgpu_device_write_buffer(
    uint64_t device,
    uint64_t buffer,
    uint64_t offset,
    const uint8_t *data,
    uint32_t data_len);

void kmp_wgpu_device_destroy_buffer(uint64_t device, uint64_t buffer);

/** P1 细 API。句柄 0 = 失败（文案见 kmp_wgpu_last_create_error）。 */
uint64_t kmp_wgpu_device_create_shader_module(uint64_t device, const char *wgsl);
void kmp_wgpu_device_destroy_shader_module(uint64_t device, uint64_t module);
uint64_t kmp_wgpu_device_create_bind_group_layout(uint64_t device, const uint8_t *blob, uint32_t len);
void kmp_wgpu_device_destroy_bind_group_layout(uint64_t device, uint64_t layout);
uint64_t kmp_wgpu_device_create_pipeline_layout(uint64_t device, const uint8_t *blob, uint32_t len);
void kmp_wgpu_device_destroy_pipeline_layout(uint64_t device, uint64_t layout);
uint64_t kmp_wgpu_device_create_compute_pipeline(
    uint64_t device, uint64_t layout, uint64_t module, const char *entry_point);
void kmp_wgpu_device_destroy_compute_pipeline(uint64_t device, uint64_t pipeline);
uint64_t kmp_wgpu_device_create_bind_group(
    uint64_t device, uint64_t layout, const uint8_t *blob, uint32_t len);
void kmp_wgpu_device_destroy_bind_group(uint64_t device, uint64_t group);
/** 1=ok 0=fail。ops 为 Kotlin Encoder 命令包（version=4；含 copyBufferToTexture）。 */
uint32_t kmp_wgpu_device_submit_ops(uint64_t device, const uint8_t *ops, uint32_t len);
/** 返回读到的字节数；0=失败。 */
uint32_t kmp_wgpu_device_map_read(uint64_t device, uint64_t buffer, uint8_t *out, uint32_t out_cap);

/**
 * Create a 2D texture (P2/P3 offscreen).
 * @param format  0=RGBA8Unorm, 1=RGBA8UnormSrgb, … 5=RGBA16Float, 6=Depth32Float, 7=Rg11b10Ufloat
 * @param usage   TextureUsage bitset (non-zero)
 * @param mip_level_count  >=1
 * @return opaque handle, or 0 on failure
 */
uint64_t kmp_wgpu_device_create_texture(
    uint64_t device, uint32_t width, uint32_t height, uint32_t format, uint32_t usage,
    uint32_t mip_level_count);

/**
 * ADR 0010：2D / cube / 2D-array texture.
 * @param depth_or_array_layers  2D=1；cube=6；2D array=N
 * @param view_dimension  0=D2, 1=CUBE, 2=D2_ARRAY
 * @return opaque handle, or 0 on failure
 */
uint64_t kmp_wgpu_device_create_texture_ex(
    uint64_t device, uint32_t width, uint32_t height, uint32_t format, uint32_t usage,
    uint32_t mip_level_count, uint32_t depth_or_array_layers, uint32_t view_dimension);
void kmp_wgpu_device_destroy_texture(uint64_t device, uint64_t texture);

/**
 * Create a texture view over a mip range.
 * @param base_mip_level  first mip (0-based)
 * @param mip_level_count  >=1；0 = remaining mips from base（native）
 * @return opaque handle, or 0 on failure
 */
uint64_t kmp_wgpu_device_create_texture_view(
    uint64_t device, uint64_t texture, uint32_t base_mip_level, uint32_t mip_level_count);
/**
 * ADR 0010：mip + array + dimension（0=D2, 1=CUBE, 2=D2_ARRAY）。
 * array_layer_count=0 表示从 base 到末层。
 */
uint64_t kmp_wgpu_device_create_texture_view_ex(
    uint64_t device, uint64_t texture,
    uint32_t base_mip_level, uint32_t mip_level_count,
    uint32_t base_array_layer, uint32_t array_layer_count,
    uint32_t dimension);
void kmp_wgpu_device_destroy_texture_view(uint64_t device, uint64_t view);

/** QuerySet：type 0=occlusion, 1=timestamp；失败返回 0。 */
uint64_t kmp_wgpu_device_create_query_set(uint64_t device, uint32_t type, uint32_t count);
void kmp_wgpu_device_destroy_query_set(uint64_t device, uint64_t query_set);
/** resolve → destination buffer；成功返回 1。 */
uint32_t kmp_wgpu_device_resolve_query_set(
    uint64_t device, uint64_t query_set,
    uint32_t first_query, uint32_t query_count,
    uint64_t destination, uint64_t destination_offset);
/** 纳秒/tick；坏句柄返回 0。 */
float kmp_wgpu_device_timestamp_period(uint64_t device);

/**
 * Host write into texture (near queue.writeTexture).
 * @param bytes_per_row  must be a multiple of 256 and >= width*4
 * @param rows_per_image  >= height
 * @return 1 on success, 0 on failure
 */
uint32_t kmp_wgpu_device_write_texture(
    uint64_t device, uint64_t texture, uint32_t mip_level, uint32_t origin_x, uint32_t origin_y,
    uint32_t width, uint32_t height, uint32_t depth,
    const uint8_t *data, uint32_t data_len, uint32_t data_offset,
    uint32_t bytes_per_row, uint32_t rows_per_image);

/**
 * Create a sampler from a little-endian descriptor blob (9×u32: filters/address/lod/compare).
 * @return opaque handle, or 0 on failure
 */
uint64_t kmp_wgpu_device_create_sampler(uint64_t device, const uint8_t *blob, uint32_t len);
void kmp_wgpu_device_destroy_sampler(uint64_t device, uint64_t sampler);

/**
 * Create an offscreen render pipeline (color target only; no depth).
 * @param layout  pipeline layout handle, or 0 for default empty layout if supported
 * @param color_format  0=RGBA8Unorm, 1=RGBA8UnormSrgb
 * @param vertex_layouts  little-endian vertex layout blob (may be empty)
 * @return opaque handle, or 0 on failure
 */
uint64_t kmp_wgpu_device_create_render_pipeline(
    uint64_t device,
    uint64_t layout,
    uint64_t vs_module,
    const char *vs_entry,
    uint64_t fs_module,
    const char *fs_entry,
    uint32_t color_format,
    const uint8_t *vertex_layouts,
    uint32_t vertex_layouts_len);
void kmp_wgpu_device_destroy_render_pipeline(uint64_t device, uint64_t pipeline);

/**
 * WGSL compute + f32 回读（ComputeReadback 糖）。
 * @param out_floats 调用方缓冲；out_cap 为可写 float 个数（通常 = input_len）
 * @return 写入的 float 个数；0 = 失败（文案见 kmp_wgpu_last_create_error）
 */
uint32_t kmp_wgpu_compute_readback_run(
    uint64_t handle,
    const char *wgsl,
    const float *input,
    uint32_t input_len,
    uint32_t workgroup_count_x,
    float *out_floats,
    uint32_t out_cap);

/**
 * ModelPass — mesh Present Session（与 Fullscreen Session / Offscreen Device 分表）。
 * Create bound to CAMetalLayer (iOS) or OHNativeWindow (Ohos). Surface not retained; must outlive handle.
 * Failures: handle 0 + kmp_wgpu_last_create_error.
 */
uint64_t kmp_wgpu_model_create_metal(void *metal_layer, uint32_t width, uint32_t height);
uint64_t kmp_wgpu_model_create_ohos(void *native_window, uint32_t width, uint32_t height);

void kmp_wgpu_model_destroy(uint64_t handle);

void kmp_wgpu_model_resize(uint64_t handle, uint32_t width, uint32_t height);

/**
 * Upload interleaved pos3+nrm3+uv2 verts (vert_floats % 8 == 0) and uint32 indices
 * (passed as int32_t*; cast to u32). Empty verts or indices clears mesh.
 * @return 1 on success, 0 on failure / bad handle
 */
uint32_t kmp_wgpu_model_set_meshes(
    uint64_t handle,
    const float *verts,
    uint32_t vert_floats,
    const int32_t *indices,
    uint32_t index_count);

/**
 * Per-frame uniforms: column-major mvp16, rgba color4, lit flag, light_dir xyz.
 * Null / short pointers are no-ops (same guard style as Android JNI).
 * Prefer set_material / set_eye / set_lights / set_base_color_rgba for ADR 0021.
 */
void kmp_wgpu_model_set_frame(
    uint64_t handle,
    const float *mvp16,
    const float *color4,
    uint32_t lit,
    const float *light_dir3);

/** metallic / roughness in [0,1]. */
void kmp_wgpu_model_set_material(uint64_t handle, float metallic, float roughness);

/** eye xyz for PBR view vector. */
void kmp_wgpu_model_set_eye(uint64_t handle, const float *eye3);

/**
 * Up to 8 lights. dirs/colors are packed xyz triples; intensities length = light_count.
 * light_count 0 = unlit.
 */
void kmp_wgpu_model_set_lights(
    uint64_t handle,
    const float *dirs,
    const float *colors,
    const float *intensities,
    uint32_t light_count);

/**
 * Upload RGBA8888 baseColor; enables texturing. width/height > 0; rgba length >= w*h*4.
 * @return 1 on success, 0 on failure
 */
uint32_t kmp_wgpu_model_set_base_color_rgba(
    uint64_t handle,
    const uint8_t *rgba,
    uint32_t byte_len,
    uint32_t width,
    uint32_t height);

/** Clear baseColor texture (solid color / factor path). */
void kmp_wgpu_model_clear_base_color(uint64_t handle);

void kmp_wgpu_model_set_playing(uint64_t handle, uint32_t playing);

/**
 * Advance one frame.
 * @return 1 on success, 0 on failure / invalid handle
 */
uint32_t kmp_wgpu_model_tick(uint64_t handle, float dt_secs);

uint32_t kmp_wgpu_model_backend_id(uint64_t handle, char *out_buf, uint32_t out_len);
uint32_t kmp_wgpu_model_last_error_code(uint64_t handle, char *out_buf, uint32_t out_len);
uint32_t kmp_wgpu_model_last_error_message(uint64_t handle, char *out_buf, uint32_t out_len);

/* ADR 0011: generic IDL TLV dispatch. Returns heap buffer; free with kmp_wgpu_idl_free. */
uint8_t *kmp_wgpu_idl_call(
    uint32_t op,
    const uint8_t *args_ptr,
    uint32_t args_len,
    uint32_t *out_len);
void kmp_wgpu_idl_free(uint8_t *ptr, uint32_t len);

/* ADR 0011: create an IDL canvas handle (GPUCanvasContext native backing). 0 on failure. */
uint64_t kmp_wgpu_idl_canvas_create_metal(void *metal_layer, uint32_t width, uint32_t height);
uint64_t kmp_wgpu_idl_canvas_create_ohos(void *native_window, uint32_t width, uint32_t height);

#ifdef __cplusplus
}
#endif

#endif /* KMP_WGPU_NATIVE_H */
