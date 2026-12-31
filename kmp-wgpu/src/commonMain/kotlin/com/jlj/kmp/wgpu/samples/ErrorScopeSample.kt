package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUError
import com.jlj.kmp.wgpu.GPUErrorFilter

/** Sample: capture a validation error with pushErrorScope / popErrorScope instead of an exception. */
object ErrorScopeSample {
    suspend fun run(device: GPUDevice): GPUError? {
        device.pushErrorScope(GPUErrorFilter.VALIDATION)
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginComputePass()
        // No pipeline bound before dispatch -> validation error captured by the scope.
        pass.dispatchWorkgroups(1)
        pass.end()
        val cb = encoder.finish()
        device.queue.submit(cb)
        return device.popErrorScope()
    }
}
