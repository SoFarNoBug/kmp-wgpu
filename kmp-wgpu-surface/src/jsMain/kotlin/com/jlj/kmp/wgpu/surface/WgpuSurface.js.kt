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
import org.w3c.dom.HTMLCanvasElement

/** H5 entry points + sugar factories for the 0.9 IDL wasm runtime (canvas element). */
object JsSurfaces {
    private var lastError: String = ""

    fun lastCreateError(): String = lastError

    fun createCanvasContext(canvas: HTMLCanvasElement, width: Int, height: Int): GPUCanvasContext {
        if (!GPU.isAvailable()) {
            throw GpuException("createCanvasContext 失败: 0.9 wasm 运行时不可用（${GPU.blockedMessage()}）")
        }
        val w = width.coerceAtLeast(1)
        val h = height.coerceAtLeast(1)
        val handle = js("(function(c,w,h){ return (window.__kmpWgpu && window.__kmpWgpu.idlCanvasCreate) ? window.__kmpWgpu.idlCanvasCreate(c,w,h) : 0; })")
            .unsafeCast<(HTMLCanvasElement, Int, Int) -> Double>()(canvas, w, h).toLong()
        if (handle == 0L) {
            throw GpuException("createCanvasContext 失败: 无法从 canvas 创建画布（检查 canvas 已挂载，尺寸 ${w}x$h）")
        }
        return nativeCanvasContext(handle, w, h)
    }

    suspend fun createFullscreenPass(canvas: HTMLCanvasElement, width: Int, height: Int): FullscreenPass? =
        createSugar {
            val ctx = createCanvasContext(canvas, width, height)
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

    suspend fun createModelPass(canvas: HTMLCanvasElement, width: Int, height: Int): ModelPass? =
        createSugar {
            val ctx = createCanvasContext(canvas, width, height)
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

suspend fun ModelPass.Companion.create(canvas: HTMLCanvasElement, width: Int, height: Int): ModelPass? =
    JsSurfaces.createModelPass(canvas, width, height)
