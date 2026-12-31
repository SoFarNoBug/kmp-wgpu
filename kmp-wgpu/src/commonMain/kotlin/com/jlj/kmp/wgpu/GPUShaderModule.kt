package com.jlj.kmp.wgpu

class GPUShaderModule internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "shader_module") {
    /** IDL: `Promise<GPUCompilationInfo>`. */
    suspend fun getCompilationInfo(): GPUCompilationInfo {
        val ok = idlCallAsync(28) { beginDict(1); putHandleField("module", handle) }
        val msgs = (ok.list("messages") ?: emptyList()).map { mv ->
            GPUCompilationMessage(
                message = mv.str("message") ?: "",
                type = GPUCompilationMessageType.fromIdlName(mv.str("type") ?: "info") ?: GPUCompilationMessageType.INFO,
                lineNum = mv.int("lineNum") ?: 0,
                linePos = mv.int("linePos") ?: 0,
                offset = mv.int("offset") ?: 0,
                length = mv.int("length") ?: 0,
            )
        }
        return GPUCompilationInfo(msgs)
    }
}

data class GPUCompilationMessage(
    val message: String,
    val type: GPUCompilationMessageType,
    val lineNum: Long,
    val linePos: Long,
    val offset: Long,
    val length: Long,
)

class GPUCompilationInfo internal constructor(val messages: List<GPUCompilationMessage>)
