@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.Feature
import com.jlj.kmp.wgpu.SurfaceDevice
import com.jlj.kmp.wgpu.WgpuRuntime
import com.jlj.kmp.wgpu.featureBits
import com.jlj.kmp.wgpu.ohosPlatform
import com.jlj.kmp.wgpu.idl.GPU
import com.jlj.kmp.wgpu.idl.GPUCanvasContext
import com.jlj.kmp.wgpu.idl.createCanvasContext
import kotlinx.cinterop.COpaquePointer

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: Ohos OHNativeWindow* → Device + GpuSurface。
 */

object OhosSurfaces {
    fun create(
        nativeWindow: COpaquePointer?,
        width: Int,
        height: Int,
        requiredFeatures: Set<Feature>,
    ): GpuSurface? {
        WgpuRuntime.createInstance()
        val device = ohosPlatform().createSurfaceDeviceFromNativeWindow(
            nativeWindow,
            width,
            height,
            featureBits(requiredFeatures),
        ) ?: return null
        return GpuSurface(
            surfaceDevice = device,
            initialConfig = SurfaceConfiguration(width.coerceAtLeast(1), height.coerceAtLeast(1)),
        )
    }

    /** 0.9: bind an OHNativeWindow as a [GPUCanvasContext] for the IDL runtime. */
    fun createCanvasContext(nativeWindow: COpaquePointer?, width: Int, height: Int): GPUCanvasContext =
        GPU.createCanvasContext(nativeWindow, width, height)

    fun lastCreateError(): String = ohosPlatform().lastCreateError()
}

internal actual fun resizePlatform(surfaceDevice: SurfaceDevice, width: Int, height: Int) {
    ohosPlatform().resize(surfaceDevice.handle, width, height)
}
