@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu

import kotlinx.cinterop.*

import platform.Foundation.NSThread
import platform.darwin.dispatch_async
import platform.darwin.dispatch_get_main_queue
import kmp.wgpu.native.cinterop.kmp_wgpu_abi_version
import kmp.wgpu.native.cinterop.kmp_wgpu_has_wgpu
import kmp.wgpu.native.cinterop.kmp_wgpu_idl_call
import kmp.wgpu.native.cinterop.kmp_wgpu_idl_free
import kmp.wgpu.native.cinterop.kmp_wgpu_idl_canvas_create_metal

private object IosIdlNative {
    val loaded: Boolean by lazy {
        runCatching { kmp_wgpu_abi_version() >= 4u && kmp_wgpu_has_wgpu() == 1u }.getOrDefault(false)
    }
}

internal actual object IdlNativeBridge {
    actual fun available(): Boolean = IosIdlNative.loaded

    actual fun call(op: Int, args: ByteArray): ByteArray {
        if (!available()) return idlErrorResponse(idlUnavailableReason())
        return memScoped {
            val outLen = alloc<UIntVar>()
            val ptr = if (args.isEmpty()) {
                kmp_wgpu_idl_call(op.toUInt(), null, 0u, outLen.ptr)
            } else {
                args.usePinned { pinned ->
                    kmp_wgpu_idl_call(op.toUInt(), pinned.addressOf(0).reinterpret(), args.size.toUInt(), outLen.ptr)
                }
            }
            if (ptr == null) return@memScoped idlErrorResponse("native IDL call returned null")
            val len = outLen.value
            val bytes = ptr.reinterpret<ByteVar>().readBytes(len.toInt())
            kmp_wgpu_idl_free(ptr, len)
            bytes
        }
    }

    actual suspend fun callAsync(op: Int, args: ByteArray): ByteArray = call(op, args)
}

internal actual fun idlUnavailableReason(): String =
    if (IosIdlNative.loaded) "" else "KmpWgpuNative.xcframework 缺失或 ABI<4 / has_wgpu=0（重跑 kmp-wgpu-native/build-ios.sh）"

private object IosMainScheduler : GPUCallbackScheduler {
    override fun post(block: () -> Unit) {
        if (NSThread.isMainThread) block() else dispatch_async(dispatch_get_main_queue()) { block() }
    }
}

actual fun defaultGpuCallbackScheduler(): GPUCallbackScheduler = IosMainScheduler

/**
 * Low-level bridge used by `kmp-wgpu-surface` `IosSurfaces.createCanvasContext`.
 * Application code must not call this directly.
 */
fun nativeCanvasFromMetalLayer(metalLayer: COpaquePointer?, width: Int, height: Int): Long {
    if (!IdlNativeBridge.available() || metalLayer == null) return 0L
    return runCatching {
        kmp_wgpu_idl_canvas_create_metal(metalLayer, width.coerceAtLeast(1).toUInt(), height.coerceAtLeast(1).toUInt()).toLong()
    }.getOrDefault(0L)
}
