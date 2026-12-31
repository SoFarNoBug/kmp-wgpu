package com.jlj.kmp.wgpu

/** Platform transport for the 0.9 generic IDL TLV runtime (ADR 0011). */
internal expect object IdlNativeBridge {
    fun available(): Boolean
    fun call(op: Int, args: ByteArray): ByteArray
    /** Async transport for WebGPU Promise operations (H5 awaits a JS Promise; native equals [call]). */
    suspend fun callAsync(op: Int, args: ByteArray): ByteArray
}

/** Human-readable reason why the native/wasm runtime is unavailable on this platform. */
internal expect fun idlUnavailableReason(): String

internal fun idlErrorResponse(message: String): ByteArray {
    val w = IdlBinary.Writer()
    w.beginDict(1)
    w.field("err")
    w.strValue(message)
    return w.toByteArray()
}

/** Decoded TLV tree used for native responses. */
internal sealed class IdlVal {
    object Null : IdlVal()
    data class BoolV(val v: Boolean) : IdlVal()
    data class IntV(val v: Long) : IdlVal()
    data class FloatV(val v: Double) : IdlVal()
    data class StrV(val v: String) : IdlVal()
    data class ListV(val items: List<IdlVal>) : IdlVal()
    data class DictV(val entries: Map<String, IdlVal>) : IdlVal()
    data class HandleV(val v: Long) : IdlVal()
    data class BytesV(val v: ByteArray) : IdlVal()

    fun field(name: String): IdlVal? {
        val d = this as? DictV ?: return null
        val v = d.entries[name] ?: return null
        return if (v is Null) null else v
    }

    fun str(name: String): String? = (field(name) as? StrV)?.v
    fun int(name: String): Long? = when (val v = field(name)) {
        is IntV -> v.v
        is FloatV -> v.v.toLong()
        else -> null
    }
    fun double(name: String): Double? = when (val v = field(name)) {
        is FloatV -> v.v
        is IntV -> v.v.toDouble()
        else -> null
    }
    fun bool(name: String): Boolean? = (field(name) as? BoolV)?.v
    fun handle(name: String): Long? = (field(name) as? HandleV)?.v
    fun bytes(name: String): ByteArray? = (field(name) as? BytesV)?.v
    fun list(name: String): List<IdlVal>? = (field(name) as? ListV)?.items
    fun handles(): List<Long> = when (this) {
        is ListV -> items.mapNotNull { (it as? HandleV)?.v }
        is HandleV -> listOf(v)
        else -> emptyList()
    }

    fun asString(): String = (this as? StrV)?.v ?: error("expected string")
    fun asInt(): Long = when (this) {
        is IntV -> v
        is FloatV -> v.toLong()
        else -> error("expected number")
    }
}

internal object IdlVals {
    fun parse(data: ByteArray): IdlVal {
        val r = IdlBinary.Reader(data)
        val v = readVal(r)
        if (r.pos != data.size) throw GpuException("trailing bytes in native response")
        return v
    }

    private fun readVal(r: IdlBinary.Reader): IdlVal {
        return when (val tag = r.u8()) {
            0 -> IdlVal.Null
            1 -> IdlVal.BoolV(r.u8() != 0)
            2 -> IdlVal.IntV(r.i64())
            3 -> IdlVal.FloatV(Double.fromBits(r.i64()))
            4 -> IdlVal.StrV(r.rawString())
            5 -> {
                val n = r.u32()
                IdlVal.ListV(List(n) { readVal(r) })
            }
            6 -> {
                val n = r.u32()
                val m = LinkedHashMap<String, IdlVal>(n)
                repeat(n) {
                    val k = r.rawString()
                    m[k] = readVal(r)
                }
                IdlVal.DictV(m)
            }
            7 -> IdlVal.HandleV(r.i64())
            8 -> IdlVal.BytesV(r.bytesValue())
            else -> throw GpuException("unknown TLV tag $tag")
        }
    }
}

internal fun idlRaw(op: Int, build: IdlBinary.Writer.() -> Unit): IdlVal {
    if (!IdlNativeBridge.available()) {
        throw GpuException("${opDisplayName(op)} 失败: 原生运行时不可用（${idlUnavailableReason()}）")
    }
    val w = IdlBinary.Writer()
    w.build()
    val raw = IdlNativeBridge.call(op, w.toByteArray())
    return parseResponse(op, raw)
}

internal suspend fun idlRawAsync(op: Int, build: IdlBinary.Writer.() -> Unit): IdlVal {
    if (!IdlNativeBridge.available()) {
        throw GpuException("${opDisplayName(op)} 失败: 原生运行时不可用（${idlUnavailableReason()}）")
    }
    val w = IdlBinary.Writer()
    w.build()
    val raw = IdlNativeBridge.callAsync(op, w.toByteArray())
    return parseResponse(op, raw)
}

private fun parseResponse(op: Int, raw: ByteArray): IdlVal {
    val resp = IdlVals.parse(raw)
    val err = resp.str("err")
    if (err != null) throw GpuException(formatOpError(op, err))
    return resp.field("ok") ?: IdlVal.Null
}

internal fun idlCall(op: Int, build: IdlBinary.Writer.() -> Unit): IdlVal {
    val out = idlRaw(op, build)
    IdlEventPump.pump()
    return out
}

internal suspend fun idlCallAsync(op: Int, build: IdlBinary.Writer.() -> Unit): IdlVal {
    val out = idlRawAsync(op, build)
    IdlEventPump.pump()
    return out
}

/** Operation name + fix hint used in [GpuException] messages (Q5: operation + object/field + how to fix). */
private fun opDisplayName(op: Int): String = OP_HINTS[op]?.first ?: "WebGPU 操作 op#$op"

internal fun formatOpError(op: Int, nativeMessage: String): String {
    val hint = OP_HINTS[op]
    return if (hint == null) {
        "WebGPU 操作 op#$op 失败: $nativeMessage（检查参数与对象状态；字段级校验错误可先用 pushErrorScope 捕获）"
    } else {
        "${hint.first} 失败: $nativeMessage（${hint.second}）"
    }
}

private val OP_HINTS: Map<Int, Pair<String, String>> = mapOf(
    1 to ("GPU.requestAdapter" to "检查 options 与设备后端是否可用；无适配器时返回 null"),
    2 to ("GPUAdapter.requestDevice" to "检查 requiredFeatures/requiredLimits 是否为适配器支持；先用 adapter.features / adapter.limits 核对"),
    3 to ("GPUDevice.destroy" to "检查 device 句柄是否已销毁"),
    4 to ("GPUDevice.deviceCaps" to "检查 device 句柄是否有效"),
    10 to ("GPUDevice.createBuffer" to "检查 size>0、usage 非 0 且合法、size 不超 maxBufferSize"),
    11 to ("GPUBuffer.destroy" to "检查 buffer 句柄是否有效"),
    12 to ("GPUBuffer.mapAsync" to "buffer 需含 MAP_READ/MAP_WRITE usage、未被 destroy、且当前未处于已映射状态"),
    13 to ("GPUBuffer.unmap" to "检查 buffer 句柄是否有效"),
    20 to ("GPUDevice.createTexture" to "检查 size>=1、mipLevelCount>=1、format/usage 组合合法"),
    21 to ("GPUTexture.destroy" to "检查 texture 句柄是否有效"),
    22 to ("GPUTexture.createView" to "检查 view 的 mip/array 范围不超出 texture 描述符"),
    23 to ("GPUTextureView.destroy" to "检查 view 句柄是否有效"),
    24 to ("GPUDevice.createSampler" to "检查 sampler 描述符取值合法"),
    26 to ("GPUDevice.createShaderModule" to "检查 WGSL 语法与入口点"),
    28 to ("GPUShaderModule.getCompilationInfo" to "检查 module 句柄是否有效"),
    30 to ("GPUDevice.createBindGroupLayout" to "检查 entry 的 binding 唯一且 visibility/布局类型合法"),
    32 to ("GPUDevice.createPipelineLayout" to "检查 bindGroupLayouts 非空且句柄有效"),
    34 to ("GPUDevice.createBindGroup" to "检查 entries 与 layout 的 binding/资源类型匹配"),
    36 to ("GPUDevice.createComputePipeline" to "检查 layout/模块/入口点，并确认 WGSL 编译无错"),
    38 to ("GPUDevice.createRenderPipeline" to "检查 layout、vertex/fragment 入口点与目标格式是否匹配"),
    40 to ("GPUDevice.createQuerySet" to "检查 type/count（count>0）"),
    42 to ("GPUDevice.importExternalTexture" to "该后端未实现外部纹理导入；此为诚实失败"),
    44 to ("GPUPipeline.getBindGroupLayout" to "检查 index 在管线布局范围内"),
    50 to ("GPUDevice.pushErrorScope" to "检查 filter 为 validation/out-of-memory/internal"),
    51 to ("GPUDevice.popErrorScope" to "检查是否已有成对的 pushErrorScope"),
    52 to ("GPUDevice.lost" to "检查 device 句柄是否有效"),
    60 to ("GPUQueue.writeBuffer" to "检查 buffer 含 COPY_DST、bufferOffset+dataSize 不越界、size 为 4 的倍数"),
    61 to ("GPUQueue.writeTexture" to "检查 texture 含 COPY_DST、bytesPerRow 对齐且数据长度足够"),
    62 to ("GPUQueue.submit" to "检查 commandBuffers 非空且句柄来自 finish() 且有对应 device"),
    63 to ("GPUQueue.onSubmittedWorkDone" to "检查 device 句柄是否有效"),
    70 to ("GPUDevice.createCommandEncoder" to "检查 device 句柄是否有效"),
    71 to ("GPUCommandEncoder.finish" to "检查没有未 end() 的 pass，且 encode 操作顺序合法"),
    72 to ("GPUCommandEncoder.beginComputePass" to "检查没有未 end() 的 pass"),
    73 to ("GPUCommandEncoder.beginRenderPass" to "检查 colorAttachments 非空、view 句柄有效、loadOp/storeOp 合法"),
    74 to ("GPUCommandEncoder.copyBufferToBuffer" to "检查源/目标 buffer 含 COPY_SRC/COPY_DST、偏移与 size 对齐且不越界"),
    75 to ("GPUCommandEncoder.copyBufferToTexture" to "检查 bytesPerRow 对齐、目标 texture 含 COPY_DST"),
    76 to ("GPUCommandEncoder.copyTextureToBuffer" to "检查 bytesPerRow 对齐、源 texture 含 COPY_SRC"),
    77 to ("GPUCommandEncoder.copyTextureToTexture" to "检查源/目标 texture usage 与 copySize 范围"),
    78 to ("GPUCommandEncoder.clearBuffer" to "检查 buffer 含 COPY_DST、offset 与 size 为 4 的倍数"),
    79 to ("GPUCommandEncoder.resolveQuerySet" to "检查 querySet 类型与 destination buffer usage"),
    80 to ("pass.setPipeline" to "检查已进入对应 pass，且 pipeline 类型（compute/render）匹配"),
    81 to ("pass.setBindGroup" to "检查 index 小于 maxBindGroups、bindGroup 与管线布局匹配"),
    82 to ("GPUComputePassEncoder.dispatchWorkgroups" to "检查管道已 setPipeline/setBindGroup，且计数 > 0"),
    84 to ("pass.end" to "检查当前确实有打开的 pass"),
    90 to ("GPUDevice.createRenderBundleEncoder" to "检查 colorFormats 与管线目标一致"),
    91 to ("GPURenderBundleEncoder.finish" to "检查 bundle encoder 参数与命令合法"),
    100 to ("GPURenderPassEncoder.setViewport" to "检查宽高 > 0 且在附件范围内"),
    101 to ("GPURenderPassEncoder.setScissorRect" to "检查矩形在附件范围内"),
    102 to ("GPURenderPassEncoder.setVertexBuffer" to "检查 slot 有对应 vertex buffer layout、buffer 含 VERTEX usage"),
    103 to ("GPURenderPassEncoder.setIndexBuffer" to "检查 buffer 含 INDEX usage、indexFormat 合法"),
    104 to ("GPURenderPassEncoder.draw" to "检查已 setPipeline、vertexCount>0、顶点缓冲/绑定组齐全"),
    105 to ("GPURenderPassEncoder.drawIndexed" to "检查已 setPipeline/setIndexBuffer、indexCount>0"),
    200 to ("GPUCanvasContext.configure" to "检查 canvas 已创建、device 有效、format/usage 与设备匹配"),
    201 to ("GPUCanvasContext.unconfigure" to "检查 canvas 已配置"),
    203 to ("GPUCanvasContext.getCurrentTexture" to "先 configure 再获取当前纹理，每帧 present 前使用"),
    204 to ("GPUCanvasContext.present" to "先 getCurrentTexture 并提交绘制，再 present"),
    300 to ("GPUCommandEncoder.batch" to "检查该帧录制的命令参数；错误消息含失败命令序号"),
)

internal object IdlEventPump {
    private val devices = mutableListOf<GPUDevice>()
    private var pumping = false
    private var depth = 0

    fun register(d: GPUDevice) {
        if (devices.none { it.deviceHandle == d.deviceHandle }) devices.add(d)
    }

    fun pump() {
        if (pumping || depth > 1) return
        pumping = true
        depth++
        try {
            for (d in devices.toList()) d.dispatchEvents()
        } catch (_: Throwable) {
            // Never let event pumping break the caller's GPU operation.
        } finally {
            depth--
            pumping = false
        }
    }
}

/** Scheduler used to deliver device event callbacks (default: platform main thread). */
interface GPUCallbackScheduler {
    fun post(block: () -> Unit)
}

/** Platform default scheduler: dispatches onto the UI thread / event loop. */
expect fun defaultGpuCallbackScheduler(): GPUCallbackScheduler

/** Feature set with typed enum constants and standard string-name queries (ADR 0011). */
class FeatureSet(private val names: Set<String>) : Set<Feature> {
    override val size: Int get() = names.size
    override fun iterator(): Iterator<Feature> = names.mapNotNull { Feature.fromIdlName(it) }.iterator()
    override fun contains(element: Feature): Boolean = names.contains(element.idlName)
    operator fun contains(idlName: String): Boolean = names.contains(idlName)
    fun asStrings(): Set<String> = names
    override fun containsAll(elements: Collection<Feature>): Boolean = elements.all { it.idlName in names }
    override fun isEmpty(): Boolean = names.isEmpty()
    override fun toString(): String = names.sorted().joinToString(prefix = "[", postfix = "]")
}

class GPUSupportedLimits internal constructor(private val values: Map<String, Long>) {
    private fun get(name: String): Long = values[name] ?: 0L
    val maxTextureDimension1D: Long get() = get("maxTextureDimension1D")
    val maxTextureDimension2D: Long get() = get("maxTextureDimension2D")
    val maxTextureDimension3D: Long get() = get("maxTextureDimension3D")
    val maxTextureArrayLayers: Long get() = get("maxTextureArrayLayers")
    val maxBindGroups: Long get() = get("maxBindGroups")
    val maxBindGroupsPlusVertexBuffers: Long get() = get("maxBindGroupsPlusVertexBuffers")
    val maxImmediateSize: Long get() = get("maxImmediateSize")
    val maxBindingsPerBindGroup: Long get() = get("maxBindingsPerBindGroup")
    val maxDynamicUniformBuffersPerPipelineLayout: Long get() = get("maxDynamicUniformBuffersPerPipelineLayout")
    val maxDynamicStorageBuffersPerPipelineLayout: Long get() = get("maxDynamicStorageBuffersPerPipelineLayout")
    val maxSampledTexturesPerShaderStage: Long get() = get("maxSampledTexturesPerShaderStage")
    val maxSamplersPerShaderStage: Long get() = get("maxSamplersPerShaderStage")
    val maxStorageBuffersPerShaderStage: Long get() = get("maxStorageBuffersPerShaderStage")
    val maxStorageTexturesPerShaderStage: Long get() = get("maxStorageTexturesPerShaderStage")
    val maxUniformBuffersPerShaderStage: Long get() = get("maxUniformBuffersPerShaderStage")
    val maxUniformBufferBindingSize: Long get() = get("maxUniformBufferBindingSize")
    val maxStorageBufferBindingSize: Long get() = get("maxStorageBufferBindingSize")
    val maxVertexBuffers: Long get() = get("maxVertexBuffers")
    val maxBufferSize: Long get() = get("maxBufferSize")
    val maxVertexAttributes: Long get() = get("maxVertexAttributes")
    val maxVertexBufferArrayStride: Long get() = get("maxVertexBufferArrayStride")
    val maxInterStageShaderVariables: Long get() = get("maxInterStageShaderVariables")
    val maxColorAttachments: Long get() = get("maxColorAttachments")
    val maxColorAttachmentBytesPerSample: Long get() = get("maxColorAttachmentBytesPerSample")
    val maxComputeWorkgroupStorageSize: Long get() = get("maxComputeWorkgroupStorageSize")
    val maxComputeInvocationsPerWorkgroup: Long get() = get("maxComputeInvocationsPerWorkgroup")
    val maxComputeWorkgroupSizeX: Long get() = get("maxComputeWorkgroupSizeX")
    val maxComputeWorkgroupSizeY: Long get() = get("maxComputeWorkgroupSizeY")
    val maxComputeWorkgroupSizeZ: Long get() = get("maxComputeWorkgroupSizeZ")
    val maxComputeWorkgroupsPerDimension: Long get() = get("maxComputeWorkgroupsPerDimension")
    val minUniformBufferOffsetAlignment: Long get() = get("minUniformBufferOffsetAlignment")
    val minStorageBufferOffsetAlignment: Long get() = get("minStorageBufferOffsetAlignment")
    val maxStorageBuffersInVertexStage: Long get() = get("maxStorageBuffersInVertexStage")
    val maxStorageBuffersInFragmentStage: Long get() = get("maxStorageBuffersInFragmentStage")
    val maxStorageTexturesInVertexStage: Long get() = get("maxStorageTexturesInVertexStage")
    val maxStorageTexturesInFragmentStage: Long get() = get("maxStorageTexturesInFragmentStage")
}

class GPUAdapterInfo internal constructor(
    val vendor: String,
    val architecture: String,
    val device: String,
    val description: String,
    val subgroupMinSize: Int = 0,
    val subgroupMaxSize: Int = 0,
    val backend: String = "",
    val isFallbackAdapter: Boolean = false,
    val backendId: String = "",
)

/** Command recorder used by [GPUCommandEncoder]: all encoder/pass commands flush in one OP_BATCH call. */
internal class IdlCommands {
    private val ops = ArrayList<Pair<Int, ByteArray>>()

    fun record(op: Int, build: IdlBinary.Writer.() -> Unit) {
        val w = IdlBinary.Writer()
        w.build()
        ops.add(op to w.toByteArray())
    }

    fun flush() {
        if (ops.isEmpty()) return
        val batch = ops.toList()
        ops.clear()
        idlCall(300) {
            beginDict(1)
            field("cmds")
            beginList(batch.size)
            for ((op, args) in batch) {
                beginDict(2)
                field("op")
                i64Value(op.toLong())
                field("args")
                bytesValue(args)
            }
        }
    }
}
