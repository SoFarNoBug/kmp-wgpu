@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.Feature
import com.jlj.kmp.wgpu.SurfaceDevice
import com.jlj.kmp.wgpu.WgpuRuntime
import com.jlj.kmp.wgpu.featureBits
import com.jlj.kmp.wgpu.iosPlatform
import com.jlj.kmp.wgpu.idl.GPU
import com.jlj.kmp.wgpu.idl.GPUCanvasContext
import com.jlj.kmp.wgpu.idl.createCanvasContext
import kotlinx.cinterop.COpaquePointer

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: iOS CAMetalLayer* → Device + GpuSurface。
 */

object IosSurfaces {
    fun create(
        metalLayer: COpaquePointer?,
        width: Int,
        height: Int,
        requiredFeatures: Set<Feature>,
    ): GpuSurface? {
        WgpuRuntime.createInstance()
        val device = iosPlatform().createSurfaceDeviceFromMetalLayer(
            metalLayer,
            width,
            height,
            featureBits(requiredFeatures),
        ) ?: return null
        return GpuSurface(
            surfaceDevice = device,
            initialConfig = SurfaceConfiguration(width.coerceAtLeast(1), height.coerceAtLeast(1)),
        )
    }

    /** 0.9: bind a CAMetalLayer as a [GPUCanvasContext] for the IDL runtime. */
    fun createCanvasContext(metalLayer: COpaquePointer?, width: Int, height: Int): GPUCanvasContext =
        GPU.createCanvasContext(metalLayer, width, height)

    fun lastCreateError(): String = iosPlatform().lastCreateError()
}

internal actual fun resizePlatform(surfaceDevice: SurfaceDevice, width: Int, height: Int) {
    iosPlatform().resize(surfaceDevice.handle, width, height)
}
