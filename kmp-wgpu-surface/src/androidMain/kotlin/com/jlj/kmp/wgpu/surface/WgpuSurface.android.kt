package com.jlj.kmp.wgpu.surface

import android.view.Surface
import com.jlj.kmp.wgpu.Feature
import com.jlj.kmp.wgpu.SurfaceDevice
import com.jlj.kmp.wgpu.WgpuRuntime
import com.jlj.kmp.wgpu.androidPlatform
import com.jlj.kmp.wgpu.featureBits
import com.jlj.kmp.wgpu.idl.GPU
import com.jlj.kmp.wgpu.idl.GPUCanvasContext
import com.jlj.kmp.wgpu.idl.createCanvasContext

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
        requiredFeatures: Set<Feature>,
    ): GpuSurface? {
        WgpuRuntime.createInstance()
        val device = androidPlatform().createSurfaceDeviceFromSurface(
            surface,
            width,
            height,
            featureBits(requiredFeatures),
        ) ?: return null
        return GpuSurface(
            surfaceDevice = device,
            initialConfig = SurfaceConfiguration(width.coerceAtLeast(1), height.coerceAtLeast(1)),
        )
    }

    /** 0.9: bind an Android Surface as a [GPUCanvasContext] for the IDL runtime. */
    fun createCanvasContext(surface: Surface, width: Int, height: Int): GPUCanvasContext =
        GPU.createCanvasContext(surface, width, height)

    /** ADR 0015：直接产出 FullscreenPass（糖；内部 emptySet）。 */
    fun createFullscreenPass(
        surface: Surface,
        width: Int,
        height: Int,
    ): FullscreenPass? {
        val gpu = create(surface, width, height, emptySet()) ?: return null
        return FullscreenPass(gpu)
    }

    /** 独立网格 ModelPass（非 Fullscreen；不透传 requiredFeatures）。 */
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
