package com.jlj.kmp.wgpu

/**
 * @CreateDate: 2026/12/13
 * @Author: jlj
 * @Description: 细 API Device / Buffer（ADR 0001 · P0）。与 ComputeReadback 糖、SurfaceDevice 分表。
 */

/**
 * 创建细 API 无窗口 [Device]。
 * Android/iOS/Ohos：同步短路径；H5：无同步 → 用 [createDeviceAsync]。
 */
expect fun createDevice(): Device?

/**
 * 异步创建细 API [Device]。[onDone] 可能不在调用线程。
 */
expect fun createDeviceAsync(onDone: (Result<Device>) -> Unit)

/**
 * 在 [Device] 上创建 Buffer。
 * @param sizeBytes 字节数（≥1）
 * @param usage [BufferUsage] 位或
 */
fun Device.createBuffer(sizeBytes: Long, usage: Int): Buffer {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (sizeBytes < 1L) throw IllegalArgumentException("sizeBytes must be >= 1")
    val bufHandle = platform.createBuffer(handle, sizeBytes, usage)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBuffer failed" })
    return Buffer(bufHandle, this, sizeBytes)
}

/**
 * 写入 Buffer（offset 起写入 [data] 全部字节）。
 */
fun Device.writeBuffer(buffer: Buffer, offset: Long, data: ByteArray) {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (!buffer.isAlive) throw IllegalStateException("Buffer destroyed")
    if (buffer.device !== this) throw IllegalArgumentException("Buffer belongs to another Device")
    if (offset < 0L || offset + data.size > buffer.size) {
        throw IllegalArgumentException("write out of range")
    }
    if (!platform.writeBuffer(handle, buffer.handle, offset, data)) {
        throw IllegalStateException(platform.lastGpuError().ifBlank { "writeBuffer failed" })
    }
}

fun Device.createShaderModule(wgsl: String): ShaderModule {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    val h = platform.createShaderModule(handle, wgsl)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createShaderModule failed" })
    return ShaderModule(h, this)
}

fun Device.createBindGroupLayout(entries: List<BindGroupLayoutEntry>): BindGroupLayout {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (entries.isEmpty()) throw IllegalArgumentException("entries empty")
    val blob = encodeLayoutEntries(entries)
    val h = platform.createBindGroupLayout(handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBindGroupLayout failed" })
    return BindGroupLayout(h, this)
}

fun Device.createPipelineLayout(layouts: List<BindGroupLayout> = emptyList()): PipelineLayout {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (layouts.size > 4) throw IllegalArgumentException("too many layouts")
    val blob = encodeLayoutHandles(layouts)
    val h = platform.createPipelineLayout(handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createPipelineLayout failed" })
    return PipelineLayout(h, this)
}

fun Device.createTexture(width: Int, height: Int, format: Int, usage: Int): Texture {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (width < 1 || height < 1) throw IllegalArgumentException("bad texture size")
    if (format != TextureFormat.RGBA8_UNORM && format != TextureFormat.RGBA8_UNORM_SRGB) {
        throw IllegalArgumentException("unsupported texture format $format")
    }
    val h = platform.createTexture(handle, width, height, format, usage)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createTexture failed" })
    return Texture(h, this, width, height, format)
}

fun Device.createRenderPipeline(
    layout: PipelineLayout?,
    vertexModule: ShaderModule,
    fragmentModule: ShaderModule,
    colorFormat: Int,
    vertexBuffers: List<VertexBufferLayout>,
    vertexEntryPoint: String = "vs_main",
    fragmentEntryPoint: String = "fs_main",
): RenderPipeline {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    if (colorFormat != TextureFormat.RGBA8_UNORM && colorFormat != TextureFormat.RGBA8_UNORM_SRGB) {
        throw IllegalArgumentException("unsupported color format $colorFormat")
    }
    val blob = encodeVertexLayouts(vertexBuffers)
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
    return RenderPipeline(h, this)
}

private fun encodeVertexLayouts(buffers: List<VertexBufferLayout>): ByteArray {
    var n = 4
    for (b in buffers) {
        n += 12 + b.attributes.size * 12
    }
    val out = ByteArray(n)
    writeLeU32(out, 0, buffers.size)
    var at = 4
    for (b in buffers) {
        writeLeU32(out, at, b.arrayStride.toInt())
        writeLeU32(out, at + 4, 0)
        writeLeU32(out, at + 8, b.attributes.size)
        at += 12
        for (a in b.attributes) {
            writeLeU32(out, at, a.shaderLocation)
            writeLeU32(out, at + 4, a.format)
            writeLeU32(out, at + 8, a.offset.toInt())
            at += 12
        }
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
    val blob = encodeBindEntries(entries)
    val h = platform.createBindGroup(handle, layout.handle, blob)
        ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "createBindGroup failed" })
    return BindGroup(h, this)
}

fun Device.createCommandEncoder(): CommandEncoder {
    ensureOwnerThread()
    if (!isAlive) throw IllegalStateException("Device destroyed")
    return CommandEncoder(this)
}

private fun encodeLayoutEntries(entries: List<BindGroupLayoutEntry>): ByteArray {
    val out = ByteArray(4 + entries.size * 12)
    writeLeU32(out, 0, entries.size)
    var at = 4
    for (e in entries) {
        writeLeU32(out, at, e.binding)
        writeLeU32(out, at + 4, 0)
        writeLeU32(out, at + 8, e.type)
        at += 12
    }
    return out
}

private fun encodeLayoutHandles(layouts: List<BindGroupLayout>): ByteArray {
    val out = ByteArray(4 + layouts.size * 8)
    writeLeU32(out, 0, layouts.size)
    var at = 4
    for (l in layouts) {
        writeLeU64(out, at, wgpuHandleBits(l.handle))
        at += 8
    }
    return out
}

private fun encodeBindEntries(entries: List<BindGroupEntry>): ByteArray {
    val out = ByteArray(4 + entries.size * (4 + 8 + 8 + 8))
    writeLeU32(out, 0, entries.size)
    var at = 4
    for (e in entries) {
        writeLeU32(out, at, e.binding)
        writeLeU64(out, at + 4, wgpuHandleBits(e.buffer.handle))
        writeLeU64(out, at + 12, e.offset)
        writeLeU64(out, at + 20, e.size)
        at += 28
    }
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
