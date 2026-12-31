package com.jlj.kmp.wgpu

/** Base for native GPU objects surfaced by the 0.9 IDL runtime. */
abstract class IdlObject internal constructor(
    final override val handle: Long,
    override val idlKind: String,
    labelValue: String = "",
) : IdlNativeHandle {
    private val _label: String = labelValue
    open val label: String get() = _label
}

class WGSLLanguageFeatures(private val items: Set<String> = emptySet()) : Set<String> by items

internal fun IdlBinary.Writer.putHandleField(name: String, handle: Long) {
    field(name)
    handleValue(handle)
}

object GPU {
    /**
     * IDL: `Promise<GPUAdapter?>`. Returns null when no adapter is available.
     *
     * Typical flow:
     * ```kotlin
     * val adapter = GPU.requestAdapter() ?: error("no GPU adapter")
     * val device = adapter.requestDevice()
     * ```
     */
    suspend fun requestAdapter(options: GPURequestAdapterOptions = GPURequestAdapterOptions()): GPUAdapter? {
        val ok = idlCallAsync(1) {
            writeGPURequestAdapterOptions(options)
        }
        val handle = ok.handle("adapter") ?: return null
        val features = FeatureSet((ok.list("features") ?: emptyList()).mapNotNull { (it as? IdlVal.StrV)?.v }.toSet())
        val limits = parseLimits(ok.field("limits"))
        val info = parseAdapterInfo(ok.field("info"))
        return GPUAdapter(handle, features, limits, info)
    }

    fun getPreferredCanvasFormat(): GPUTextureFormat = GPUTextureFormat.BGRA8UNORM

    val wgslLanguageFeatures: WGSLLanguageFeatures = WGSLLanguageFeatures()
}

internal fun parseAdapterInfo(infoVal: IdlVal?): GPUAdapterInfo = GPUAdapterInfo(
    vendor = infoVal?.str("vendor") ?: "",
    architecture = infoVal?.str("architecture") ?: "",
    device = infoVal?.str("device") ?: "",
    description = infoVal?.str("description") ?: "",
    subgroupMinSize = infoVal?.int("subgroupMinSize")?.toInt() ?: 0,
    subgroupMaxSize = infoVal?.int("subgroupMaxSize")?.toInt() ?: 0,
    backend = infoVal?.str("backend") ?: "",
    isFallbackAdapter = infoVal?.bool("isFallbackAdapter") ?: false,
    backendId = infoVal?.str("backendId") ?: "",
)

internal fun parseLimits(v: IdlVal?): GPUSupportedLimits {
    val map = HashMap<String, Long>()
    if (v is IdlVal.DictV) {
        for ((k, vl) in v.entries) {
            map[k] = when (vl) {
                is IdlVal.IntV -> vl.v
                is IdlVal.FloatV -> vl.v.toLong()
                else -> 0L
            }
        }
    }
    return GPUSupportedLimits(map)
}

class GPUAdapter internal constructor(
    internal val adapterHandle: Long,
    val features: FeatureSet,
    val limits: GPUSupportedLimits,
    val info: GPUAdapterInfo,
) {
    /** IDL: `Promise<GPUDevice>`. */
    suspend fun requestDevice(descriptor: GPUDeviceDescriptor = GPUDeviceDescriptor()): GPUDevice {
        val ok = idlCallAsync(2) {
            beginDict(5)
            putHandleField("adapter", adapterHandle)
            field("label")
            strValue(descriptor.label)
            field("requiredFeatures")
            beginList(descriptor.requiredFeatures.size)
            for (f in descriptor.requiredFeatures) strValue(f.idlName)
            field("requiredLimits")
            beginDict(descriptor.requiredLimits.size)
            for ((k, vl) in descriptor.requiredLimits) {
                field(k)
                if (vl != null) i64Value(vl) else nullValue()
            }
            field("defaultQueue")
            writeGPUQueueDescriptor(descriptor.defaultQueue)
        }
        val devHandle = ok.handle("device")
            ?: throw GpuException("requestDevice 失败: 响应缺少 device 句柄（检查 requiredFeatures/requiredLimits 是否为适配器支持）")
        val caps = ok.field("caps")
        val devFeatures = FeatureSet((caps?.list("features") ?: emptyList()).mapNotNull { (it as? IdlVal.StrV)?.v }.toSet())
        val devLimits = parseLimits(caps?.field("limits"))
        val info = parseAdapterInfo(caps?.field("info"))
        val timestampPeriodNs = caps?.double("timestampPeriodNs") ?: ok.double("timestampPeriodNs") ?: 0.0
        return GPUDevice(devHandle, devFeatures, devLimits, info, timestampPeriodNs)
    }
}
