package com.jlj.kmp.wgpu

open class GPUError(val message: String) : IdlNativeHandle {
    override val handle: Long = 0L
    override val idlKind: String = "error"
}
class GPUValidationError(message: String) : GPUError(message)
class GPUOutOfMemoryError(message: String) : GPUError(message)
class GPUInternalError(message: String) : GPUError(message)
class GPUPipelineError(message: String, val reason: GPUPipelineErrorReason) : GPUError(message)
class GPUDeviceLostInfo(val reason: GPUDeviceLostReason, val message: String)
class GPUUncapturedErrorEvent(val error: GPUError)
