@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu.surface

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
import com.jlj.kmp.wgpu.nativeCanvasFromMetalLayer
import kotlinx.cinterop.COpaquePointer
import kotlinx.cinterop.ExperimentalForeignApi

/** iOS window entry points + sugar factories for the 0.9 IDL runtime (CAMetalLayer*). */
object IosSurfaces {
    private var lastError: String = ""

    fun lastCreateError(): String = lastError

    fun createCanvasContext(metalLayer: COpaquePointer?, width: Int, height: Int): GPUCanvasContext {
        if (!GPU.isAvailable()) {
            throw GpuException("createCanvasContext 失败: 0.9 运行时不可用（${GPU.blockedMessage()}）")
        }
        if (metalLayer == null) throw GpuException("createCanvasContext 失败: metalLayer 为空（传入 CAMetalLayer*）")
        val w = width.coerceAtLeast(1)
        val h = height.coerceAtLeast(1)
        val handle = nativeCanvasFromMetalLayer(metalLayer, w, h)
        if (handle == 0L) {
            throw GpuException("createCanvasContext 失败: 无法从 CAMetalLayer 创建画布（${w}x$h）")
        }
        return nativeCanvasContext(handle, w, h)
    }

    suspend fun createFullscreenPass(metalLayer: COpaquePointer?, width: Int, height: Int): FullscreenPass? =
        createSugar {
            val ctx = createCanvasContext(metalLayer, width, height)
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

    suspend fun createModelPass(metalLayer: COpaquePointer?, width: Int, height: Int): ModelPass? =
        createSugar {
            val ctx = createCanvasContext(metalLayer, width, height)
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

    private inline fun <T> createSugar(block: () -> T): T? = try {
        lastError = ""
        block()
    } catch (t: Throwable) {
        lastError = t.message ?: t.toString()
        null
    }
}

suspend fun ModelPass.Companion.create(metalLayer: COpaquePointer?, width: Int, height: Int): ModelPass? =
    IosSurfaces.createModelPass(metalLayer, width, height)
