package com.jlj.kmp.wgpu

internal actual object IdlNativeBridge {
    actual fun available(): Boolean = false

    actual fun call(op: Int, args: ByteArray): ByteArray =
        idlErrorResponse(idlUnavailableReason())

    actual suspend fun callAsync(op: Int, args: ByteArray): ByteArray = call(op, args)
}

internal actual fun idlUnavailableReason(): String =
    "H5 0.9 IDL wasm 运行时尚未编入本构建（重跑 kmp-wgpu-native/build-wasm.sh 并同步 kmp_wgpu_native*.js/wasm）"

private object JsEventLoopScheduler : GPUCallbackScheduler {
    override fun post(block: () -> Unit) {
        js("(function(f){ if (typeof setTimeout === 'function') setTimeout(f, 0); else f(); })")
            .unsafeCast<(() -> Unit) -> Unit>()(block)
    }
}

actual fun defaultGpuCallbackScheduler(): GPUCallbackScheduler = JsEventLoopScheduler
