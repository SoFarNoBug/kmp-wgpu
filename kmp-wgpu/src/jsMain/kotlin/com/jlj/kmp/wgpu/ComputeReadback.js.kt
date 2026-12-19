package com.jlj.kmp.wgpu

/**
 * H5 ComputeReadback 糖：创建 OffscreenDevice，计算走细 API（ADR 0002）。
 */

actual fun createComputeReadback(): ComputeReadback? = null

actual fun createComputeReadbackAsync(onDone: (Result<ComputeReadback>) -> Unit) {
    createDeviceAsync(emptySet()) { created ->
        onDone(created.map { ComputeReadback(it) })
    }
}
