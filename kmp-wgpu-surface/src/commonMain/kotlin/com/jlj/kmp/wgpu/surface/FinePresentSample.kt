package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.LoadOp

/**
 * 0.5 P4 冒烟：宿主注入已 create 的 [GpuSurface]，清屏一帧上屏；
 * 校验 Fine↔Fullscreen 互斥与 [GpuSurface.resetDriveMode] 可切换。
 */
object FinePresentSample {
    /**
     * @param gpuSurface 宿主工厂已绑定窗口/canvas 的表面（Fullscreen Session，非 Model 分表）
     */
    fun run(gpuSurface: GpuSurface): Result<Unit> {
        return runCatching {
            // 1) Fine 清屏一帧
            val frame = gpuSurface.getCurrentTexture()
            val view = frame.createView()
            val enc = gpuSurface.surfaceDevice.createCommandEncoder()
            val pass = enc.beginRenderPass(
                view,
                loadOp = LoadOp.CLEAR,
                clearR = 0.15f,
                clearG = 0.45f,
                clearB = 0.85f,
                clearA = 1f,
            )
            pass.end()
            gpuSurface.surfaceDevice.queue.submit(enc.finish())
            view.destroy()
            gpuSurface.present(frame)

            // 2) 未 reset：Fullscreen tick 须失败
            val sugar = FullscreenPass(gpuSurface)
            sugar.setPlaying(true)
            if (sugar.tick(1f / 60f)) {
                throw IllegalStateException("expected FullscreenPass.tick to fail under FinePresent mode")
            }

            // 3) reset 后糖 tick 须成功（无片元 → 清屏）
            gpuSurface.resetDriveMode()
            if (!sugar.tick(1f / 60f)) {
                throw IllegalStateException(
                    "expected FullscreenPass.tick after resetDriveMode; err=${sugar.lastErrorMessage()}",
                )
            }

            // 4) 糖模式下 Fine 须失败；再 reset 后 Fine 可再进
            val fineBlocked = runCatching { gpuSurface.getCurrentTexture() }.isFailure
            if (!fineBlocked) {
                throw IllegalStateException("expected getCurrentTexture to fail under FullscreenSugar")
            }
            gpuSurface.resetDriveMode()
            val frame2 = gpuSurface.getCurrentTexture()
            val view2 = frame2.createView()
            val enc2 = gpuSurface.surfaceDevice.createCommandEncoder()
            enc2.beginRenderPass(view2, loadOp = LoadOp.CLEAR, clearR = 0.1f, clearG = 0.1f, clearB = 0.1f).end()
            gpuSurface.surfaceDevice.queue.submit(enc2.finish())
            view2.destroy()
            gpuSurface.present(frame2)
            gpuSurface.resetDriveMode()
        }
    }
}
