package com.jlj.kmp.wgpu

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: kmp-wgpu 类型面（ADR 0001）：细 API Device 与 Present SurfaceDevice 分表。
 */

/** GPU 实例入口（与库加载 / wasm 就绪绑定）。 */
class Instance(internal val platform: WgpuPlatform)

/** 逻辑适配器占位（随 SurfaceDevice 创建选取）。 */
class Adapter(internal val surfaceDevice: SurfaceDevice)

/**
 * Present 侧 Session 句柄壳（绑窗口 / Surface / MetalLayer / XComponent / Canvas）。
 * 与细 API [Device] 分表；勿在此对象上做 Buffer / dispatch。
 */
class SurfaceDevice(
    val handle: WgpuHandle,
    internal val platform: WgpuPlatform,
) {
    fun destroy() {
        platform.destroySurfaceDevice(handle)
    }

    companion object {
        fun wrap(handle: WgpuHandle, platform: WgpuPlatform): SurfaceDevice =
            SurfaceDevice(handle, platform)
    }
}

/**
 * 细 API 无窗口 Device（资源创建归属）。
 * 单线程亲和：创建线程为唯一允许调用线程（ADR 0001）。
 */
class Device internal constructor(
    val handle: WgpuHandle,
    internal val platform: WgpuPlatform,
    private val ownerThreadId: Long,
    private val destroyFn: (WgpuHandle) -> Unit,
) {
    private var alive: Boolean = true
    val queue: Queue = Queue(this)

    val isAlive: Boolean get() = alive

    fun ensureOwnerThread() {
        val cur = currentThreadId()
        if (cur != ownerThreadId) {
            throw IllegalStateException(
                "kmp-wgpu Device thread affinity violated: created on thread=$ownerThreadId, called on thread=$cur",
            )
        }
    }

    fun destroy() {
        ensureOwnerThread()
        if (!alive) return
        alive = false
        destroyFn(handle)
    }
}

/** 细 API Queue：提交 [CommandBuffer]（ADR 0002）。 */
class Queue internal constructor(internal val device: Device) {
    fun submit(commandBuffer: CommandBuffer) {
        device.ensureOwnerThread()
        if (!device.isAlive) throw IllegalStateException("Device destroyed")
        if (!device.platform.submitOps(device.handle, commandBuffer.ops)) {
            throw IllegalStateException(device.platform.lastGpuError().ifBlank { "queue.submit failed" })
        }
    }
}

/**
 * 细 API Buffer。
 * P0：create / write / destroy；usage 见 [BufferUsage]。
 */
class Buffer internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
    val size: Long,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!alive) return
        alive = false
        device.platform.destroyBuffer(device.handle, handle)
    }

    /** 同步 map 读（MAP_READ staging）。H5 无同步 → [mapReadAsync]。 */
    fun mapRead(): ByteArray {
        device.ensureOwnerThread()
        if (!alive) throw IllegalStateException("Buffer destroyed")
        val cap = size.toInt()
        val out = ByteArray(cap)
        val n = device.platform.mapRead(device.handle, handle, out)
        if (n < 0) {
            throw IllegalStateException(device.platform.lastGpuError().ifBlank { "mapRead failed" })
        }
        return if (n == out.size) out else out.copyOf(n)
    }

    fun mapReadAsync(onDone: (Result<ByteArray>) -> Unit) {
        try {
            device.ensureOwnerThread()
            if (!alive) {
                onDone(Result.failure(IllegalStateException("Buffer destroyed")))
                return
            }
        } catch (t: Throwable) {
            onDone(Result.failure(t))
            return
        }
        device.platform.mapReadAsync(device.handle, handle, size, onDone)
    }

    fun unmap() {
        // mapRead / mapReadAsync 在 native 内读完即 unmap；保留空方法对齐 WebGPU 心智。
        device.ensureOwnerThread()
    }
}

/** Buffer usage 位旗（子集；对齐 WebGPU 常用位）。 */
object BufferUsage {
    const val MAP_READ: Int = 1
    const val MAP_WRITE: Int = 2
    const val COPY_SRC: Int = 4
    const val COPY_DST: Int = 8
    const val INDEX: Int = 0x10
    const val VERTEX: Int = 0x20
    const val UNIFORM: Int = 0x40
    const val STORAGE: Int = 0x80
}

/** Texture usage 位旗（P2 子集）。 */
object TextureUsage {
    const val COPY_SRC: Int = 0x01
    const val COPY_DST: Int = 0x02
    const val RENDER_ATTACHMENT: Int = 0x10
}

/** P2 color format（ADR 0003）。 */
object TextureFormat {
    const val RGBA8_UNORM: Int = 0
    const val RGBA8_UNORM_SRGB: Int = 1
}

object LoadOp {
    const val CLEAR: Int = 0
    const val LOAD: Int = 1
}

object IndexFormat {
    const val UINT16: Int = 0
    const val UINT32: Int = 1
}

object VertexFormat {
    const val FLOAT32: Int = 0
    const val FLOAT32X2: Int = 1
    const val FLOAT32X3: Int = 2
    const val FLOAT32X4: Int = 3
}

class VertexAttribute(
    val shaderLocation: Int,
    val format: Int,
    val offset: Long,
)

/**
 * P2：仅 `Vertex` step；blob 里 step 字段保留但 native 忽略（非 0 亦不生效）。
 */
class VertexBufferLayout(
    val arrayStride: Long,
    val attributes: List<VertexAttribute>,
)

/** WebGPU：`copyTextureToBuffer` 的 `bytesPerRow` 须为 256 的倍数。 */
fun textureCopyBytesPerRow(width: Int, bytesPerPixel: Int = 4): Int {
    require(width > 0 && bytesPerPixel > 0) { "bad textureCopyBytesPerRow args" }
    val raw = width * bytesPerPixel
    return ((raw + 255) / 256) * 256
}

class Texture internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
    val width: Int,
    val height: Int,
    val format: Int,
) {
    private var _alive: Boolean = true
    val isAlive: Boolean get() = _alive

    fun createView(): TextureView {
        device.ensureOwnerThread()
        if (!_alive) throw IllegalStateException("Texture destroyed")
        val h = device.platform.createTextureView(device.handle, handle)
            ?: throw IllegalStateException(device.platform.lastGpuError().ifBlank { "createTextureView failed" })
        return TextureView(h, device, this)
    }

    fun destroy() {
        device.ensureOwnerThread()
        if (!_alive) return
        _alive = false
        device.platform.destroyTexture(device.handle, handle)
    }
}

class TextureView internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
    internal val texture: Texture,
) {
    private var _alive: Boolean = true
    val isAlive: Boolean get() = _alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!_alive) return
        _alive = false
        device.platform.destroyTextureView(device.handle, handle)
    }
}

class RenderPipeline internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
) {
    private var _alive: Boolean = true
    val isAlive: Boolean get() = _alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!_alive) return
        _alive = false
        device.platform.destroyRenderPipeline(device.handle, handle)
    }
}

/** BindGroupLayout 条目种类（P1 子集）。 */
object BindingType {
    const val STORAGE_READ_ONLY: Int = 0
    const val STORAGE_READ_WRITE: Int = 1
    const val UNIFORM: Int = 2
}

class BindGroupLayoutEntry(
    val binding: Int,
    val type: Int,
)

class BindGroupEntry(
    val binding: Int,
    val buffer: Buffer,
    val offset: Long = 0L,
    val size: Long = 0L,
)

class ShaderModule internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!alive) return
        alive = false
        device.platform.destroyShaderModule(device.handle, handle)
    }
}

class BindGroupLayout internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!alive) return
        alive = false
        device.platform.destroyBindGroupLayout(device.handle, handle)
    }
}

class PipelineLayout internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!alive) return
        alive = false
        device.platform.destroyPipelineLayout(device.handle, handle)
    }
}

class ComputePipeline internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!alive) return
        alive = false
        device.platform.destroyComputePipeline(device.handle, handle)
    }
}

class BindGroup internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!alive) return
        alive = false
        device.platform.destroyBindGroup(device.handle, handle)
    }
}

/**
 * 细 API 命令清单（Kotlin 侧累积，[finish] 后由 [Queue.submit] 一次进 native）。
 * ops version=2（ADR 0003）。与 Present tick 分表。
 */
class CommandEncoder internal constructor(
    internal val device: Device,
) {
    private val chunks = ArrayList<ByteArray>()
    private var opCount: Int = 0
    private var passKind: Int = PASS_NONE
    private var finished: Boolean = false

    fun beginComputePass(): ComputePassEncoder {
        device.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "pass already open" }
        passKind = PASS_COMPUTE
        chunks.add(GpuOps.op(GpuOps.BEGIN_COMPUTE_PASS))
        opCount++
        return ComputePassEncoder(this)
    }

    fun beginRenderPass(
        view: TextureView,
        loadOp: Int = LoadOp.CLEAR,
        clearR: Float = 0f,
        clearG: Float = 0f,
        clearB: Float = 0f,
        clearA: Float = 1f,
    ): RenderPassEncoder {
        device.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "pass already open" }
        if (view.device !== device) throw IllegalArgumentException("TextureView belongs to another Device")
        if (!view.isAlive) throw IllegalStateException("TextureView destroyed")
        if (loadOp != LoadOp.CLEAR && loadOp != LoadOp.LOAD) {
            throw IllegalArgumentException("unsupported loadOp $loadOp")
        }
        passKind = PASS_RENDER
        chunks.add(
            GpuOps.opBeginRenderPass(
                wgpuHandleBits(view.handle),
                loadOp,
                clearR,
                clearG,
                clearB,
                clearA,
            ),
        )
        opCount++
        return RenderPassEncoder(this)
    }

    fun copyBufferToBuffer(
        src: Buffer,
        srcOffset: Long,
        dst: Buffer,
        dstOffset: Long,
        size: Long,
    ) {
        device.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "copyBufferToBuffer inside pass" }
        if (src.device !== device || dst.device !== device) {
            throw IllegalArgumentException("Buffer belongs to another Device")
        }
        chunks.add(
            GpuOps.opCopy(
                wgpuHandleBits(src.handle),
                srcOffset,
                wgpuHandleBits(dst.handle),
                dstOffset,
                size,
            ),
        )
        opCount++
    }

    /**
     * 默认 [bytesPerRow] = [textureCopyBytesPerRow]（≥ `width*4` 且 256 对齐）。
     * Staging 缓冲至少 `bytesPerRow * texture.height`；读回用同一 stride。
     */
    fun copyTextureToBuffer(
        texture: Texture,
        buffer: Buffer,
        bufferOffset: Long = 0L,
        bytesPerRow: Int = textureCopyBytesPerRow(texture.width),
    ) {
        device.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "copyTextureToBuffer inside pass" }
        if (texture.device !== device || buffer.device !== device) {
            throw IllegalArgumentException("resource belongs to another Device")
        }
        if (!texture.isAlive || !buffer.isAlive) {
            throw IllegalStateException("texture or buffer destroyed")
        }
        if (bytesPerRow <= 0 || bytesPerRow % 256 != 0) {
            throw IllegalArgumentException("bytesPerRow must be a positive multiple of 256 (got $bytesPerRow)")
        }
        if (bytesPerRow < texture.width * 4) {
            throw IllegalArgumentException("bytesPerRow $bytesPerRow < width*4")
        }
        chunks.add(
            GpuOps.opCopyTextureToBuffer(
                wgpuHandleBits(texture.handle),
                wgpuHandleBits(buffer.handle),
                bufferOffset,
                bytesPerRow,
                texture.width,
                texture.height,
            ),
        )
        opCount++
    }

    fun finish(): CommandBuffer {
        device.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "pass not ended" }
        finished = true
        return CommandBuffer(GpuOps.pack(opCount, chunks))
    }

    internal fun endComputePass() {
        check(passKind == PASS_COMPUTE) { "no compute pass" }
        passKind = PASS_NONE
        chunks.add(GpuOps.op(GpuOps.END_COMPUTE_PASS))
        opCount++
    }

    internal fun endRenderPass() {
        check(passKind == PASS_RENDER) { "no render pass" }
        passKind = PASS_NONE
        chunks.add(GpuOps.op(GpuOps.END_RENDER_PASS))
        opCount++
    }

    internal fun setComputePipeline(pipeline: ComputePipeline) {
        check(passKind == PASS_COMPUTE)
        chunks.add(GpuOps.opU64(GpuOps.SET_COMPUTE_PIPELINE, wgpuHandleBits(pipeline.handle)))
        opCount++
    }

    internal fun setRenderPipeline(pipeline: RenderPipeline) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opU64(GpuOps.SET_RENDER_PIPELINE, wgpuHandleBits(pipeline.handle)))
        opCount++
    }

    internal fun setBindGroup(index: Int, group: BindGroup) {
        check(passKind == PASS_COMPUTE || passKind == PASS_RENDER)
        chunks.add(GpuOps.opSetBindGroup(index, wgpuHandleBits(group.handle)))
        opCount++
    }

    internal fun dispatch(x: Int, y: Int, z: Int) {
        check(passKind == PASS_COMPUTE)
        chunks.add(GpuOps.opDispatch(x, y, z))
        opCount++
    }

    internal fun setVertexBuffer(slot: Int, buffer: Buffer, offset: Long) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opSetVertexBuffer(slot, wgpuHandleBits(buffer.handle), offset))
        opCount++
    }

    internal fun setIndexBuffer(buffer: Buffer, offset: Long, indexFormat: Int) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opSetIndexBuffer(wgpuHandleBits(buffer.handle), offset, indexFormat))
        opCount++
    }

    internal fun draw(vertexCount: Int, instanceCount: Int, firstVertex: Int, firstInstance: Int) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opDraw(vertexCount, instanceCount, firstVertex, firstInstance))
        opCount++
    }

    internal fun drawIndexed(
        indexCount: Int,
        instanceCount: Int,
        firstIndex: Int,
        baseVertex: Int,
        firstInstance: Int,
    ) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opDrawIndexed(indexCount, instanceCount, firstIndex, baseVertex, firstInstance))
        opCount++
    }

    companion object {
        private const val PASS_NONE = 0
        private const val PASS_COMPUTE = 1
        private const val PASS_RENDER = 2
    }
}

class ComputePassEncoder internal constructor(
    private val encoder: CommandEncoder,
) {
    private var ended: Boolean = false

    fun setPipeline(pipeline: ComputePipeline) {
        check(!ended)
        encoder.setComputePipeline(pipeline)
    }

    fun setBindGroup(index: Int, group: BindGroup) {
        check(!ended)
        encoder.setBindGroup(index, group)
    }

    fun dispatchWorkgroups(x: Int, y: Int = 1, z: Int = 1) {
        check(!ended)
        encoder.dispatch(x, y, z)
    }

    fun end() {
        check(!ended)
        ended = true
        encoder.endComputePass()
    }
}

class RenderPassEncoder internal constructor(
    private val encoder: CommandEncoder,
) {
    private var ended: Boolean = false

    fun setPipeline(pipeline: RenderPipeline) {
        check(!ended)
        encoder.setRenderPipeline(pipeline)
    }

    fun setBindGroup(index: Int, group: BindGroup) {
        check(!ended)
        encoder.setBindGroup(index, group)
    }

    fun setVertexBuffer(slot: Int, buffer: Buffer, offset: Long = 0L) {
        check(!ended)
        if (buffer.device !== encoder.device) throw IllegalArgumentException("Buffer belongs to another Device")
        encoder.setVertexBuffer(slot, buffer, offset)
    }

    fun setIndexBuffer(buffer: Buffer, indexFormat: Int, offset: Long = 0L) {
        check(!ended)
        if (buffer.device !== encoder.device) throw IllegalArgumentException("Buffer belongs to another Device")
        encoder.setIndexBuffer(buffer, offset, indexFormat)
    }

    fun draw(
        vertexCount: Int,
        instanceCount: Int = 1,
        firstVertex: Int = 0,
        firstInstance: Int = 0,
    ) {
        check(!ended)
        encoder.draw(vertexCount, instanceCount, firstVertex, firstInstance)
    }

    fun drawIndexed(
        indexCount: Int,
        instanceCount: Int = 1,
        firstIndex: Int = 0,
        baseVertex: Int = 0,
        firstInstance: Int = 0,
    ) {
        check(!ended)
        encoder.drawIndexed(indexCount, instanceCount, firstIndex, baseVertex, firstInstance)
    }

    fun end() {
        check(!ended)
        ended = true
        encoder.endRenderPass()
    }
}

class CommandBuffer internal constructor(
    internal val ops: ByteArray,
)

internal object GpuOps {
    const val VERSION: Int = 2
    const val BEGIN_COMPUTE_PASS: Int = 1
    const val SET_COMPUTE_PIPELINE: Int = 2
    const val SET_BIND_GROUP: Int = 3
    const val DISPATCH: Int = 4
    const val END_COMPUTE_PASS: Int = 5
    const val COPY_BUFFER_TO_BUFFER: Int = 6
    const val BEGIN_RENDER_PASS: Int = 7
    const val END_RENDER_PASS: Int = 8
    const val SET_RENDER_PIPELINE: Int = 9
    const val SET_VERTEX_BUFFER: Int = 10
    const val SET_INDEX_BUFFER: Int = 11
    const val DRAW: Int = 12
    const val DRAW_INDEXED: Int = 13
    const val COPY_TEXTURE_TO_BUFFER: Int = 14

    fun op(code: Int): ByteArray = u32(code)

    fun opU64(code: Int, value: Long): ByteArray {
        val out = ByteArray(4 + 8)
        writeU32(out, 0, code)
        writeU64(out, 4, value)
        return out
    }

    fun opSetBindGroup(index: Int, handle: Long): ByteArray {
        val out = ByteArray(4 + 4 + 8)
        writeU32(out, 0, SET_BIND_GROUP)
        writeU32(out, 4, index)
        writeU64(out, 8, handle)
        return out
    }

    fun opDispatch(x: Int, y: Int, z: Int): ByteArray {
        val out = ByteArray(16)
        writeU32(out, 0, DISPATCH)
        writeU32(out, 4, x)
        writeU32(out, 8, y)
        writeU32(out, 12, z)
        return out
    }

    fun opCopy(src: Long, srcOff: Long, dst: Long, dstOff: Long, size: Long): ByteArray {
        val out = ByteArray(4 + 8 * 5)
        writeU32(out, 0, COPY_BUFFER_TO_BUFFER)
        writeU64(out, 4, src)
        writeU64(out, 12, srcOff)
        writeU64(out, 20, dst)
        writeU64(out, 28, dstOff)
        writeU64(out, 36, size)
        return out
    }

    fun opBeginRenderPass(
        view: Long,
        loadOp: Int,
        r: Float,
        g: Float,
        b: Float,
        a: Float,
    ): ByteArray {
        val out = ByteArray(4 + 8 + 4 + 16)
        writeU32(out, 0, BEGIN_RENDER_PASS)
        writeU64(out, 4, view)
        writeU32(out, 12, loadOp)
        writeU32(out, 16, r.toRawBits())
        writeU32(out, 20, g.toRawBits())
        writeU32(out, 24, b.toRawBits())
        writeU32(out, 28, a.toRawBits())
        return out
    }

    fun opSetVertexBuffer(slot: Int, buffer: Long, offset: Long): ByteArray {
        val out = ByteArray(4 + 4 + 8 + 8)
        writeU32(out, 0, SET_VERTEX_BUFFER)
        writeU32(out, 4, slot)
        writeU64(out, 8, buffer)
        writeU64(out, 16, offset)
        return out
    }

    fun opSetIndexBuffer(buffer: Long, offset: Long, indexFormat: Int): ByteArray {
        val out = ByteArray(4 + 8 + 8 + 4)
        writeU32(out, 0, SET_INDEX_BUFFER)
        writeU64(out, 4, buffer)
        writeU64(out, 12, offset)
        writeU32(out, 20, indexFormat)
        return out
    }

    fun opDraw(vertexCount: Int, instanceCount: Int, firstVertex: Int, firstInstance: Int): ByteArray {
        val out = ByteArray(20)
        writeU32(out, 0, DRAW)
        writeU32(out, 4, vertexCount)
        writeU32(out, 8, instanceCount)
        writeU32(out, 12, firstVertex)
        writeU32(out, 16, firstInstance)
        return out
    }

    fun opDrawIndexed(
        indexCount: Int,
        instanceCount: Int,
        firstIndex: Int,
        baseVertex: Int,
        firstInstance: Int,
    ): ByteArray {
        val out = ByteArray(24)
        writeU32(out, 0, DRAW_INDEXED)
        writeU32(out, 4, indexCount)
        writeU32(out, 8, instanceCount)
        writeU32(out, 12, firstIndex)
        writeU32(out, 16, baseVertex)
        writeU32(out, 20, firstInstance)
        return out
    }

    fun opCopyTextureToBuffer(
        texture: Long,
        buffer: Long,
        bufferOffset: Long,
        bytesPerRow: Int,
        width: Int,
        height: Int,
    ): ByteArray {
        val out = ByteArray(4 + 8 + 8 + 8 + 4 + 4 + 4)
        writeU32(out, 0, COPY_TEXTURE_TO_BUFFER)
        writeU64(out, 4, texture)
        writeU64(out, 12, buffer)
        writeU64(out, 20, bufferOffset)
        writeU32(out, 28, bytesPerRow)
        writeU32(out, 32, width)
        writeU32(out, 36, height)
        return out
    }

    fun pack(opCount: Int, chunks: List<ByteArray>): ByteArray {
        var n = 8
        for (c in chunks) n += c.size
        val out = ByteArray(n)
        writeU32(out, 0, VERSION)
        writeU32(out, 4, opCount)
        var at = 8
        for (c in chunks) {
            c.copyInto(out, at)
            at += c.size
        }
        return out
    }

    private fun u32(v: Int): ByteArray {
        val out = ByteArray(4)
        writeU32(out, 0, v)
        return out
    }

    private fun writeU32(out: ByteArray, at: Int, v: Int) {
        out[at] = (v and 0xff).toByte()
        out[at + 1] = ((v ushr 8) and 0xff).toByte()
        out[at + 2] = ((v ushr 16) and 0xff).toByte()
        out[at + 3] = ((v ushr 24) and 0xff).toByte()
    }

    private fun writeU64(out: ByteArray, at: Int, v: Long) {
        var x = v
        for (i in 0 until 8) {
            out[at + i] = (x and 0xff).toByte()
            x = x ushr 8
        }
    }
}

internal expect fun wgpuHandleBits(handle: WgpuHandle): Long

/** 平台句柄（Android Long / H5 dynamic session）。 */
expect class WgpuHandle

expect fun currentThreadId(): Long

/** 平台能力：库探测、Present SurfaceDevice、细 API Device/Buffer。 */
interface WgpuPlatform {
    fun isLibraryLoaded(): Boolean
    fun isAvailable(): Boolean
    fun blockedMessage(): String
    fun destroySurfaceDevice(handle: WgpuHandle)
    fun createOffscreenDevice(): WgpuHandle
    fun destroyOffscreenDevice(handle: WgpuHandle)
    fun createBuffer(deviceHandle: WgpuHandle, sizeBytes: Long, usage: Int): WgpuHandle?
    fun writeBuffer(
        deviceHandle: WgpuHandle,
        bufferHandle: WgpuHandle,
        offset: Long,
        data: ByteArray,
    ): Boolean
    fun destroyBuffer(deviceHandle: WgpuHandle, bufferHandle: WgpuHandle)
    fun createShaderModule(deviceHandle: WgpuHandle, wgsl: String): WgpuHandle?
    fun destroyShaderModule(deviceHandle: WgpuHandle, module: WgpuHandle)
    fun createBindGroupLayout(deviceHandle: WgpuHandle, entries: ByteArray): WgpuHandle?
    fun destroyBindGroupLayout(deviceHandle: WgpuHandle, layout: WgpuHandle)
    fun createPipelineLayout(deviceHandle: WgpuHandle, layouts: ByteArray): WgpuHandle?
    fun destroyPipelineLayout(deviceHandle: WgpuHandle, layout: WgpuHandle)
    fun createComputePipeline(
        deviceHandle: WgpuHandle,
        pipelineLayout: WgpuHandle,
        module: WgpuHandle,
        entryPoint: String,
    ): WgpuHandle?
    fun destroyComputePipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle)
    fun createBindGroup(deviceHandle: WgpuHandle, layout: WgpuHandle, entries: ByteArray): WgpuHandle?
    fun destroyBindGroup(deviceHandle: WgpuHandle, group: WgpuHandle)
    fun createTexture(
        deviceHandle: WgpuHandle,
        width: Int,
        height: Int,
        format: Int,
        usage: Int,
    ): WgpuHandle?
    fun destroyTexture(deviceHandle: WgpuHandle, texture: WgpuHandle)
    fun createTextureView(deviceHandle: WgpuHandle, texture: WgpuHandle): WgpuHandle?
    fun destroyTextureView(deviceHandle: WgpuHandle, view: WgpuHandle)
    fun createRenderPipeline(
        deviceHandle: WgpuHandle,
        pipelineLayout: WgpuHandle?,
        vsModule: WgpuHandle,
        vsEntry: String,
        fsModule: WgpuHandle,
        fsEntry: String,
        colorFormat: Int,
        vertexLayouts: ByteArray,
    ): WgpuHandle?
    fun destroyRenderPipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle)
    fun submitOps(deviceHandle: WgpuHandle, ops: ByteArray): Boolean
    /** 返回读到的字节数；失败 -1。H5 同步不可用 → -1 且 lastGpuError。 */
    fun mapRead(deviceHandle: WgpuHandle, buffer: WgpuHandle, out: ByteArray): Int
    fun mapReadAsync(
        deviceHandle: WgpuHandle,
        buffer: WgpuHandle,
        sizeBytes: Long,
        onDone: (Result<ByteArray>) -> Unit,
    )
    fun lastGpuError(): String
}

expect object WgpuRuntime {
    fun createInstance(): Instance
    fun isLibraryLoaded(): Boolean
    fun isAvailable(): Boolean
    fun blockedMessage(): String
}
