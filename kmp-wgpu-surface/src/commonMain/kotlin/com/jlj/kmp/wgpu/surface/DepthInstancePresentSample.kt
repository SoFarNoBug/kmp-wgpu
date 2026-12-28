package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.LoadOp

/**
 * 0.7 Present 冒烟：连续两帧 Fine clear（不同色）+ Fine↔Fullscreen 互斥 /
 * [GpuSurface.resetDriveMode] 糖校验，对齐 [FinePresentSample] 互斥模式。
 *
 * 完整 depth 遮挡由离屏 [com.jlj.kmp.wgpu.DepthRenderSample] 覆盖；
 * SurfaceDevice 未必能建 depth 纹理，此处不强制 depth attachment。
 */
object DepthInstancePresentSample {
    /**
     * @param gpuSurface 宿主工厂已绑定窗口/canvas 的表面（Fullscreen Session，非 Model 分表）
     */
    fun run(gpuSurface: GpuSurface): Result<Unit> {
        return runCatching {
            // 1) Fine 清屏第一帧（偏蓝）
            val frame1 = gpuSurface.getCurrentTexture()
            val view1 = frame1.createView()
            val enc1 = gpuSurface.surfaceDevice.createCommandEncoder()
            enc1.beginRenderPass(
                view1,
                loadOp = LoadOp.CLEAR,
                clearR = 0.1f,
                clearG = 0.35f,
                clearB = 0.9f,
                clearA = 1f,
            ).end()
            gpuSurface.surfaceDevice.queue.submit(enc1.finish())
            view1.destroy()
            gpuSurface.present(frame1)

            // 2) Fine 清屏第二帧（偏橙）——多帧 Fine Present
            val frame2 = gpuSurface.getCurrentTexture()
            val view2 = frame2.createView()
            val enc2 = gpuSurface.surfaceDevice.createCommandEncoder()
            enc2.beginRenderPass(
                view2,
                loadOp = LoadOp.CLEAR,
                clearR = 0.9f,
                clearG = 0.4f,
                clearB = 0.1f,
                clearA = 1f,
            ).end()
            gpuSurface.surfaceDevice.queue.submit(enc2.finish())
            view2.destroy()
            gpuSurface.present(frame2)

            // 3) 未 reset：Fullscreen tick 须失败
            val sugar = FullscreenPass(gpuSurface)
            sugar.setPlaying(true)
            if (sugar.tick(1f / 60f)) {
                throw IllegalStateException("expected FullscreenPass.tick to fail under FinePresent mode")
            }

            // 4) reset 后糖 tick 须成功（无片元 → 清屏）
            gpuSurface.resetDriveMode()
            if (!sugar.tick(1f / 60f)) {
                throw IllegalStateException(
                    "expected FullscreenPass.tick after resetDriveMode; err=${sugar.lastErrorMessage()}",
                )
            }

            // 5) 糖模式下 Fine 须失败；再 reset 后 Fine 可再进
            val fineBlocked = runCatching { gpuSurface.getCurrentTexture() }.isFailure
            if (!fineBlocked) {
                throw IllegalStateException("expected getCurrentTexture to fail under FullscreenSugar")
            }
            gpuSurface.resetDriveMode()
            val frame3 = gpuSurface.getCurrentTexture()
            val view3 = frame3.createView()
            val enc3 = gpuSurface.surfaceDevice.createCommandEncoder()
            enc3.beginRenderPass(view3, loadOp = LoadOp.CLEAR, clearR = 0.05f, clearG = 0.05f, clearB = 0.05f).end()
            gpuSurface.surfaceDevice.queue.submit(enc3.finish())
            view3.destroy()
            gpuSurface.present(frame3)
            gpuSurface.resetDriveMode()
        }
    }
}
