package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.CommandBuffer
import com.jlj.kmp.wgpu.CommandEncoder
import com.jlj.kmp.wgpu.SurfaceDevice
import com.jlj.kmp.wgpu.TextureView
import com.jlj.kmp.wgpu.presentCommandEncoder
import com.jlj.kmp.wgpu.presentTextureView
import com.jlj.kmp.wgpu.writeBuffer
import com.jlj.kmp.wgpu.writeTexture

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: kmp-wgpu-surface · 可选 Present（ADR 0013 / ADR 0006）。默认不在 kmp-wgpu core。
 */

/** Surface 配置（近 wgpu SurfaceConfiguration；v1 仅宽高）。 */
data class SurfaceConfiguration(
    val width: Int,
    val height: Int,
)

/**
 * 呈现表面句柄。与 [SurfaceDevice] 同生同灭（工厂 create 时绑定窗口/canvas）。
 * 0.5 P4：细 Present 四步帧见 [getCurrentTexture] / [present]；
 * 与同 Session [FullscreenPass] tick **互斥**，切换前 [resetDriveMode]。
 * [com.jlj.kmp.wgpu.surface.ModelPass] 为**分表** Session，不共享本 drive_mode。
 */
class GpuSurface(
    val surfaceDevice: SurfaceDevice,
    initialConfig: SurfaceConfiguration,
) {
    private var _config: SurfaceConfiguration = initialConfig
    val configuration: SurfaceConfiguration get() = _config

    fun configure(config: SurfaceConfiguration) {
        _config = SurfaceConfiguration(
            width = config.width.coerceAtLeast(1),
            height = config.height.coerceAtLeast(1),
        )
        resizePlatform(surfaceDevice, _config.width, _config.height)
    }

    /**
     * 近 WebGPU `getCurrentTexture`：acquire 当前 swap 帧。
     * 成功后须 [SurfaceTexture.createView] → encode/submit → [present]。
     * 与同 Session [FullscreenPass.tick] **互斥**；切换先 [resetDriveMode]。
     */
    fun getCurrentTexture(): SurfaceTexture {
        if (!surfaceDevice.surfaceGetCurrentTexture()) {
            throw IllegalStateException(
                surfaceDevice.surfaceLastErrorMessage().ifBlank { "getCurrentTexture failed" },
            )
        }
        return SurfaceTexture(this)
    }

    /** present 当前 [frame]；须为最近一次 [getCurrentTexture] 返回值。 */
    fun present(frame: SurfaceTexture) {
        if (frame.gpuSurface !== this) {
            throw IllegalArgumentException("SurfaceTexture belongs to another GpuSurface")
        }
        if (!surfaceDevice.surfacePresent()) {
            throw IllegalStateException(
                surfaceDevice.surfaceLastErrorMessage().ifBlank { "present failed" },
            )
        }
        frame.markPresented()
    }

    /** 库按 caps 选择的表面 format（TextureFormat：0=RGBA8Unorm 1=RGBA8UnormSrgb 近似）。 */
    fun preferredFormat(): Int = surfaceDevice.surfacePreferredFormat()

    /**
     * 停旧泵（drive_mode → Idle）。Fine ↔ Fullscreen 切换前调用；
     * 有未 present 的 pending 帧时失败。
     */
    fun resetDriveMode() {
        if (!surfaceDevice.resetDriveMode()) {
            throw IllegalStateException(
                surfaceDevice.surfaceLastErrorMessage().ifBlank { "resetDriveMode failed" },
            )
        }
    }
}

/**
 * 近 IDL 帧纹理壳：持有 pending swap；[createView] 建可画 view。
 */
class SurfaceTexture internal constructor(
    val gpuSurface: GpuSurface,
) {
    private var presented: Boolean = false
    private var viewCreated: Boolean = false

    fun createView(): TextureView {
        check(!presented) { "SurfaceTexture already presented" }
        check(!viewCreated) { "createView already called" }
        val sd = gpuSurface.surfaceDevice
        val h = sd.surfaceCreateCurrentView()
            ?: throw IllegalStateException(
                sd.surfaceLastErrorMessage().ifBlank { "createCurrentView failed" },
            )
        viewCreated = true
        return presentTextureView(h, sd)
    }

    internal fun markPresented() {
        check(!presented) { "already presented" }
        presented = true
    }
}

/** Present 侧 Queue：submit + writeBuffer；勿与离屏 [com.jlj.kmp.wgpu.Queue] 混用。 */
class PresentQueue(
    private val surfaceDevice: SurfaceDevice,
) {
    fun submit(commandBuffer: CommandBuffer) {
        if (!surfaceDevice.surfaceSubmitOps(commandBuffer.ops)) {
            throw IllegalStateException(
                surfaceDevice.surfaceLastErrorMessage().ifBlank { "present queue.submit failed" },
            )
        }
    }

    fun writeBuffer(buffer: com.jlj.kmp.wgpu.Buffer, offset: Long, data: ByteArray) {
        surfaceDevice.writeBuffer(buffer, offset, data)
    }

    fun writeTexture(
        destination: com.jlj.kmp.wgpu.TexelCopyTextureInfo,
        data: ByteArray,
        dataLayout: com.jlj.kmp.wgpu.TexelCopyBufferLayout,
        size: com.jlj.kmp.wgpu.Extent3D,
    ) {
        surfaceDevice.writeTexture(destination, data, dataLayout, size)
    }
}

/** Present 表 CommandEncoder（ADR 0006）；勿与离屏 Device 混句柄。 */
fun SurfaceDevice.createCommandEncoder(): CommandEncoder =
    presentCommandEncoder(this)

/** Present 侧 submit 入口。 */
val SurfaceDevice.queue: PresentQueue
    get() = PresentQueue(this)

internal expect fun resizePlatform(surfaceDevice: SurfaceDevice, width: Int, height: Int)
