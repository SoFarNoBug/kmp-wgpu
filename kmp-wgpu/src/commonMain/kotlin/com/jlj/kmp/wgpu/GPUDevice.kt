package com.jlj.kmp.wgpu

class GPUDevice internal constructor(
    internal val deviceHandle: Long,
    val features: FeatureSet,
    val limits: GPUSupportedLimits,
    val adapterInfo: GPUAdapterInfo,
    internal val timestampPeriodNsValue: Double = 0.0,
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
        val h = ok.handle("buffer") ?: throw GpuException("createBuffer 失败: 响应缺少 buffer 句柄（检查 size 与 usage 是否合法）")
        return GPUBuffer(this, h, descriptor.size, descriptor.usage)
    }

    fun createTexture(descriptor: GPUTextureDescriptor): GPUTexture {
        val ok = idlCall(20) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUTextureDescriptor(descriptor)
        }
        val h = ok.handle("texture") ?: throw GpuException("createTexture 失败: 响应缺少 texture 句柄（检查 size/format/usage）")
        return GPUTexture(this, h, descriptor)
    }

    fun createSampler(descriptor: GPUSamplerDescriptor = GPUSamplerDescriptor()): GPUSampler {
        val ok = idlCall(24) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUSamplerDescriptor(descriptor)
        }
        val h = ok.handle("sampler") ?: throw GpuException("createSampler 失败: 响应缺少 sampler 句柄（检查 sampler 描述符取值）")
        return GPUSampler(this, h)
    }

    fun importExternalTexture(descriptor: GPUExternalTextureDescriptor): GPUExternalTexture {
        val ok = idlCall(42) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUExternalTextureDescriptor(descriptor)
        }
        val h = ok.handle("externalTexture")
            ?: throw GpuException("importExternalTexture 失败: 响应缺少 externalTexture 句柄（该后端未实现外部纹理导入）")
        return GPUExternalTexture(this, h)
    }

    fun createBindGroupLayout(descriptor: GPUBindGroupLayoutDescriptor): GPUBindGroupLayout {
        val ok = idlCall(30) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUBindGroupLayoutDescriptor(descriptor)
        }
        val h = ok.handle("layout") ?: throw GpuException("createBindGroupLayout 失败: 响应缺少 layout 句柄（检查 entries 的 binding/visibility/布局类型）")
        return GPUBindGroupLayout(this, h)
    }

    fun createPipelineLayout(descriptor: GPUPipelineLayoutDescriptor): GPUPipelineLayout {
        val ok = idlCall(32) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUPipelineLayoutDescriptor(descriptor)
        }
        val h = ok.handle("layout") ?: throw GpuException("createPipelineLayout 失败: 响应缺少 layout 句柄（检查 bindGroupLayouts 句柄有效）")
        return GPUPipelineLayout(this, h)
    }

    fun createBindGroup(descriptor: GPUBindGroupDescriptor): GPUBindGroup {
        val ok = idlCall(34) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUBindGroupDescriptor(descriptor)
        }
        val h = ok.handle("bindGroup") ?: throw GpuException("createBindGroup 失败: 响应缺少 bindGroup 句柄（检查 entries 与 layout 的 binding/资源类型匹配）")
        return GPUBindGroup(this, h)
    }

    fun createShaderModule(descriptor: GPUShaderModuleDescriptor): GPUShaderModule {
        val ok = idlCall(26) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUShaderModuleDescriptor(descriptor)
        }
        val h = ok.handle("module") ?: throw GpuException("createShaderModule 失败: 响应缺少 module 句柄（检查 WGSL 语法）")
        return GPUShaderModule(this, h)
    }

    fun createComputePipeline(descriptor: GPUComputePipelineDescriptor): GPUComputePipeline {
        val ok = idlCall(36) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUComputePipelineDescriptor(descriptor)
        }
        val h = ok.handle("pipeline") ?: throw GpuException("createComputePipeline 失败: 响应缺少 pipeline 句柄（检查 layout/模块/入口点与 WGSL）")
        return GPUComputePipeline(this, h)
    }

    fun createRenderPipeline(descriptor: GPURenderPipelineDescriptor): GPURenderPipeline {
        val ok = idlCall(38) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPURenderPipelineDescriptor(descriptor)
        }
        val h = ok.handle("pipeline") ?: throw GpuException("createRenderPipeline 失败: 响应缺少 pipeline 句柄（检查 layout/入口点/目标格式）")
        return GPURenderPipeline(this, h)
    }

    /** IDL: `Promise<GPUComputePipeline>`. */
    suspend fun createComputePipelineAsync(descriptor: GPUComputePipelineDescriptor): GPUComputePipeline =
        createComputePipeline(descriptor)

    /** IDL: `Promise<GPURenderPipeline>`. */
    suspend fun createRenderPipelineAsync(descriptor: GPURenderPipelineDescriptor): GPURenderPipeline =
        createRenderPipeline(descriptor)

    fun createCommandEncoder(descriptor: GPUCommandEncoderDescriptor = GPUCommandEncoderDescriptor()): GPUCommandEncoder {
        val ok = idlCall(70) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUCommandEncoderDescriptor(descriptor)
        }
        val h = ok.handle("encoder") ?: throw GpuException("createCommandEncoder 失败: 响应缺少 encoder 句柄")
        return GPUCommandEncoder(this, h)
    }

    fun createRenderBundleEncoder(descriptor: GPURenderBundleEncoderDescriptor): GPURenderBundleEncoder {
        val ok = idlCall(90) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPURenderBundleEncoderDescriptor(descriptor)
        }
        val h = ok.handle("encoder") ?: throw GpuException("createRenderBundleEncoder 失败: 响应缺少 encoder 句柄（检查 colorFormats）")
        return GPURenderBundleEncoder(this, h)
    }

    fun createQuerySet(descriptor: GPUQuerySetDescriptor): GPUQuerySet {
        val ok = idlCall(40) {
            beginDict(2)
            putHandleField("device", deviceHandle)
            field("descriptor")
            writeGPUQuerySetDescriptor(descriptor)
        }
        val h = ok.handle("querySet") ?: throw GpuException("createQuerySet 失败: 响应缺少 querySet 句柄（检查 type/count）")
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

    /** IDL: `Promise<GPUError?>`. Returns the first error captured since the matching [pushErrorScope], or null. */
    suspend fun popErrorScope(): GPUError? {
        val ok = idlCallAsync(51) {
            beginDict(1)
            putHandleField("device", deviceHandle)
        }
        val e = ok.field("error") ?: return null
        return errorFromVal(e)
    }

    var onuncapturederror: ((GPUError) -> Unit)? = null

    /** Extension mirror of the IDL `lost` promise: non-blocking poll; pair with [lost]. */
    var onlost: ((GPUDeviceLostInfo) -> Unit)? = null
    private var notifiedLost: GPUDeviceLostInfo? = null

    init {
        IdlEventPump.register(this)
    }

    internal fun dispatchEvents() {
        if (!IdlNativeBridge.available()) return
        repeat(8) {
            val ok = try {
                idlRaw(53) { beginDict(1); putHandleField("device", deviceHandle) }
            } catch (_: Throwable) {
                return@repeat
            }
            val e = ok.field("error") ?: return@repeat
            val cb = onuncapturederror
            if (cb != null) {
                try { cb(errorFromVal(e)) } catch (_: Throwable) {}
            }
        }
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
     * IDL: `Promise<GPUDeviceLostInfo?>` — non-blocking query (returns null when not lost).
     * Pair with [onlost] for callbacks delivered by the event pump.
     */
    suspend fun lost(): GPUDeviceLostInfo? {
        val v = try {
            idlCallAsync(52) { beginDict(1); putHandleField("device", deviceHandle) }.field("lost")
        } catch (_: Throwable) {
            null
        } ?: return null
        return lostInfoFromVal(v)
    }
}
