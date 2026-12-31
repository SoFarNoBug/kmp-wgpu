#ifndef KMP_WGPU_NATIVE_H
#define KMP_WGPU_NATIVE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** ABI version (4): 0.9 WebGPU 1.0 IDL alignment. */
uint32_t kmp_wgpu_abi_version(void);

/** 1 if wgpu backend compiled in; 0 otherwise. */
uint32_t kmp_wgpu_has_wgpu(void);

/**
 * ADR 0011: generic IDL TLV dispatch. Returns a heap buffer with TLV response;
 * caller must free with `kmp_wgpu_idl_free`.
 */
uint8_t *kmp_wgpu_idl_call(
    uint32_t op,
    const uint8_t *args_ptr,
    uint32_t args_len,
    uint32_t *out_len);
void kmp_wgpu_idl_free(uint8_t *ptr, uint32_t len);

/** ADR 0011: create an IDL canvas handle (GPUCanvasContext native backing). 0 on failure. */
uint64_t kmp_wgpu_idl_canvas_create_metal(void *metal_layer, uint32_t width, uint32_t height);
uint64_t kmp_wgpu_idl_canvas_create_ohos(void *native_window, uint32_t width, uint32_t height);

#ifdef __cplusplus
}
#endif

#endif /* KMP_WGPU_NATIVE_H */
