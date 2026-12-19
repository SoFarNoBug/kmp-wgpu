package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.SurfaceDevice

/**
 * @CreateDate: 2026/11/17
 * @Author: jlj
 * @Description: 通用全屏片元 Present。无片元时 tick 只清屏。
 * 与同 Session [GpuSurface.getCurrentTexture] 细 Present **互斥**（ADR 0006）；切换先 [GpuSurface.resetDriveMode]。
 */
class FullscreenPass(
    val gpuSurface: GpuSurface,
) {
    val surfaceDevice: SurfaceDevice get() = gpuSurface.surfaceDevice

    fun resize(width: Int, height: Int) {
        gpuSurface.configure(
            SurfaceConfiguration(
                width = width.coerceAtLeast(1),
                height = height.coerceAtLeast(1),
            ),
        )
    }

    fun setFragmentShader(wgslFs: String): Boolean =
        platformSetFragmentShader(surfaceDevice, wgslFs)

    fun setPlaying(playing: Boolean) {
        platformSetPlaying(surfaceDevice, playing)
    }

    fun tick(dtSecs: Float): Boolean = platformTick(surfaceDevice, dtSecs)

    fun backendId(): String = platformBackendId(surfaceDevice)

    fun lastErrorCode(): String = platformLastErrorCode(surfaceDevice)

    fun lastErrorMessage(): String = platformLastErrorMessage(surfaceDevice)

    fun drainErrors(): List<Pair<String, String>> = platformDrainErrors(surfaceDevice)

    fun destroy() {
        surfaceDevice.destroy()
    }
}

internal expect fun platformSetFragmentShader(surfaceDevice: SurfaceDevice, wgslFs: String): Boolean

internal expect fun platformSetPlaying(surfaceDevice: SurfaceDevice, playing: Boolean)

internal expect fun platformTick(surfaceDevice: SurfaceDevice, dtSecs: Float): Boolean

internal expect fun platformBackendId(surfaceDevice: SurfaceDevice): String

internal expect fun platformLastErrorCode(surfaceDevice: SurfaceDevice): String

internal expect fun platformLastErrorMessage(surfaceDevice: SurfaceDevice): String

internal expect fun platformDrainErrors(surfaceDevice: SurfaceDevice): List<Pair<String, String>>
