package com.jlj.kmp.wgpu

/**
 * @CreateDate: 2026/12/13
 * @Author: jlj
 * @Description: 细 API Device 扩展（ADR 0001–0004）。write* 在 [Queue]；与 ComputeReadback / SurfaceDevice 分表。
 */

/**
 * 创建细 API 无窗口 [Device]（ADR 0008：必传 [requiredFeatures]，可 [emptySet]）。
 * Android/iOS/Ohos：同步短路径；H5：无同步 → 用 [createDeviceAsync]。
 */
expect fun createDevice(requiredFeatures: Set<Feature>): Device?

/**
 * 异步创建细 API [Device]。[onDone] 可能不在调用线程。
 */
expect fun createDeviceAsync(
    requiredFeatures: Set<Feature>,
    onDone: (Result<Device>) -> Unit,
)

/**
 * 在 [Device] 上创建 Buffer。
 * @param sizeBytes 字节数（≥1）
 * @param usage [BufferUsage] 位或
 */
fun Device.createBuffer(sizeBytes: Long, usage: Int): Buffer {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (sizeBytes < 1L) throw IllegalArgumentException("sizeBytes must be >= 1")
    val owner = FineGpuOwner.Offscreen(this)
    val bufHandle = platform.createBuffer(handle, sizeBytes, usage)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBuffer failed" })
    return Buffer(bufHandle, owner, sizeBytes)
}

fun Device.createShaderModule(wgsl: String): ShaderModule {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    val owner = FineGpuOwner.Offscreen(this)
    val h = platform.createShaderModule(handle, wgsl)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createShaderModule failed" })
    return ShaderModule(h, owner)
}

fun Device.createBindGroupLayout(entries: List<BindGroupLayoutEntry>): BindGroupLayout {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (entries.isEmpty()) throw IllegalArgumentException("entries empty")
    for (e in entries) {
        val res = e.resource
        if (res is BindGroupLayoutResource.Buffer && res.hasDynamicOffset) {
            throw IllegalArgumentException("hasDynamicOffset=true not supported in P3")
        }
    }
    val owner = FineGpuOwner.Offscreen(this)
    val blob = encodeLayoutEntries(entries)
    val h = platform.createBindGroupLayout(handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBindGroupLayout failed" })
    return BindGroupLayout(h, owner)
}

fun Device.createPipelineLayout(layouts: List<BindGroupLayout> = emptyList()): PipelineLayout {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (layouts.size > 4) throw IllegalArgumentException("too many layouts")
    val owner = FineGpuOwner.Offscreen(this)
    val blob = encodeLayoutHandles(layouts)
    val h = platform.createPipelineLayout(handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createPipelineLayout failed" })
    return PipelineLayout(h, owner)
}

fun Device.createTexture(descriptor: TextureDescriptor): Texture {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (descriptor.width < 1 || descriptor.height < 1) throw IllegalArgumentException("bad texture size")
    if (descriptor.mipLevelCount < 1) throw IllegalArgumentException("mipLevelCount must be >= 1")
    if (descriptor.depthOrArrayLayers < 1) throw IllegalArgumentException("depthOrArrayLayers must be >= 1")
    if (descriptor.viewDimension == TextureViewDimension.CUBE && descriptor.depthOrArrayLayers != 6) {
        throw IllegalArgumentException("cube texture requires depthOrArrayLayers=6")
    }
    if (!isSupportedTextureFormat(descriptor.format)) {
        throw IllegalArgumentException("unsupported texture format ${descriptor.format}")
    }
    if (descriptor.usage == 0) throw IllegalArgumentException("texture usage empty")
    val owner = FineGpuOwner.Offscreen(this)
    val h = platform.createTextureEx(
        handle,
        descriptor.width,
        descriptor.height,
        descriptor.format,
        descriptor.usage,
        descriptor.mipLevelCount,
        descriptor.depthOrArrayLayers,
        descriptor.viewDimension,
    ) ?: platform.createTexture(
        handle,
        descriptor.width,
        descriptor.height,
        descriptor.format,
        descriptor.usage,
        descriptor.mipLevelCount,
    ) ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createTexture failed" })
    return Texture(h, owner, descriptor.width, descriptor.height, descriptor.format, descriptor.mipLevelCount)
}

/** ADR 0010：timestamp/occlusion QuerySet。 */
fun Device.createQuerySet(type: Int, count: Int): QuerySet {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (count < 1) throw IllegalArgumentException("query count must be >= 1")
    if (type != QueryType.TIMESTAMP && type != QueryType.OCCLUSION) {
        throw IllegalArgumentException("unsupported query type $type")
    }
    val h = platform.createQuerySet(handle, type, count)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createQuerySet failed (feature missing?)" })
    return QuerySet(h, FineGpuOwner.Offscreen(this), type, count)
}

/** 将 QuerySet 区间 resolve 到 [destination]（通常 MAP_READ staging）。 */
fun Device.resolveQuerySet(
    querySet: QuerySet,
    firstQuery: Int,
    queryCount: Int,
    destination: Buffer,
    destinationOffset: Long = 0L,
) {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (!querySet.isAlive) throw IllegalStateException("QuerySet destroyed")
    if (!destination.isAlive) throw IllegalStateException("Buffer destroyed")
    if (queryCount < 1) throw IllegalArgumentException("queryCount must be >= 1")
    if (firstQuery < 0 || firstQuery + queryCount > querySet.count) {
        throw IllegalArgumentException("query range out of bounds")
    }
    if (!platform.resolveQuerySet(
            handle,
            querySet.handle,
            firstQuery,
            queryCount,
            destination.handle,
            destinationOffset,
        )
    ) {
        throw IllegalStateException(platform.lastGpuError().ifBlank { "resolveQuerySet failed" })
    }
}

internal fun isSupportedTextureFormat(format: Int): Boolean =
    format == TextureFormat.RGBA8_UNORM ||
        format == TextureFormat.RGBA8_UNORM_SRGB ||
        format == TextureFormat.BGRA8_UNORM ||
        format == TextureFormat.BGRA8_UNORM_SRGB ||
        format == TextureFormat.DEPTH24_PLUS ||
        format == TextureFormat.RGBA16_FLOAT ||
        format == TextureFormat.DEPTH32_FLOAT ||
        format == TextureFormat.RG11B10_UFLOAT

fun Device.createSampler(descriptor: SamplerDescriptor = SamplerDescriptor()): Sampler {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    val blob = encodeSamplerDescriptor(descriptor)
    val h = platform.createSampler(handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createSampler failed" })
    return Sampler(h, FineGpuOwner.Offscreen(this))
}

fun Device.createRenderPipeline(
    layout: PipelineLayout?,
    vertexModule: ShaderModule,
    fragmentModule: ShaderModule,
    colorFormat: Int,
    vertexBuffers: List<VertexBufferLayout>,
    vertexEntryPoint: String = "vs_main",
    fragmentEntryPoint: String = "fs_main",
    depthStencil: DepthStencilState? = null,
): RenderPipeline {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (colorFormat != TextureFormat.RGBA8_UNORM &&
        colorFormat != TextureFormat.RGBA8_UNORM_SRGB &&
        colorFormat != TextureFormat.BGRA8_UNORM &&
        colorFormat != TextureFormat.BGRA8_UNORM_SRGB &&
        colorFormat != TextureFormat.RGBA16_FLOAT
    ) {
        throw IllegalArgumentException("unsupported color format $colorFormat")
    }
    if (depthStencil != null &&
        depthStencil.format != TextureFormat.DEPTH24_PLUS &&
        depthStencil.format != TextureFormat.DEPTH32_FLOAT
    ) {
        throw IllegalArgumentException("unsupported depth format ${depthStencil.format}")
    }
    val blob = encodeVertexLayouts(vertexBuffers, depthStencil)
    val owner = FineGpuOwner.Offscreen(this)
    val h = platform.createRenderPipeline(
        handle,
        layout?.handle,
        vertexModule.handle,
        vertexEntryPoint,
        fragmentModule.handle,
        fragmentEntryPoint,
        colorFormat,
        blob,
    ) ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createRenderPipeline failed" })
    return RenderPipeline(h, owner)
}

/**
 * Vertex layouts blob + optional depth trailer（format/compare/write；无 depth 时写 0xFFFFFFFF）。
 */
internal fun encodeVertexLayouts(
    buffers: List<VertexBufferLayout>,
    depthStencil: DepthStencilState? = null,
): ByteArray {
    var n = 4
    for (b in buffers) {
        n += 12 + b.attributes.size * 12
    }
    n += 12 // depth trailer always（无 depth → format=0xFFFFFFFF）
    val out = ByteArray(n)
    writeLeU32(out, 0, buffers.size)
    var at = 4
    for (b in buffers) {
        if (b.stepMode != VertexStepMode.VERTEX && b.stepMode != VertexStepMode.INSTANCE) {
            throw IllegalArgumentException("bad stepMode ${b.stepMode}")
        }
        writeLeU32(out, at, b.arrayStride.toInt())
        writeLeU32(out, at + 4, b.stepMode)
        writeLeU32(out, at + 8, b.attributes.size)
        at += 12
        for (a in b.attributes) {
            writeLeU32(out, at, a.shaderLocation)
            writeLeU32(out, at + 4, a.format)
            writeLeU32(out, at + 8, a.offset.toInt())
            at += 12
        }
    }
    if (depthStencil != null) {
        writeLeU32(out, at, depthStencil.format)
        writeLeU32(out, at + 4, depthStencil.depthCompare)
        writeLeU32(out, at + 8, if (depthStencil.depthWriteEnabled) 1 else 0)
    } else {
        writeLeU32(out, at, -1) // 0xFFFFFFFF
        writeLeU32(out, at + 4, 0)
        writeLeU32(out, at + 8, 0)
    }
    return out
}

fun Device.createComputePipeline(
    layout: PipelineLayout,
    module: ShaderModule,
    entryPoint: String = "main",
): ComputePipeline {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    val h = platform.createComputePipeline(handle, layout.handle, module.handle, entryPoint)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createComputePipeline failed" })
    return ComputePipeline(h, this)
}

fun Device.createBindGroup(layout: BindGroupLayout, entries: List<BindGroupEntry>): BindGroup {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    val owner = FineGpuOwner.Offscreen(this)
    val blob = encodeBindEntries(entries)
    val h = platform.createBindGroup(handle, layout.handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBindGroup failed" })
    return BindGroup(h, owner)
}

fun Device.createCommandEncoder(): CommandEncoder {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    return CommandEncoder(FineGpuOwner.Offscreen(this))
}

/** BGL blob：count + (binding, visibility, kind, …payload) */
internal fun encodeLayoutEntries(entries: List<BindGroupLayoutEntry>): ByteArray {
    var n = 4
    for (e in entries) {
        n += 12
        n += when (e.resource) {
            is BindGroupLayoutResource.Buffer -> 16
            is BindGroupLayoutResource.Texture -> 12
            is BindGroupLayoutResource.Sampler -> 4
        }
    }
    val out = ByteArray(n)
    writeLeU32(out, 0, entries.size)
    var at = 4
    for (e in entries) {
        writeLeU32(out, at, e.binding)
        writeLeU32(out, at + 4, e.visibility)
        when (val res = e.resource) {
            is BindGroupLayoutResource.Buffer -> {
                writeLeU32(out, at + 8, 0)
                writeLeU32(out, at + 12, res.type)
                writeLeU32(out, at + 16, if (res.hasDynamicOffset) 1 else 0)
                writeLeU64(out, at + 20, res.minBindingSize)
                at += 28
            }
            is BindGroupLayoutResource.Texture -> {
                writeLeU32(out, at + 8, 1)
                writeLeU32(out, at + 12, res.sampleType)
                writeLeU32(out, at + 16, res.viewDimension)
                writeLeU32(out, at + 20, if (res.multisampled) 1 else 0)
                at += 24
            }
            is BindGroupLayoutResource.Sampler -> {
                writeLeU32(out, at + 8, 2)
                writeLeU32(out, at + 12, res.type)
                at += 16
            }
        }
    }
    return out
}

internal fun encodeLayoutHandles(layouts: List<BindGroupLayout>): ByteArray {
    val out = ByteArray(4 + layouts.size * 8)
    writeLeU32(out, 0, layouts.size)
    var at = 4
    for (l in layouts) {
        writeLeU64(out, at, wgpuHandleBits(l.handle))
        at += 8
    }
    return out
}

/** BG blob：count + (binding, kind, handle, offset, size)×N */
internal fun encodeBindEntries(entries: List<BindGroupEntry>): ByteArray {
    val out = ByteArray(4 + entries.size * (4 + 4 + 8 + 8 + 8))
    writeLeU32(out, 0, entries.size)
    var at = 4
    for (e in entries) {
        writeLeU32(out, at, e.binding)
        when {
            e.buffer != null -> {
                writeLeU32(out, at + 4, 0)
                writeLeU64(out, at + 8, wgpuHandleBits(e.buffer.handle))
                writeLeU64(out, at + 16, e.offset)
                writeLeU64(out, at + 24, e.size)
            }
            e.textureView != null -> {
                writeLeU32(out, at + 4, 1)
                writeLeU64(out, at + 8, wgpuHandleBits(e.textureView.handle))
                writeLeU64(out, at + 16, 0L)
                writeLeU64(out, at + 24, 0L)
            }
            e.sampler != null -> {
                writeLeU32(out, at + 4, 2)
                writeLeU64(out, at + 8, wgpuHandleBits(e.sampler.handle))
                writeLeU64(out, at + 16, 0L)
                writeLeU64(out, at + 24, 0L)
            }
            else -> throw IllegalArgumentException("BindGroupEntry empty resource")
        }
        at += 32
    }
    return out
}

internal fun encodeSamplerDescriptor(d: SamplerDescriptor): ByteArray {
    val out = ByteArray(9 * 4)
    writeLeU32(out, 0, d.magFilter)
    writeLeU32(out, 4, d.minFilter)
    writeLeU32(out, 8, d.mipmapFilter)
    writeLeU32(out, 12, d.addressModeU)
    writeLeU32(out, 16, d.addressModeV)
    writeLeU32(out, 20, d.addressModeW)
    writeLeU32(out, 24, d.lodMinClamp.toRawBits())
    writeLeU32(out, 28, d.lodMaxClamp.toRawBits())
    writeLeU32(out, 32, d.compare)
    return out
}

internal fun writeLeU32(out: ByteArray, at: Int, v: Int) {
    out[at] = (v and 0xff).toByte()
    out[at + 1] = ((v ushr 8) and 0xff).toByte()
    out[at + 2] = ((v ushr 16) and 0xff).toByte()
    out[at + 3] = ((v ushr 24) and 0xff).toByte()
}

internal fun writeLeU64(out: ByteArray, at: Int, v: Long) {
    var x = v
    for (i in 0 until 8) {
        out[at + i] = (x and 0xff).toByte()
        x = x ushr 8
    }
}

internal fun ByteArray.toFloatArrayLe(): FloatArray {
    val n = size / 4
    val out = FloatArray(n)
    for (i in 0 until n) {
        val b0 = this[i * 4].toInt() and 0xff
        val b1 = this[i * 4 + 1].toInt() and 0xff
        val b2 = this[i * 4 + 2].toInt() and 0xff
        val b3 = this[i * 4 + 3].toInt() and 0xff
        val bits = b0 or (b1 shl 8) or (b2 shl 16) or (b3 shl 24)
        out[i] = Float.fromBits(bits)
    }
    return out
}

internal fun FloatArray.toLeBytes(): ByteArray {
    val out = ByteArray(size * 4)
    for (i in indices) {
        writeLeU32(out, i * 4, this[i].toRawBits())
    }
    return out
}

internal fun wrapOffscreenDevice(handle: WgpuHandle, platform: WgpuPlatform): Device {
    return Device(
        handle = handle,
        platform = platform,
        ownerThreadId = currentThreadId(),
        destroyFn = { h -> platform.destroyOffscreenDevice(h) },
    )
}
