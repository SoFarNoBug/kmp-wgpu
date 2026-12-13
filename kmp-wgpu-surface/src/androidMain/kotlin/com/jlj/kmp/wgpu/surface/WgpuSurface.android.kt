package com.jlj.kmp.wgpu.surface

import android.view.Surface
import com.jlj.kmp.wgpu.SurfaceDevice
import com.jlj.kmp.wgpu.WgpuRuntime
import com.jlj.kmp.wgpu.androidPlatform

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: Android Surface → Device + GpuSurface。
 */

object AndroidSurfaces {
    fun create(
        surface: Surface,
        width: Int,
        height: Int,
    ): GpuSurface? {
        WgpuRuntime.createInstance()
        val device = androidPlatform().createSurfaceDeviceFromSurface(surface, width, height) ?: return null
        return GpuSurface(
            surfaceDevice = device,
            initialConfig = SurfaceConfiguration(width.coerceAtLeast(1), height.coerceAtLeast(1)),
        )
    }

    /** ADR 0015：直接产出 FullscreenPass。 */
    fun createFullscreenPass(
        surface: Surface,
        width: Int,
        height: Int,
    ): FullscreenPass? {
        val gpu = create(surface, width, height) ?: return null
        return FullscreenPass(gpu)
    }

    /** 独立网格 ModelPass（非 Fullscreen）。 */
    fun createModelPass(
        surface: Surface,
        width: Int,
        height: Int,
    ): ModelPass? = ModelPass.create(surface, width, height)

    fun lastCreateError(): String = androidPlatform().lastCreateError()
}

internal actual fun resizePlatform(surfaceDevice: SurfaceDevice, width: Int, height: Int) {
    androidPlatform().resize(surfaceDevice.handle, width, height)
}
