package com.jlj.kmp.wgpu

import android.os.Handler
import android.os.Looper

/** Low-level JNI holder for the 0.9 IDL runtime (library load + TLV call only). */
internal object AndroidIdlNative {
    @Volatile private var loaded = false
    @Volatile private var loadError: String? = null
    private var abi = 0
    private var hasWgpu = 0

    init {
        try {
            System.loadLibrary("kmp_wgpu_native")
            loaded = true
            abi = nativeAbiVersion()
            hasWgpu = nativeHasWgpu()
        } catch (t: Throwable) {
            loadError = t.message ?: t.toString()
        }
    }

    external fun nativeAbiVersion(): Int
    external fun nativeHasWgpu(): Int
    external fun nativeIdlCall(op: Int, args: ByteArray): ByteArray

    fun available(): Boolean = loaded && abi >= 4 && hasWgpu == 1

    fun blockedReason(): String = when {
        !loaded -> "libkmp_wgpu_native.so 未加载${loadError?.let { ": $it" } ?: ""}（重跑 kmp-wgpu-native/build-android.sh）"
        abi < 4 -> "libkmp_wgpu_native.so ABI=$abi，需要 ABI>=4（重编 0.9 原生库）"
        hasWgpu != 1 -> "libkmp_wgpu_native.so 未编入 wgpu 后端（has_wgpu=0）"
        else -> ""
    }
}

internal actual object IdlNativeBridge {
    actual fun available(): Boolean = AndroidIdlNative.available()

    actual fun call(op: Int, args: ByteArray): ByteArray {
        if (!available()) return idlErrorResponse(idlUnavailableReason())
        return try {
            AndroidIdlNative.nativeIdlCall(op, args)
        } catch (t: Throwable) {
            idlErrorResponse("native IDL call failed: ${t.message}")
        }
    }

    actual suspend fun callAsync(op: Int, args: ByteArray): ByteArray = call(op, args)
}

internal actual fun idlUnavailableReason(): String = AndroidIdlNative.blockedReason()

private object AndroidMainScheduler : GPUCallbackScheduler {
    private val mainHandler = Handler(Looper.getMainLooper())
    override fun post(block: () -> Unit) {
        if (Looper.myLooper() == Looper.getMainLooper()) block() else mainHandler.post(block)
    }
}

actual fun defaultGpuCallbackScheduler(): GPUCallbackScheduler = AndroidMainScheduler
