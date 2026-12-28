package com.jlj.kmp.wgpu

/**
 * 0.7 冒烟：Vertex step 三角 mesh + Instance step float32x2 偏移（N=2）；
 * 离屏 RT 上两实例覆盖不同区域，抽样两像素非黑。
 * Android/iOS/Ohos：`runSync` 仅适合短样本；H5 必须 [runAsync]。
 */
object InstanceDrawSample {
    private const val W = 64
    private const val H = 64
    private const val INSTANCE_COUNT = 2

    fun runSync(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(
                IllegalStateException("createDevice failed (sync unavailable on H5; use runAsync)"),
            )
        return try {
            device.renderInstanceDrawAssert()
            Result.success(Unit)
        } catch (t: Throwable) {
            Result.failure(t)
        } finally {
            runCatching { device.destroy() }
        }
    }

    fun runAsync(onDone: (Result<Unit>) -> Unit) {
        createDeviceAsync(emptySet()) { created ->
            val device = created.getOrElse {
                onDone(Result.failure(it))
                return@createDeviceAsync
            }
            try {
                val built = device.buildInstanceDraw()
                built.staging.mapReadAsync { mapped ->
                    val result = runCatching {
                        val bytes = mapped.getOrThrow()
                        assertTwoInstancePixels(bytes, W, H, textureCopyBytesPerRow(W))
                    }
                    built.close()
                    runCatching { device.destroy() }
                    onDone(result)
                }
            } catch (t: Throwable) {
                runCatching { device.destroy() }
                onDone(Result.failure(t))
            }
        }
    }
}

private class InstanceBuild(
    val staging: Buffer,
    private val rest: List<() -> Unit>,
) {
    fun close() {
        rest.forEach { runCatching { it() } }
        runCatching { staging.destroy() }
    }
}

private fun Device.renderInstanceDrawAssert() {
    val built = buildInstanceDraw()
    try {
        val bytes = built.staging.mapRead()
        assertTwoInstancePixels(bytes, 64, 64)
    } finally {
        built.close()
    }
}

private fun Device.buildInstanceDraw(): InstanceBuild {
    val w = 64
    val h = 64
    // 小三角（clip 约 0.4 边长），经 instance offset 分别移到左下 / 右上
    val mesh = floatArrayOf(
        -0.2f, -0.2f,
        0.2f, -0.2f,
        0f, 0.2f,
    )
    // instance 0 → 左下（采样约 16,48）；instance 1 → 右上（采样约 48,16）
    val instances = floatArrayOf(
        -0.5f, -0.5f,
        0.5f, 0.5f,
    )
    val indices = shortArrayOf(0, 1, 2)

    fun packFloats(src: FloatArray): ByteArray {
        val out = ByteArray(src.size * 4)
        for (i in src.indices) {
            writeLeU32(out, i * 4, src[i].toRawBits())
        }
        return out
    }

    val meshBytes = packFloats(mesh)
    val instBytes = packFloats(instances)
    val indexBytes = ByteArray(indices.size * 2)
    for (i in indices.indices) {
        val v = indices[i].toInt() and 0xffff
        indexBytes[i * 2] = (v and 0xff).toByte()
        indexBytes[i * 2 + 1] = ((v ushr 8) and 0xff).toByte()
    }

    val tex = createTexture(
        TextureDescriptor(
            width = w,
            height = h,
            format = TextureFormat.RGBA8_UNORM,
            usage = TextureUsage.RENDER_ATTACHMENT or TextureUsage.COPY_SRC,
        ),
    )
    val view = tex.createView()
    val vb = createBuffer(meshBytes.size.toLong(), BufferUsage.VERTEX or BufferUsage.COPY_DST)
    val ibInst = createBuffer(instBytes.size.toLong(), BufferUsage.VERTEX or BufferUsage.COPY_DST)
    val ib = createBuffer(indexBytes.size.toLong(), BufferUsage.INDEX or BufferUsage.COPY_DST)
    val bytesPerRow = textureCopyBytesPerRow(w)
    val staging = createBuffer(
        bytesPerRow.toLong() * h,
        BufferUsage.MAP_READ or BufferUsage.COPY_DST,
    )
    queue.writeBuffer(vb, 0L, meshBytes)
    queue.writeBuffer(ibInst, 0L, instBytes)
    queue.writeBuffer(ib, 0L, indexBytes)

    val vs = createShaderModule(
        """
        @vertex
        fn vs_main(
            @location(0) position: vec2f,
            @location(1) offset: vec2f,
        ) -> @builtin(position) vec4f {
            return vec4f(position + offset, 0.0, 1.0);
        }
        """.trimIndent(),
    )
    val fs = createShaderModule(
        """
        @fragment
        fn fs_main() -> @location(0) vec4f {
            return vec4f(1.0, 0.4, 0.1, 1.0);
        }
        """.trimIndent(),
    )
    val pl = createPipelineLayout()
    val pipeline = createRenderPipeline(
        layout = pl,
        vertexModule = vs,
        fragmentModule = fs,
        colorFormat = TextureFormat.RGBA8_UNORM,
        vertexBuffers = listOf(
            VertexBufferLayout(
                arrayStride = 8,
                attributes = listOf(
                    VertexAttribute(0, VertexFormat.FLOAT32X2, 0),
                ),
                stepMode = VertexStepMode.VERTEX,
            ),
            VertexBufferLayout(
                arrayStride = 8,
                attributes = listOf(
                    VertexAttribute(1, VertexFormat.FLOAT32X2, 0),
                ),
                stepMode = VertexStepMode.INSTANCE,
            ),
        ),
    )

    val enc = createCommandEncoder()
    val pass = enc.beginRenderPass(view, LoadOp.CLEAR, 0f, 0f, 0f, 1f)
    pass.setPipeline(pipeline)
    pass.setVertexBuffer(0, vb)
    pass.setVertexBuffer(1, ibInst)
    pass.setIndexBuffer(ib, IndexFormat.UINT16)
    pass.drawIndexed(3, instanceCount = 2)
    pass.end()
    enc.copyTextureToBuffer(
        TexelCopyTextureInfo(tex),
        TexelCopyBufferInfo(staging, bytesPerRow = bytesPerRow),
        Extent3D(w, h, 1),
    )
    queue.submit(enc.finish())

    return InstanceBuild(
        staging = staging,
        rest = listOf(
            { pipeline.destroy() },
            { pl.destroy() },
            { fs.destroy() },
            { vs.destroy() },
            { ib.destroy() },
            { ibInst.destroy() },
            { vb.destroy() },
            { view.destroy() },
            { tex.destroy() },
        ),
    )
}

/**
 * 左下 / 右上各取一像素；两处都应非黑（两实例都画上）。
 * clip → 像素粗算：x_ndc=-0.5 → ~16，y_ndc=-0.5 → ~48（y 向下）。
 */
private fun assertTwoInstancePixels(
    rgba: ByteArray,
    width: Int,
    height: Int,
    bytesPerRow: Int = textureCopyBytesPerRow(width),
) {
    require(bytesPerRow % 256 == 0) { "bytesPerRow must be 256-aligned" }
    require(rgba.size >= bytesPerRow * height) { "rgba too small: ${rgba.size}" }

    fun lumaAt(px: Int, py: Int): Int {
        val at = py * bytesPerRow + px * 4
        val r = rgba[at].toInt() and 0xff
        val g = rgba[at + 1].toInt() and 0xff
        val b = rgba[at + 2].toInt() and 0xff
        return r + g + b
    }

    // 实例中心附近：左下 ~(16,48)、右上 ~(48,16)；略扩邻域防栅格误差
    fun anyLit(cx: Int, cy: Int): Boolean {
        for (dy in -4..4) {
            for (dx in -4..4) {
                val x = (cx + dx).coerceIn(0, width - 1)
                val y = (cy + dy).coerceIn(0, height - 1)
                if (lumaAt(x, y) >= 40) return true
            }
        }
        return false
    }

    val leftLit = anyLit(16, 48)
    val rightLit = anyLit(48, 16)
    if (!leftLit || !rightLit) {
        throw IllegalStateException(
            "instance pixels missing: leftLit=$leftLit rightLit=$rightLit; instancing likely failed",
        )
    }
}
