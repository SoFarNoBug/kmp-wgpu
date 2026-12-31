package com.jlj.kmp.wgpu

/**
 * Public exception for runtime failures of the 0.9 IDL runtime.
 *
 * Message format: `<operation> 失败: <native error>（<how to fix>）`.
 * Validation errors that WebGPU reports asynchronously are returned by
 * [GPUDevice.pushErrorScope] / [GPUDevice.popErrorScope] instead of being thrown.
 */
open class GpuException(message: String) : IllegalStateException(message)
