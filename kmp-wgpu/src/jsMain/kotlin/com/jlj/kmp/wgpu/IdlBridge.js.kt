package com.jlj.kmp.wgpu

import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException
import kotlin.coroutines.suspendCoroutine

/**
 * H5 transport for the 0.9 IDL runtime (ADR 0011/0012).
 *
 * Requires the page to load `kmp_wgpu_native.js` + `.wasm` and expose:
 * ```
 * window.__kmpWgpu = {
 *   ready: true, abiVersion(), hasWgpu(),
 *   idlCall(op, bytes) -> bytes,
 *   idlCallAsync(op, bytes) -> Promise<bytes>,
 *   idlCanvasCreate(canvas, w, h) -> number,
 * }
 * ```
 * See the contract documented in `docs/guide.md` (H5 section).
 */
internal actual object IdlNativeBridge {
    actual fun available(): Boolean = js(
        "(typeof window !== 'undefined' && !!window.__kmpWgpu && window.__kmpWgpu.ready === true" +
            " && typeof window.__kmpWgpu.idlCall === 'function'" +
            " && typeof window.__kmpWgpu.idlCallAsync === 'function'" +
            " && window.__kmpWgpu.abiVersion() >= 4 && window.__kmpWgpu.hasWgpu() === 1)",
    ).unsafeCast<Boolean>()

    actual fun call(op: Int, args: ByteArray): ByteArray {
        if (!available()) return idlErrorResponse(idlUnavailableReason())
        return js("(function(op, a){ return window.__kmpWgpu.idlCall(op, a); })")
            .unsafeCast<(Int, ByteArray) -> ByteArray>()(op, args)
    }

    actual suspend fun callAsync(op: Int, args: ByteArray): ByteArray {
        if (!available()) return idlErrorResponse(idlUnavailableReason())
        val promise: dynamic = js("(function(op, a){ return window.__kmpWgpu.idlCallAsync(op, a); })")
            .unsafeCast<(Int, ByteArray) -> dynamic>()(op, args)
        return suspendCoroutine { cont ->
            promise.then(
                { value: dynamic -> cont.resume(value.unsafeCast<ByteArray>()) },
                { err: dynamic ->
                    val msg = js("(function(e){ return (e && e.message) ? String(e.message) : String(e); })")
                        .unsafeCast<(dynamic) -> String>()(err)
                    cont.resumeWithException(IllegalStateException("idlCallAsync rejected: $msg"))
                },
            )
        }
    }
}

internal actual fun idlUnavailableReason(): String {
    val err = js(
        "(typeof window !== 'undefined' && window.__kmpWgpu && window.__kmpWgpu.error) ? String(window.__kmpWgpu.error) : ''",
    ).unsafeCast<String>()
    return if (err.isNotEmpty()) {
        "kmp-wgpu wasm 加载失败: $err"
    } else {
        "H5 0.9 IDL wasm 运行时不可用（需 window.__kmpWgpu 就绪且提供 idlCall/idlCallAsync/idlCanvasCreate，ABI>=4）"
    }
}

private object JsEventLoopScheduler : GPUCallbackScheduler {
    override fun post(block: () -> Unit) {
        js("(function(f){ if (typeof setTimeout === 'function') setTimeout(f, 0); else f(); })")
            .unsafeCast<(() -> Unit) -> Unit>()(block)
    }
}

actual fun defaultGpuCallbackScheduler(): GPUCallbackScheduler = JsEventLoopScheduler
