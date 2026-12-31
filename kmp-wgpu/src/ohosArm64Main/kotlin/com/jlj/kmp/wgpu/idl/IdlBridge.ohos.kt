@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu.idl

import kotlinx.cinterop.*
import com.jlj.kmp.wgpu.OhosWgpuPlatform
import kmp.wgpu.native.cinterop.kmp_wgpu_idl_call
import kmp.wgpu.native.cinterop.kmp_wgpu_idl_free

internal actual object IdlNativeBridge {
    actual fun available(): Boolean = OhosWgpuPlatform.isLibraryLoaded()

    actual fun call(op: Int, args: ByteArray): ByteArray {
        if (!available()) return idlErrorResponse("kmp-wgpu 0.9 native runtime unavailable on Ohos (missing libkmp_wgpu_native.so)")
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
}
