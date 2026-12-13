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

/** 细 API Queue（P0 薄封装，提交能力随 P1+ 扩展）。 */
class Queue internal constructor(internal val device: Device)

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
}

/** Buffer usage 位旗（子集；对齐 WebGPU 常用位）。 */
object BufferUsage {
    const val MAP_READ: Int = 1
    const val MAP_WRITE: Int = 2
    const val COPY_SRC: Int = 4
    const val COPY_DST: Int = 8
    const val STORAGE: Int = 0x80
    const val UNIFORM: Int = 0x40
}

/** WGSL ShaderModule 占位（P1）。 */
class ShaderModule(internal val label: String)

/** RenderPipeline 占位（P2）。 */
class RenderPipeline(internal val label: String)

/** Texture 占位（P3）。 */
class Texture(internal val label: String)

/** BindGroup 占位（P1）。 */
class BindGroup(internal val label: String)

/**
 * CommandEncoder：Kotlin 侧组命令。
 * Present 糖仍用 internal tick 块；细 API encoder 随 P1+。
 */
class CommandEncoder {
    private var _pendingTickDt: Float? = null

    fun recordFullscreenTick(dtSecs: Float) {
        _pendingTickDt = dtSecs
    }

    fun takePendingTickDt(): Float? {
        val v = _pendingTickDt
        _pendingTickDt = null
        return v
    }
}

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
    fun lastGpuError(): String
}

expect object WgpuRuntime {
    fun createInstance(): Instance
    fun isLibraryLoaded(): Boolean
    fun isAvailable(): Boolean
    fun blockedMessage(): String
}
