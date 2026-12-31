package com.jlj.kmp.wgpu.idl

internal actual object IdlNativeBridge {
    actual fun available(): Boolean = false

    actual fun call(op: Int, args: ByteArray): ByteArray =
        idlErrorResponse("kmp-wgpu 0.9 IDL runtime is not available on H5 in this build")
}
