package com.jlj.kmp.wgpu.idl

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
