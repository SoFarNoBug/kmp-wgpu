package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.SurfaceDevice
import com.jlj.kmp.wgpu.androidPlatform

/**
 * @CreateDate: 2026/11/17
 * @Author: jlj
 * @Description: Android FullscreenPass → AndroidWgpuPlatform JNI。
 */

internal actual fun platformSetFragmentShader(surfaceDevice: SurfaceDevice, wgslFs: String): Boolean =
    androidPlatform().setFragmentShader(surfaceDevice.handle, wgslFs)

internal actual fun platformSetPlaying(surfaceDevice: SurfaceDevice, playing: Boolean) {
    androidPlatform().setPlaying(surfaceDevice.handle, playing)
}

internal actual fun platformTick(surfaceDevice: SurfaceDevice, dtSecs: Float): Boolean =
    androidPlatform().tick(surfaceDevice.handle, dtSecs)

internal actual fun platformBackendId(surfaceDevice: SurfaceDevice): String =
    androidPlatform().backendId(surfaceDevice.handle)

internal actual fun platformLastErrorCode(surfaceDevice: SurfaceDevice): String =
    androidPlatform().lastErrorCode(surfaceDevice.handle)

internal actual fun platformLastErrorMessage(surfaceDevice: SurfaceDevice): String =
    androidPlatform().lastErrorMessage(surfaceDevice.handle)

internal actual fun platformDrainErrors(surfaceDevice: SurfaceDevice): List<Pair<String, String>> =
    androidPlatform().drainErrors(surfaceDevice.handle)
