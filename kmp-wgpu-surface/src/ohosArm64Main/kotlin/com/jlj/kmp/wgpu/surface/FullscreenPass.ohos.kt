package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.SurfaceDevice
import com.jlj.kmp.wgpu.ohosPlatform

/**
 * @CreateDate: 2026/11/17
 * @Author: jlj
 * @Description: Ohos FullscreenPass → OhosWgpuPlatform cinterop。
 */

internal actual fun platformSetFragmentShader(surfaceDevice: SurfaceDevice, wgslFs: String): Boolean =
    ohosPlatform().setFragmentShader(surfaceDevice.handle, wgslFs)

internal actual fun platformSetPlaying(surfaceDevice: SurfaceDevice, playing: Boolean) {
    ohosPlatform().setPlaying(surfaceDevice.handle, playing)
}

internal actual fun platformTick(surfaceDevice: SurfaceDevice, dtSecs: Float): Boolean =
    ohosPlatform().tick(surfaceDevice.handle, dtSecs)

internal actual fun platformBackendId(surfaceDevice: SurfaceDevice): String =
    ohosPlatform().backendId(surfaceDevice.handle)

internal actual fun platformLastErrorCode(surfaceDevice: SurfaceDevice): String =
    ohosPlatform().lastErrorCode(surfaceDevice.handle)

internal actual fun platformLastErrorMessage(surfaceDevice: SurfaceDevice): String =
    ohosPlatform().lastErrorMessage(surfaceDevice.handle)

internal actual fun platformDrainErrors(surfaceDevice: SurfaceDevice): List<Pair<String, String>> =
    ohosPlatform().drainErrors(surfaceDevice.handle)
