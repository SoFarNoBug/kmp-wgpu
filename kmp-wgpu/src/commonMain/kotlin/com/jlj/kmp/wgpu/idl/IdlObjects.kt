package com.jlj.kmp.wgpu.idl

/** Base for native GPU objects exposed through the 0.9 IDL runtime. */
abstract class IdlObject internal constructor(
    final override val handle: Long,
    override val idlKind: String,
    labelValue: String = "",
) : IdlNativeHandle {
    private val _label: String = labelValue
    open val label: String get() = _label
}

class WGSLLanguageFeatures(private val items: Set<String> = emptySet()) : Set<String> by items

private fun IdlBinary.Writer.putHandleField(name: String, handle: Long) {
    field(name)
    handleValue(handle)
}

object GPU {
    /** IDL: Promise<GPUAdapter?>. Synchronous bridge; also available as *Async. */
    suspend fun requestAdapter(options: GPURequestAdapterOptions = GPURequestAdapterOptions()): GPUAdapter =
        requestAdapterBlocking(options)

    /** Synchronous convenience for native callers. */
    fun requestAdapterSync(options: GPURequestAdapterOptions = GPURequestAdapterOptions()): GPUAdapter =
        requestAdapterBlocking(options)

    fun requestAdapterAsync(
        options: GPURequestAdapterOptions = GPURequestAdapterOptions(),
        onDone: (Result<GPUAdapter>) -> Unit,
    ) = idlAsyncResult(null, onDone) { requestAdapterBlocking(options) }

    private fun requestAdapterBlocking(options: GPURequestAdapterOptions): GPUAdapter {
        val ok = idlCall(1) {
            writeGPURequestAdapterOptions(options)
        }
        val handle = ok.handle("adapter") ?: throw IdlException("requestAdapter: missing adapter handle")
        val features = FeatureSet((ok.list("features") ?: emptyList()).mapNotNull { (it as? IdlVal.StrV)?.v }.toSet())
        val limits = parseLimits(ok.field("limits"))
        val infoVal = ok.field("info")
        val info = GPUAdapterInfo(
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
        return GPUAdapter(handle, features, limits, info)
    }

    fun getPreferredCanvasFormat(): GPUTextureFormat = GPUTextureFormat.BGRA8UNORM

    val wgslLanguageFeatures: WGSLLanguageFeatures = WGSLLanguageFeatures()
}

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
    fun requestDeviceAsync(
        descriptor: GPUDeviceDescriptor = GPUDeviceDescriptor(),
        scheduler: GPUCallbackScheduler = defaultGpuCallbackScheduler(),
        onDone: (Result<GPUDevice>) -> Unit,
    ) = idlAsyncResult(scheduler, onDone) { requestDeviceBlocking(descriptor, scheduler) }

    suspend fun requestDevice(
        descriptor: GPUDeviceDescriptor = GPUDeviceDescriptor(),
        scheduler: GPUCallbackScheduler = defaultGpuCallbackScheduler(),
    ): GPUDevice = requestDeviceBlocking(descriptor, scheduler)

    /** Synchronous convenience for native callers. */
    fun requestDeviceSync(
        descriptor: GPUDeviceDescriptor = GPUDeviceDescriptor(),
        scheduler: GPUCallbackScheduler = defaultGpuCallbackScheduler(),
    ): GPUDevice = requestDeviceBlocking(descriptor, scheduler)

    private fun requestDeviceBlocking(
        descriptor: GPUDeviceDescriptor,
        scheduler: GPUCallbackScheduler,
    ): GPUDevice {
        val ok = idlCall(2) {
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
        val devHandle = ok.handle("device") ?: throw IdlException("requestDevice: missing device handle")
        val caps = ok.field("caps")
        val devFeatures = FeatureSet((caps?.list("features") ?: emptyList()).mapNotNull { (it as? IdlVal.StrV)?.v }.toSet())
        val devLimits = parseLimits(caps?.field("limits"))
        val infoVal = caps?.field("info")
        val info = GPUAdapterInfo(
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
        return GPUDevice(devHandle, devFeatures, devLimits, info, scheduler)
    }
}

class GPUDevice internal constructor(
    internal val deviceHandle: Long,
    val features: FeatureSet,
    val limits: GPUSupportedLimits,
    val adapterInfo: GPUAdapterInfo,
    val scheduler: GPUCallbackScheduler = defaultGpuCallbackScheduler(),
) : IdlObject(deviceHandle, "device") {
    val queue: GPUQueue = GPUQueue(this)

    fun destroy() {
        idlCall(3) { beginDict(1); putHandleField("device", deviceHandle) }
    }

    fun createBuffer(descriptor: GPUBufferDescriptor): GPUBuffer {
        val ok = idlCall(10) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUBufferDescriptor(descriptor)
        }
        val h = ok.handle("buffer") ?: throw IdlException("createBuffer: missing handle")
        return GPUBuffer(this, h, descriptor.size, descriptor.usage)
    }

    fun createTexture(descriptor: GPUTextureDescriptor): GPUTexture {
        val ok = idlCall(20) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUTextureDescriptor(descriptor)
        }
        val h = ok.handle("texture") ?: throw IdlException("createTexture: missing handle")
        return GPUTexture(this, h, descriptor)
    }

    fun createSampler(descriptor: GPUSamplerDescriptor = GPUSamplerDescriptor()): GPUSampler {
        val ok = idlCall(24) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUSamplerDescriptor(descriptor)
        }
        val h = ok.handle("sampler") ?: throw IdlException("createSampler: missing handle")
        return GPUSampler(this, h)
    }

    fun importExternalTexture(descriptor: GPUExternalTextureDescriptor): GPUExternalTexture {
        val ok = idlCall(42) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUExternalTextureDescriptor(descriptor)
        }
        val h = ok.handle("externalTexture") ?: throw IdlException("importExternalTexture: missing handle")
        return GPUExternalTexture(this, h)
    }

    fun createBindGroupLayout(descriptor: GPUBindGroupLayoutDescriptor): GPUBindGroupLayout {
        val ok = idlCall(30) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUBindGroupLayoutDescriptor(descriptor)
        }
        val h = ok.handle("layout") ?: throw IdlException("createBindGroupLayout: missing handle")
        return GPUBindGroupLayout(this, h)
    }

    fun createPipelineLayout(descriptor: GPUPipelineLayoutDescriptor): GPUPipelineLayout {
        val ok = idlCall(32) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUPipelineLayoutDescriptor(descriptor)
        }
        val h = ok.handle("layout") ?: throw IdlException("createPipelineLayout: missing handle")
        return GPUPipelineLayout(this, h)
    }

    fun createBindGroup(descriptor: GPUBindGroupDescriptor): GPUBindGroup {
        val ok = idlCall(34) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUBindGroupDescriptor(descriptor)
        }
        val h = ok.handle("bindGroup") ?: throw IdlException("createBindGroup: missing handle")
        return GPUBindGroup(this, h)
    }

    fun createShaderModule(descriptor: GPUShaderModuleDescriptor): GPUShaderModule {
        val ok = idlCall(26) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUShaderModuleDescriptor(descriptor)
        }
        val h = ok.handle("module") ?: throw IdlException("createShaderModule: missing handle")
        return GPUShaderModule(this, h)
    }

    fun createComputePipeline(descriptor: GPUComputePipelineDescriptor): GPUComputePipeline {
        val ok = idlCall(36) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUComputePipelineDescriptor(descriptor)
        }
        val h = ok.handle("pipeline") ?: throw IdlException("createComputePipeline: missing handle")
        return GPUComputePipeline(this, h)
    }

    fun createRenderPipeline(descriptor: GPURenderPipelineDescriptor): GPURenderPipeline {
        val ok = idlCall(38) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPURenderPipelineDescriptor(descriptor)
        }
        val h = ok.handle("pipeline") ?: throw IdlException("createRenderPipeline: missing handle")
        return GPURenderPipeline(this, h)
    }

    suspend fun createComputePipelineAsync(descriptor: GPUComputePipelineDescriptor): GPUComputePipeline =
        createComputePipeline(descriptor)

    fun createComputePipelineAsync(
        descriptor: GPUComputePipelineDescriptor,
        onDone: (Result<GPUComputePipeline>) -> Unit,
    ) = idlAsyncResult(this.scheduler, onDone) { createComputePipeline(descriptor) }

    suspend fun createRenderPipelineAsync(descriptor: GPURenderPipelineDescriptor): GPURenderPipeline =
        createRenderPipeline(descriptor)

    fun createRenderPipelineAsync(
        descriptor: GPURenderPipelineDescriptor,
        onDone: (Result<GPURenderPipeline>) -> Unit,
    ) = idlAsyncResult(this.scheduler, onDone) { createRenderPipeline(descriptor) }

    fun createCommandEncoder(descriptor: GPUCommandEncoderDescriptor = GPUCommandEncoderDescriptor()): GPUCommandEncoder {
        val ok = idlCall(70) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUCommandEncoderDescriptor(descriptor)
        }
        val h = ok.handle("encoder") ?: throw IdlException("createCommandEncoder: missing handle")
        return GPUCommandEncoder(this, h)
    }

    fun createRenderBundleEncoder(descriptor: GPURenderBundleEncoderDescriptor): GPURenderBundleEncoder {
        val ok = idlCall(90) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPURenderBundleEncoderDescriptor(descriptor)
        }
        val h = ok.handle("encoder") ?: throw IdlException("createRenderBundleEncoder: missing handle")
        return GPURenderBundleEncoder(this, h)
    }

    fun createQuerySet(descriptor: GPUQuerySetDescriptor): GPUQuerySet {
        val ok = idlCall(40) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUQuerySetDescriptor(descriptor)
        }
        val h = ok.handle("querySet") ?: throw IdlException("createQuerySet: missing handle")
        return GPUQuerySet(this, h, descriptor.type, descriptor.count)
    }

    fun pushErrorScope(filter: GPUErrorFilter) {
        idlCall(50) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("filter")
            strValue(filter.idlName)
        }
    }

    private fun popErrorScopeBlocking(): GPUError? {
        val ok = idlCall(51) {
            beginDict(1)
            putHandleField("device", deviceHandle)
        }
        val e = ok.field("error") ?: return null
        val msg = e.str("message") ?: ""
        return when (e.str("type")) {
            "out-of-memory" -> GPUOutOfMemoryError(msg)
            "internal" -> GPUInternalError(msg)
            else -> GPUValidationError(msg)
        }
    }

    suspend fun popErrorScope(): GPUError? = popErrorScopeBlocking()

    /** Synchronous convenience for native callers. */
    fun popErrorScopeSync(): GPUError? = popErrorScopeBlocking()

    fun popErrorScopeAsync(onDone: (Result<GPUError?>) -> Unit) =
        idlAsyncResult(this.scheduler, onDone) { popErrorScopeBlocking() }

    var onuncapturederror: ((GPUError) -> Unit)? = null

    /** Extension mirror of the IDL `lost` promise: non-blocking poll; pair with [lost]. */
    var onlost: ((GPUDeviceLostInfo) -> Unit)? = null
    private var notifiedLost: GPUDeviceLostInfo? = null

    init {
        IdlEventPump.register(this)
    }

    internal fun dispatchEvents() {
        if (!IdlNativeBridge.available()) return
        // Drain uncaptured errors.
        repeat(8) {
            val ok = try {
                idlRaw(53) { beginDict(1); putHandleField("device", deviceHandle) }
            } catch (_: Throwable) {
                return@repeat
            }
            val e = ok.field("error") ?: return@repeat
            val err = errorFromVal(e)
            val cb = onuncapturederror
            if (cb != null) {
                try { cb(err) } catch (_: Throwable) {}
            }
        }
        // Check device-lost state.
        val lostVal = try {
            idlRaw(52) { beginDict(1); putHandleField("device", deviceHandle) }.field("lost")
        } catch (_: Throwable) {
            null
        }
        if (lostVal != null) {
            val info = lostInfoFromVal(lostVal)
            if (notifiedLost == null || notifiedLost?.message != info.message) {
                notifiedLost = info
                try { onlost?.invoke(info) } catch (_: Throwable) {}
            }
        }
    }

    private fun lostInfoFromVal(v: IdlVal): GPUDeviceLostInfo {
        val reason = when (v.str("reason")) {
            "destroyed" -> GPUDeviceLostReason.DESTROYED
            else -> GPUDeviceLostReason.UNKNOWN
        }
        return GPUDeviceLostInfo(reason, v.str("message") ?: "")
    }

    private fun errorFromVal(e: IdlVal): GPUError {
        val msg = e.str("message") ?: ""
        return when (e.str("type")) {
            "out-of-memory" -> GPUOutOfMemoryError(msg)
            "internal" -> GPUInternalError(msg)
            else -> GPUValidationError(msg)
        }
    }

    /**
     * IDL `lost` is a Promise<GPUDeviceLostInfo>; Kotlin exposes this as a non-blocking suspend
     * query plus [onlost] callback (delivered by the event pump after any GPU call).
     */
    private fun lostBlocking(): GPUDeviceLostInfo? {
        val v = try {
            idlRaw(52) { beginDict(1); putHandleField("device", deviceHandle) }.field("lost")
        } catch (_: Throwable) {
            null
        } ?: return null
        return lostInfoFromVal(v)
    }

    suspend fun lost(): GPUDeviceLostInfo? = lostBlocking()

    fun lostAsync(onDone: (Result<GPUDeviceLostInfo?>) -> Unit) =
        idlAsyncResult(this.scheduler, onDone) { lostBlocking() }
}

class GPUBuffer internal constructor(
    internal val device: GPUDevice,
    h: Long,
    val size: Long,
    val usage: Int,
) : IdlObject(h, "buffer"), GPUBindingResource {
    var mapState: GPUBufferMapState = GPUBufferMapState.UNMAPPED
        private set
    private var mappedBytes: ByteArray? = null
    private var mappedRangeStart = 0L

    private fun mapBlocking(mode: Int, offset: Long, size: Long?): ByteArray {
        val ok = idlCall(12) {
            beginDict(5)
            putHandleField("device", device.deviceHandle)
            putHandleField("buffer", handle)
            field("mode"); i64Value(mode.toLong())
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
        val bytes = ok.bytes("bytes") ?: ByteArray(0)
        mappedBytes = bytes
        mappedRangeStart = offset
        mapState = GPUBufferMapState.MAPPED
        return bytes
    }

    suspend fun mapAsync(mode: Int, offset: Long = 0, size: Long? = null): ByteArray = mapBlocking(mode, offset, size)

    /** Synchronous convenience for native callers. */
    fun mapSync(mode: Int, offset: Long = 0, size: Long? = null): ByteArray = mapBlocking(mode, offset, size)

    fun mapAsyncAsync(mode: Int, offset: Long = 0, size: Long? = null, onDone: (Result<ByteArray>) -> Unit) =
        idlAsyncResult(device.scheduler, onDone) { mapBlocking(mode, offset, size) }

    fun getMappedRange(offset: Long = 0, size: Long? = null): ByteArray {
        val all = mappedBytes ?: throw IdlException("getMappedRange: buffer is not mapped")
        val rel = (offset - mappedRangeStart).toInt()
        if (rel < 0 || rel > all.size) throw IdlException("getMappedRange: offset out of range")
        val end = if (size == null) all.size else (rel + size.toInt()).coerceAtMost(all.size)
        return all.copyOfRange(rel, end)
    }

    fun unmap() {
        if (mapState == GPUBufferMapState.MAPPED) {
            idlCall(13) { beginDict(1); putHandleField("buffer", handle) }
        }
        mappedBytes = null
        mapState = GPUBufferMapState.UNMAPPED
    }

    fun destroy() {
        idlCall(11) { beginDict(1); putHandleField("buffer", handle) }
        mapState = GPUBufferMapState.UNMAPPED
    }
}

class GPUTexture internal constructor(
    internal val device: GPUDevice,
    h: Long,
    internal val descriptor: GPUTextureDescriptor,
) : IdlObject(h, "texture") {
    val width: Int get() = descriptor.size.width
    val height: Int get() = descriptor.size.height
    val depthOrArrayLayers: Int get() = descriptor.size.depthOrArrayLayers
    val mipLevelCount: Int get() = descriptor.mipLevelCount
    val sampleCount: Int get() = descriptor.sampleCount
    val dimension: GPUTextureDimension get() = descriptor.dimension
    val format: GPUTextureFormat get() = descriptor.format
    val usage: Int get() = descriptor.usage
    val textureBindingViewDimension: GPUTextureViewDimension? get() = descriptor.textureBindingViewDimension

    fun createView(descriptor: GPUTextureViewDescriptor = GPUTextureViewDescriptor()): GPUTextureView {
        val ok = idlCall(22) {
            beginDict(3)
            putHandleField("device", device.deviceHandle)
            putHandleField("texture", handle)
            field("descriptor")
            writeGPUTextureViewDescriptor(descriptor)
        }
        val h = ok.handle("view") ?: throw IdlException("createView: missing handle")
        return GPUTextureView(device, h)
    }

    fun destroy() {
        idlCall(21) { beginDict(1); putHandleField("texture", handle) }
    }
}

class GPUTextureView internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "texture_view"), GPUTextureOrView, GPUBindingResource

class GPUSampler internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "sampler"), GPUBindingResource

class GPUShaderModule internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "shader_module") {
    private fun compilationInfoBlocking(): GPUCompilationInfo {
        val ok = idlCall(28) { beginDict(1); putHandleField("module", handle) }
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
    suspend fun getCompilationInfo(): GPUCompilationInfo = compilationInfoBlocking()
    fun getCompilationInfoAsync(onDone: (Result<GPUCompilationInfo>) -> Unit) =
        idlAsyncResult(device.scheduler, onDone) { compilationInfoBlocking() }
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

class GPUBindGroupLayout internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "bind_group_layout")

class GPUBindGroup internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "bind_group")

class GPUPipelineLayout internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "pipeline_layout")

class GPUComputePipeline internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "compute_pipeline") {
    fun getBindGroupLayout(index: Int): GPUBindGroupLayout {
        val ok = idlCall(44) {
            beginDict(2)
            putHandleField("pipeline", handle)
            field("index"); i64Value(index.toLong())
        }
        val lh = ok.handle("layout") ?: throw IdlException("getBindGroupLayout: missing layout")
        return GPUBindGroupLayout(device, lh)
    }
}

class GPURenderPipeline internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "render_pipeline") {
    fun getBindGroupLayout(index: Int): GPUBindGroupLayout {
        val ok = idlCall(44) {
            beginDict(2)
            putHandleField("pipeline", handle)
            field("index"); i64Value(index.toLong())
        }
        val lh = ok.handle("layout") ?: throw IdlException("getBindGroupLayout: missing layout")
        return GPUBindGroupLayout(device, lh)
    }
}

class GPUQuerySet internal constructor(
    internal val device: GPUDevice,
    h: Long,
    val type: GPUQueryType,
    val count: Int,
) : IdlObject(h, "query_set") {
    fun destroy() {
        idlCall(41) { beginDict(1); putHandleField("querySet", handle) }
    }
}

class GPUExternalTexture internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "external_texture"), GPUBindingResource

class GPUCommandBuffer internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "command_buffer")

open class GPUQueue internal constructor(internal val device: GPUDevice) : IdlObject(0L, "queue") {
    fun submit(commandBuffers: List<GPUCommandBuffer>) {
        idlCall(62) {
            beginDict(2)
            putHandleField("device", device.deviceHandle)
            field("commandBuffers")
            beginList(commandBuffers.size)
            for (cb in commandBuffers) handleValue(cb.handle)
        }
    }

    fun submit(vararg commandBuffers: GPUCommandBuffer) = submit(commandBuffers.toList())

    private fun onSubmittedWorkDoneBlocking() {
        idlCall(63) { beginDict(1); putHandleField("device", device.deviceHandle) }
    }
    suspend fun onSubmittedWorkDone() = onSubmittedWorkDoneBlocking()
    fun onSubmittedWorkDoneAsync(onDone: (Result<Unit>) -> Unit) =
        idlAsyncResult(device.scheduler, onDone) { onSubmittedWorkDoneBlocking() }

    fun writeBuffer(buffer: GPUBuffer, bufferOffset: Long, data: ByteArray, dataOffset: Long = 0, size: Long? = null) {
        idlCall(60) {
            beginDict(6)
            putHandleField("device", device.deviceHandle)
            putHandleField("buffer", buffer.handle)
            field("bufferOffset"); i64Value(bufferOffset)
            field("data"); bytesValue(data)
            field("dataOffset"); i64Value(dataOffset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }

    fun writeTexture(
        destination: GPUTexelCopyTextureInfo,
        data: ByteArray,
        dataLayout: GPUTexelCopyBufferLayout,
        size: GPUExtent3D,
    ) {
        idlCall(61) {
            beginDict(5)
            putHandleField("device", device.deviceHandle)
            field("destination"); writeGPUTexelCopyTextureInfo(destination)
            field("data"); bytesValue(data)
            field("dataLayout"); writeGPUTexelCopyBufferLayout(dataLayout)
            field("size"); writeGPUExtent3D(this, size)
        }
    }

    fun copyExternalImageToTexture(
        source: GPUCopyExternalImageSourceInfo,
        destination: GPUCopyExternalImageDestInfo,
        copySize: GPUExtent3D,
    ): Unit = throw IdlException("copyExternalImageToTexture is not supported on this backend")
}

class GPUCommandEncoder internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "encoder") {
    fun beginRenderPass(descriptor: GPURenderPassDescriptor): GPURenderPassEncoder {
        idlCall(73) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("descriptor")
            writeGPURenderPassDescriptor(descriptor)
        }
        return GPURenderPassEncoder(device, handle)
    }

    fun beginComputePass(descriptor: GPUComputePassDescriptor = GPUComputePassDescriptor()): GPUComputePassEncoder {
        idlCall(72) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("descriptor")
            writeGPUComputePassDescriptor(descriptor)
        }
        return GPUComputePassEncoder(device, handle)
    }

    fun copyBufferToBuffer(source: GPUBuffer, destination: GPUBuffer, size: Long? = null) {
        idlCall(74) {
            beginDict(6)
            putHandleField("encoder", handle)
            putHandleField("source", source.handle)
            field("sourceOffset"); i64Value(0)
            putHandleField("destination", destination.handle)
            field("destinationOffset"); i64Value(0)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }

    fun copyBufferToBuffer(
        source: GPUBuffer,
        sourceOffset: Long,
        destination: GPUBuffer,
        destinationOffset: Long,
        size: Long? = null,
    ) {
        idlCall(74) {
            beginDict(6)
            putHandleField("encoder", handle)
            putHandleField("source", source.handle)
            field("sourceOffset"); i64Value(sourceOffset)
            putHandleField("destination", destination.handle)
            field("destinationOffset"); i64Value(destinationOffset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }

    fun copyBufferToTexture(source: GPUTexelCopyBufferInfo, destination: GPUTexelCopyTextureInfo, copySize: GPUExtent3D) {
        idlCall(75) {
            beginDict(4)
            putHandleField("encoder", handle)
            field("source"); writeGPUTexelCopyBufferInfo(source)
            field("destination"); writeGPUTexelCopyTextureInfo(destination)
            field("copySize"); writeGPUExtent3D(this, copySize)
        }
    }

    fun copyTextureToBuffer(source: GPUTexelCopyTextureInfo, destination: GPUTexelCopyBufferInfo, copySize: GPUExtent3D) {
        idlCall(76) {
            beginDict(4)
            putHandleField("encoder", handle)
            field("source"); writeGPUTexelCopyTextureInfo(source)
            field("destination"); writeGPUTexelCopyBufferInfo(destination)
            field("copySize"); writeGPUExtent3D(this, copySize)
        }
    }

    fun copyTextureToTexture(source: GPUTexelCopyTextureInfo, destination: GPUTexelCopyTextureInfo, copySize: GPUExtent3D) {
        idlCall(77) {
            beginDict(4)
            putHandleField("encoder", handle)
            field("source"); writeGPUTexelCopyTextureInfo(source)
            field("destination"); writeGPUTexelCopyTextureInfo(destination)
            field("copySize"); writeGPUExtent3D(this, copySize)
        }
    }

    fun clearBuffer(buffer: GPUBuffer, offset: Long = 0, size: Long? = null) {
        idlCall(78) {
            beginDict(4)
            putHandleField("encoder", handle)
            putHandleField("buffer", buffer.handle)
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }

    fun resolveQuerySet(querySet: GPUQuerySet, firstQuery: Int, queryCount: Int, destination: GPUBuffer, destinationOffset: Long) {
        idlCall(79) {
            beginDict(6)
            putHandleField("encoder", handle)
            putHandleField("querySet", querySet.handle)
            field("firstQuery"); i64Value(firstQuery.toLong())
            field("queryCount"); i64Value(queryCount.toLong())
            putHandleField("destination", destination.handle)
            field("destinationOffset"); i64Value(destinationOffset)
        }
    }

    fun pushDebugGroup(groupLabel: String) = debug(85, groupLabel)
    fun popDebugGroup() = debug(86, "")
    fun insertDebugMarker(markerLabel: String) = debug(87, markerLabel)
    private fun debug(opcode: Int, label: String) {
        idlCall(opcode) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("label"); strValue(label)
        }
    }

    fun finish(descriptor: GPUCommandBufferDescriptor = GPUCommandBufferDescriptor()): GPUCommandBuffer {
        val ok = idlCall(71) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("descriptor"); writeGPUCommandBufferDescriptor(descriptor)
        }
        val h = ok.handle("commandBuffer") ?: throw IdlException("finish: missing command buffer")
        return GPUCommandBuffer(device, h)
    }
}

class GPUComputePassEncoder internal constructor(
    internal val device: GPUDevice,
    private val encoderHandle: Long,
) : IdlObject(encoderHandle, "compute_pass") {
    fun setPipeline(pipeline: GPUComputePipeline) {
        idlCall(80) { beginDict(2); putHandleField("encoder", encoderHandle); putHandleField("pipeline", pipeline.handle) }
    }
    fun setBindGroup(index: Int, bindGroup: GPUBindGroup?, dynamicOffsets: List<Int> = emptyList()) {
        idlCall(81) {
            beginDict(4)
            putHandleField("encoder", encoderHandle)
            field("index"); i64Value(index.toLong())
            if (bindGroup != null) { field("bindGroup"); handleValue(bindGroup.handle) } else { field("bindGroup"); nullValue() }
            field("dynamicOffsets")
            beginList(dynamicOffsets.size)
            for (o in dynamicOffsets) i64Value(o.toLong())
        }
    }
    fun dispatchWorkgroups(workgroupCountX: Int, workgroupCountY: Int = 1, workgroupCountZ: Int = 1) {
        idlCall(82) {
            beginDict(4)
            putHandleField("encoder", encoderHandle)
            field("x"); i64Value(workgroupCountX.toLong())
            field("y"); i64Value(workgroupCountY.toLong())
            field("z"); i64Value(workgroupCountZ.toLong())
        }
    }
    fun dispatchWorkgroupsIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        idlCall(83) {
            beginDict(3)
            putHandleField("encoder", encoderHandle)
            putHandleField("buffer", indirectBuffer.handle)
            field("offset"); i64Value(indirectOffset)
        }
    }
    fun setImmediates(rangeOffset: Int, data: ByteArray, dataOffset: Long = 0, dataSize: Long? = null) {
        idlCall(113) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("rangeOffset"); i64Value(rangeOffset.toLong())
            field("data"); bytesValue(data)
            field("dataOffset"); i64Value(dataOffset)
            field("dataSize")
            if (dataSize != null) i64Value(dataSize) else nullValue()
        }
    }
    fun pushDebugGroup(groupLabel: String) = debug(85, groupLabel)
    fun popDebugGroup() = debug(86, "")
    fun insertDebugMarker(markerLabel: String) = debug(87, markerLabel)
    private fun debug(opcode: Int, label: String) {
        idlCall(opcode) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("label"); strValue(label)
        }
    }
    fun end() {
        idlCall(84) { beginDict(1); putHandleField("encoder", encoderHandle) }
    }
}

class GPURenderPassEncoder internal constructor(
    internal val device: GPUDevice,
    private val encoderHandle: Long,
) : IdlObject(encoderHandle, "render_pass") {
    fun setPipeline(pipeline: GPURenderPipeline) {
        idlCall(80) { beginDict(2); putHandleField("encoder", encoderHandle); putHandleField("pipeline", pipeline.handle) }
    }
    fun setBindGroup(index: Int, bindGroup: GPUBindGroup?, dynamicOffsets: List<Int> = emptyList()) {
        idlCall(81) {
            beginDict(4)
            putHandleField("encoder", encoderHandle)
            field("index"); i64Value(index.toLong())
            if (bindGroup != null) { field("bindGroup"); handleValue(bindGroup.handle) } else { field("bindGroup"); nullValue() }
            field("dynamicOffsets")
            beginList(dynamicOffsets.size)
            for (o in dynamicOffsets) i64Value(o.toLong())
        }
    }
    fun setViewport(x: Float, y: Float, width: Float, height: Float, minDepth: Float, maxDepth: Float) {
        idlCall(100) {
            beginDict(7)
            putHandleField("encoder", encoderHandle)
            field("x"); f64Value(x.toDouble())
            field("y"); f64Value(y.toDouble())
            field("width"); f64Value(width.toDouble())
            field("height"); f64Value(height.toDouble())
            field("minDepth"); f64Value(minDepth.toDouble())
            field("maxDepth"); f64Value(maxDepth.toDouble())
        }
    }
    fun setScissorRect(x: Int, y: Int, width: Int, height: Int) {
        idlCall(101) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("x"); i64Value(x.toLong())
            field("y"); i64Value(y.toLong())
            field("width"); i64Value(width.toLong())
            field("height"); i64Value(height.toLong())
        }
    }
    fun setBlendConstant(color: GPUColor) {
        idlCall(108) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("color"); writeGPUColor(this, color)
        }
    }
    fun setStencilReference(reference: Int) {
        idlCall(109) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("reference"); i64Value(reference.toLong())
        }
    }
    fun beginOcclusionQuery(queryIndex: Int) {
        idlCall(110) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("queryIndex"); i64Value(queryIndex.toLong())
        }
    }
    fun endOcclusionQuery() {
        idlCall(111) { beginDict(1); putHandleField("encoder", encoderHandle) }
    }
    fun executeBundles(bundles: List<GPURenderBundle>) {
        idlCall(112) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("bundles")
            beginList(bundles.size)
            for (b in bundles) handleValue(b.handle)
        }
    }
    fun setVertexBuffer(slot: Int, buffer: GPUBuffer?, offset: Long = 0, size: Long? = null) {
        idlCall(102) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("slot"); i64Value(slot.toLong())
            if (buffer != null) { field("buffer"); handleValue(buffer.handle) } else { field("buffer"); nullValue() }
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }
    fun setIndexBuffer(buffer: GPUBuffer, indexFormat: GPUIndexFormat, offset: Long = 0, size: Long? = null) {
        idlCall(103) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            putHandleField("buffer", buffer.handle)
            field("indexFormat"); strValue(indexFormat.idlName)
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }
    fun draw(vertexCount: Int, instanceCount: Int = 1, firstVertex: Int = 0, firstInstance: Int = 0) {
        idlCall(104) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("vertexCount"); i64Value(vertexCount.toLong())
            field("instanceCount"); i64Value(instanceCount.toLong())
            field("firstVertex"); i64Value(firstVertex.toLong())
            field("firstInstance"); i64Value(firstInstance.toLong())
        }
    }
    fun drawIndexed(
        indexCount: Int,
        instanceCount: Int = 1,
        firstIndex: Int = 0,
        baseVertex: Int = 0,
        firstInstance: Int = 0,
    ) {
        idlCall(105) {
            beginDict(6)
            putHandleField("encoder", encoderHandle)
            field("indexCount"); i64Value(indexCount.toLong())
            field("instanceCount"); i64Value(instanceCount.toLong())
            field("firstIndex"); i64Value(firstIndex.toLong())
            field("baseVertex"); i64Value(baseVertex.toLong())
            field("firstInstance"); i64Value(firstInstance.toLong())
        }
    }
    fun drawIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        idlCall(106) {
            beginDict(3)
            putHandleField("encoder", encoderHandle)
            putHandleField("indirectBuffer", indirectBuffer.handle)
            field("indirectOffset"); i64Value(indirectOffset)
        }
    }
    fun drawIndexedIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        idlCall(107) {
            beginDict(3)
            putHandleField("encoder", encoderHandle)
            putHandleField("indirectBuffer", indirectBuffer.handle)
            field("indirectOffset"); i64Value(indirectOffset)
        }
    }
    fun setImmediates(rangeOffset: Int, data: ByteArray, dataOffset: Long = 0, dataSize: Long? = null) {
        idlCall(113) {
            beginDict(5)
            putHandleField("encoder", encoderHandle)
            field("rangeOffset"); i64Value(rangeOffset.toLong())
            field("data"); bytesValue(data)
            field("dataOffset"); i64Value(dataOffset)
            field("dataSize")
            if (dataSize != null) i64Value(dataSize) else nullValue()
        }
    }
    fun pushDebugGroup(groupLabel: String) = debug(85, groupLabel)
    fun popDebugGroup() = debug(86, "")
    fun insertDebugMarker(markerLabel: String) = debug(87, markerLabel)
    private fun debug(opcode: Int, label: String) {
        idlCall(opcode) {
            beginDict(2)
            putHandleField("encoder", encoderHandle)
            field("label"); strValue(label)
        }
    }
    fun end() {
        idlCall(84) { beginDict(1); putHandleField("encoder", encoderHandle) }
    }
}

class GPURenderBundle internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "render_bundle")

class GPURenderBundleEncoder internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "render_bundle_encoder") {
    fun setPipeline(pipeline: GPURenderPipeline) {
        idlCall(80) { beginDict(2); putHandleField("encoder", handle); putHandleField("pipeline", pipeline.handle) }
    }
    fun setBindGroup(index: Int, bindGroup: GPUBindGroup?, dynamicOffsets: List<Int> = emptyList()) {
        idlCall(81) {
            beginDict(4)
            putHandleField("encoder", handle)
            field("index"); i64Value(index.toLong())
            if (bindGroup != null) { field("bindGroup"); handleValue(bindGroup.handle) } else { field("bindGroup"); nullValue() }
            field("dynamicOffsets"); beginList(dynamicOffsets.size)
            for (o in dynamicOffsets) i64Value(o.toLong())
        }
    }
    fun setVertexBuffer(slot: Int, buffer: GPUBuffer?, offset: Long = 0, size: Long? = null) {
        idlCall(102) {
            beginDict(5)
            putHandleField("encoder", handle)
            field("slot"); i64Value(slot.toLong())
            if (buffer != null) { field("buffer"); handleValue(buffer.handle) } else { field("buffer"); nullValue() }
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }
    fun setIndexBuffer(buffer: GPUBuffer, indexFormat: GPUIndexFormat, offset: Long = 0, size: Long? = null) {
        idlCall(103) {
            beginDict(5)
            putHandleField("encoder", handle)
            putHandleField("buffer", buffer.handle)
            field("indexFormat"); strValue(indexFormat.idlName)
            field("offset"); i64Value(offset)
            field("size")
            if (size != null) i64Value(size) else nullValue()
        }
    }
    fun draw(vertexCount: Int, instanceCount: Int = 1, firstVertex: Int = 0, firstInstance: Int = 0) {
        idlCall(104) {
            beginDict(5)
            putHandleField("encoder", handle)
            field("vertexCount"); i64Value(vertexCount.toLong())
            field("instanceCount"); i64Value(instanceCount.toLong())
            field("firstVertex"); i64Value(firstVertex.toLong())
            field("firstInstance"); i64Value(firstInstance.toLong())
        }
    }
    fun drawIndexed(indexCount: Int, instanceCount: Int = 1, firstIndex: Int = 0, baseVertex: Int = 0, firstInstance: Int = 0) {
        idlCall(105) {
            beginDict(6)
            putHandleField("encoder", handle)
            field("indexCount"); i64Value(indexCount.toLong())
            field("instanceCount"); i64Value(instanceCount.toLong())
            field("firstIndex"); i64Value(firstIndex.toLong())
            field("baseVertex"); i64Value(baseVertex.toLong())
            field("firstInstance"); i64Value(firstInstance.toLong())
        }
    }
    fun drawIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        idlCall(106) {
            beginDict(3)
            putHandleField("encoder", handle)
            putHandleField("indirectBuffer", indirectBuffer.handle)
            field("indirectOffset"); i64Value(indirectOffset)
        }
    }
    fun drawIndexedIndirect(indirectBuffer: GPUBuffer, indirectOffset: Long) {
        idlCall(107) {
            beginDict(3)
            putHandleField("encoder", handle)
            putHandleField("indirectBuffer", indirectBuffer.handle)
            field("indirectOffset"); i64Value(indirectOffset)
        }
    }
    fun setImmediates(rangeOffset: Int, data: ByteArray, dataOffset: Long = 0, dataSize: Long? = null) {
        idlCall(113) {
            beginDict(5)
            putHandleField("encoder", handle)
            field("rangeOffset"); i64Value(rangeOffset.toLong())
            field("data"); bytesValue(data)
            field("dataOffset"); i64Value(dataOffset)
            field("dataSize")
            if (dataSize != null) i64Value(dataSize) else nullValue()
        }
    }
    fun pushDebugGroup(groupLabel: String) = debug(0, groupLabel)
    fun popDebugGroup() = debug(1, "")
    fun insertDebugMarker(markerLabel: String) = debug(2, markerLabel)
    private fun debug(kind: Int, label: String) {
        idlCall(122) {
            beginDict(3)
            putHandleField("encoder", handle)
            field("kind"); i64Value(kind.toLong())
            field("label"); strValue(label)
        }
    }
    fun finish(descriptor: GPURenderBundleDescriptor = GPURenderBundleDescriptor()): GPURenderBundle {
        val ok = idlCall(91) {
            beginDict(2)
            putHandleField("encoder", handle)
            field("descriptor"); writeGPURenderBundleDescriptor(descriptor)
        }
        val h = ok.handle("bundle") ?: throw IdlException("finish: missing render bundle")
        return GPURenderBundle(device, h)
    }
}

// --- error / device lost types (API surface; full error scope tracking pending) ---

open class GPUError(val message: String) : IdlNativeHandle {
    override val handle: Long = 0L
    override val idlKind: String = "error"
}
class GPUValidationError(message: String) : GPUError(message)
class GPUOutOfMemoryError(message: String) : GPUError(message)
class GPUInternalError(message: String) : GPUError(message)
class GPUPipelineError(message: String, val reason: GPUPipelineErrorReason) : GPUError(message)
class GPUDeviceLostInfo(val reason: GPUDeviceLostReason, val message: String)
class GPUUncapturedErrorEvent(val error: GPUError)

/** Canvas context backed by a native surface; created via platform `GPU.createCanvasContext(...)`. */
class GPUCanvasContext internal constructor(
    internal val nativeHandle: Long,
    val width: Int,
    val height: Int,
) : IdlNativeHandle {
    override val handle: Long get() = nativeHandle
    override val idlKind: String get() = "canvas"
    val canvas: Any? = null
    private var configuration: GPUCanvasConfiguration? = null

    fun configure(configuration: GPUCanvasConfiguration) {
        idlCall(200) {
            beginDict(2)
            putHandleField("canvas", nativeHandle)
            field("configuration")
            writeGPUCanvasConfiguration(configuration)
        }
        this.configuration = configuration
    }

    fun unconfigure() {
        idlCall(201) { beginDict(1); putHandleField("canvas", nativeHandle) }
        configuration = null
    }

    fun getConfiguration(): GPUCanvasConfiguration? = configuration

    fun getCurrentTexture(): GPUTexture {
        val cfg = configuration ?: throw IdlException("getCurrentTexture: canvas is not configured")
        val ok = idlCall(203) { beginDict(1); putHandleField("canvas", nativeHandle) }
        val textureHandle = ok.handle("texture") ?: throw IdlException("getCurrentTexture: missing texture handle")
        val descriptor = GPUTextureDescriptor(
            label = "canvas",
            size = GPUExtent3D(width, height, 1),
            mipLevelCount = 1,
            sampleCount = 1,
            dimension = GPUTextureDimension.D2D,
            format = cfg.format,
            usage = cfg.usage,
        )
        return GPUTexture(cfg.device, textureHandle, descriptor)
    }

    /** Present the texture acquired by [getCurrentTexture]. */
    fun present() {
        idlCall(204) { beginDict(1); putHandleField("canvas", nativeHandle) }
    }
}
