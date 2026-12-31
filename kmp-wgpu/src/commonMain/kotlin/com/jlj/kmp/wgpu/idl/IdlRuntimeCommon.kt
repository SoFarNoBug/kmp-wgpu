package com.jlj.kmp.wgpu.idl

/** Platform transport for the 0.9 generic IDL TLV runtime (ADR 0011). */
internal expect object IdlNativeBridge {
    fun available(): Boolean
    fun call(op: Int, args: ByteArray): ByteArray
}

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

internal class IdlException(message: String) : IllegalStateException(message)

internal object IdlVals {
    fun parse(data: ByteArray): IdlVal {
        val r = IdlBinary.Reader(data)
        val v = readVal(r)
        if (r.pos != data.size) throw IdlException("trailing bytes in native response")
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
            else -> throw IdlException("unknown TLV tag $tag")
        }
    }
}

internal fun idlRaw(op: Int, build: IdlBinary.Writer.() -> Unit): IdlVal {
    if (!IdlNativeBridge.available()) {
        throw IdlException("kmp-wgpu 0.9 native runtime unavailable (rebuild native artifacts / run build-*.sh)")
    }
    val w = IdlBinary.Writer()
    w.build()
    val raw = IdlNativeBridge.call(op, w.toByteArray())
    val resp = IdlVals.parse(raw)
    val err = resp.str("err")
    if (err != null) throw IdlException(err)
    return resp.field("ok") ?: IdlVal.Null
}

internal fun idlCall(op: Int, build: IdlBinary.Writer.() -> Unit): IdlVal {
    val out = idlRaw(op, build)
    IdlEventPump.pump()
    return out
}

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

/** Scheduler used to deliver `*Async(onDone)` callbacks (ADR 0011: default main thread). */
interface GPUCallbackScheduler {
    fun post(block: () -> Unit)
}

/** Platform default scheduler: dispatches onto the UI thread / event loop. */
expect fun defaultGpuCallbackScheduler(): GPUCallbackScheduler

/** Helper to run an async method into a Result callback, delivered via [scheduler]. */
internal inline fun <T> idlAsyncResult(
    scheduler: GPUCallbackScheduler? = null,
    crossinline onDone: (Result<T>) -> Unit,
    block: () -> T,
) {
    val result = try {
        Result.success(block())
    } catch (t: Throwable) {
        Result.failure(t)
    }
    val target = scheduler ?: defaultGpuCallbackScheduler()
    target.post { onDone(result) }
}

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
