package com.jlj.kmp.wgpu.idl

import android.os.Handler
import android.os.Looper
import android.view.Surface
import com.jlj.kmp.wgpu.AndroidWgpuPlatform

internal actual object IdlNativeBridge {
    actual fun available(): Boolean = AndroidWgpuPlatform.isLibraryLoaded() && AndroidWgpuPlatform.abiVersion() >= 4

    actual fun call(op: Int, args: ByteArray): ByteArray {
        if (!available()) return idlErrorResponse("kmp-wgpu 0.9 native runtime unavailable on Android (need rebuilt libkmp_wgpu_native.so, ABI 4)")
        return try {
            AndroidWgpuPlatform.nativeIdlCall(op, args)
        } catch (t: Throwable) {
            idlErrorResponse("native IDL call failed: ${t.message}")
        }
    }
}

/** Create a 0.9 IDL canvas context backed by an Android [Surface] (ADR 0011). */
fun GPU.createCanvasContext(
    surface: Surface,
    width: Int,
    height: Int,
): GPUCanvasContext {
    if (!IdlNativeBridge.available()) {
        throw IdlException("createCanvasContext: kmp-wgpu 0.9 native runtime unavailable on Android (need ABI 4)")
    }
    val w = width.coerceAtLeast(1)
    val h = height.coerceAtLeast(1)
    val handle = try {
        AndroidWgpuPlatform.nativeIdlCanvasCreate(surface, w, h)
    } catch (t: Throwable) {
        throw IdlException("createCanvasContext: native call failed: ${t.message}")
    }
    if (handle == 0L) {
        throw IdlException("createCanvasContext: failed to create surface for Android Surface (${w}x$h)")
    }
    return GPUCanvasContext(handle, w, h)
}

private object AndroidMainScheduler : GPUCallbackScheduler {
    private val mainHandler = Handler(Looper.getMainLooper())
    override fun post(block: () -> Unit) {
        if (Looper.myLooper() == Looper.getMainLooper()) block() else mainHandler.post(block)
    }
}

actual fun defaultGpuCallbackScheduler(): GPUCallbackScheduler = AndroidMainScheduler
