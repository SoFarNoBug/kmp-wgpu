package com.jlj.kmp.wgpu.surface

import android.view.Surface
import com.jlj.kmp.wgpu.GPU
import com.jlj.kmp.wgpu.GPUCanvasAlphaMode
import com.jlj.kmp.wgpu.GPUCanvasConfiguration
import com.jlj.kmp.wgpu.GPUCanvasContext
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GpuException
import com.jlj.kmp.wgpu.blockedMessage
import com.jlj.kmp.wgpu.isAvailable
import com.jlj.kmp.wgpu.nativeCanvasContext
import com.jlj.kmp.wgpu.preferredFormat

/**
 * Android window entry points + sugar factories for the 0.9 IDL runtime.
 * Boundary (ADR 0012): `kmp-wgpu-surface` only exposes this object + the three sugars.
 */
object AndroidSurfaces {
    @Volatile private var lastError: String = ""
    private val libLoaded: Boolean by lazy { runCatching { System.loadLibrary("kmp_wgpu_native") }.isSuccess }

    /** Low-level JNI bridge; app code should use [createCanvasContext]. */
    external fun nativeIdlCanvasCreate(surface: Surface, width: Int, height: Int): Long

    fun lastCreateError(): String = lastError

    fun createCanvasContext(surface: Surface, width: Int, height: Int): GPUCanvasContext {
        if (!libLoaded) {
            throw GpuException("createCanvasContext 失败: libkmp_wgpu_native.so 未加载（重跑 kmp-wgpu-native/build-android.sh）")
        }
        if (!GPU.isAvailable()) {
            throw GpuException("createCanvasContext 失败: 0.9 运行时不可用（${GPU.blockedMessage()}）")
        }
        val w = width.coerceAtLeast(1)
        val h = height.coerceAtLeast(1)
        val handle = try {
            nativeIdlCanvasCreate(surface, w, h)
        } catch (t: Throwable) {
            throw GpuException("createCanvasContext 失败: JNI 调用异常（${t.message}）")
        }
        if (handle == 0L) {
            throw GpuException("createCanvasContext 失败: 无法从 Android Surface 创建画布（检查 Surface 是否有效；${w}x$h）")
        }
        return nativeCanvasContext(handle, w, h)
    }

    suspend fun createFullscreenPass(surface: Surface, width: Int, height: Int): FullscreenPass? =
        createSugar("createFullscreenPass") {
            val ctx = createCanvasContext(surface, width, height)
            val device = createSugarDevice("createFullscreenPass")
            val fmt = ctx.preferredFormat(device)
            ctx.configure(
                GPUCanvasConfiguration(
                    device = device,
                    format = fmt,
                    usage = GPUTextureUsage.RENDER_ATTACHMENT,
                    alphaMode = GPUCanvasAlphaMode.OPAQUE,
                ),
            )
            FullscreenPass(ctx, device, fmt)
        }

    suspend fun createModelPass(surface: Surface, width: Int, height: Int): ModelPass? =
        createSugar("createModelPass") {
            val ctx = createCanvasContext(surface, width, height)
            val device = createSugarDevice("createModelPass")
            val fmt = ctx.preferredFormat(device)
            ctx.configure(
                GPUCanvasConfiguration(
                    device = device,
                    format = fmt,
                    usage = GPUTextureUsage.RENDER_ATTACHMENT,
                    alphaMode = GPUCanvasAlphaMode.OPAQUE,
                ),
            )
            ModelPass(ModelPassCore(ctx, device, fmt))
        }

    private inline fun <T> createSugar(op: String, block: () -> T): T? = try {
        lastError = ""
        block()
    } catch (t: Throwable) {
        lastError = t.message ?: t.toString()
        null
    }
}

/** Historical entry: `ModelPass.create(surface, width, height)`. */
suspend fun ModelPass.Companion.create(surface: Surface, width: Int, height: Int): ModelPass? =
    AndroidSurfaces.createModelPass(surface, width, height)
