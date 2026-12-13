package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.SurfaceDevice
import com.jlj.kmp.wgpu.iosPlatform

/**
 * @CreateDate: 2026/11/17
 * @Author: jlj
 * @Description: iOS FullscreenPass → IosWgpuPlatform cinterop。
 */

internal actual fun platformSetFragmentShader(surfaceDevice: SurfaceDevice, wgslFs: String): Boolean =
    iosPlatform().setFragmentShader(surfaceDevice.handle, wgslFs)

internal actual fun platformSetPlaying(surfaceDevice: SurfaceDevice, playing: Boolean) {
    iosPlatform().setPlaying(surfaceDevice.handle, playing)
}

internal actual fun platformTick(surfaceDevice: SurfaceDevice, dtSecs: Float): Boolean =
    iosPlatform().tick(surfaceDevice.handle, dtSecs)

internal actual fun platformBackendId(surfaceDevice: SurfaceDevice): String =
    iosPlatform().backendId(surfaceDevice.handle)

internal actual fun platformLastErrorCode(surfaceDevice: SurfaceDevice): String =
    iosPlatform().lastErrorCode(surfaceDevice.handle)

internal actual fun platformLastErrorMessage(surfaceDevice: SurfaceDevice): String =
    iosPlatform().lastErrorMessage(surfaceDevice.handle)

internal actual fun platformDrainErrors(surfaceDevice: SurfaceDevice): List<Pair<String, String>> =
    iosPlatform().drainErrors(surfaceDevice.handle)
