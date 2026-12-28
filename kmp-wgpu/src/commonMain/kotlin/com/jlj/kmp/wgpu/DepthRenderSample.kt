package com.jlj.kmp.wgpu

/**
 * 0.7 冒烟：离屏双三角不同 clip-z + DEPTH24_PLUS，远绿先画、近红后画；
 * 中心像素须为红（depth LESS 近处胜出）。
 * Android/iOS/Ohos：`runSync` 仅适合短样本；H5 必须 [runAsync]。
 */
object DepthRenderSample {
    private const val W = 64
    private const val H = 64

    fun runSync(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(
                IllegalStateException("createDevice failed (sync unavailable on H5; use runAsync)"),
            )
        return try {
            device.renderDepthOcclusionAssert()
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
                val built = device.buildDepthOcclusion()
                built.staging.mapReadAsync { mapped ->
                    val result = runCatching {
                        val bytes = mapped.getOrThrow()
                        assertCenterIsNearRed(bytes, W, H, textureCopyBytesPerRow(W))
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

    /** 故意失败：非法 depth format。 */
    fun runFailurePath(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            val vs = device.createShaderModule(
                "@vertex fn vs_main() -> @builtin(position) vec4f { return vec4f(0.0); }",
            )
            val fs = device.createShaderModule(
                "@fragment fn fs_main() -> @location(0) vec4f { return vec4f(1.0); }",
            )
            val pl = device.createPipelineLayout()
            runCatching {
                device.createRenderPipeline(
                    layout = pl,
                    vertexModule = vs,
                    fragmentModule = fs,
                    colorFormat = TextureFormat.RGBA8_UNORM,
                    vertexBuffers = emptyList(),
                    depthStencil = DepthStencilState(format = 99),
                )
            }.fold(
                onSuccess = {
                    runCatching { it.destroy() }
                    Result.failure(IllegalStateException("expected createRenderPipeline to reject bad depth format"))
                },
                onFailure = { Result.success(Unit) },
            ).also {
                runCatching { pl.destroy() }
                runCatching { fs.destroy() }
                runCatching { vs.destroy() }
            }
        } finally {
            runCatching { device.destroy() }
        }
    }
}

private class DepthBuild(
    val staging: Buffer,
    private val rest: List<() -> Unit>,
) {
    fun close() {
        rest.forEach { runCatching { it() } }
        runCatching { staging.destroy() }
    }
}

private fun Device.renderDepthOcclusionAssert() {
    val built = buildDepthOcclusion()
    try {
        val bytes = built.staging.mapRead()
        assertCenterIsNearRed(bytes, 64, 64)
    } finally {
        built.close()
    }
}

private fun Device.buildDepthOcclusion(): DepthBuild {
    val w = 64
    val h = 64
    // xyz + rgba；远绿 z=0.75，近红 z=0.25；覆盖中心的大三角
    val farGreen = floatArrayOf(
        -1f, -1f, 0.75f, 0f, 1f, 0f, 1f,
        1f, -1f, 0.75f, 0f, 1f, 0f, 1f,
        0f, 1f, 0.75f, 0f, 1f, 0f, 1f,
    )
    val nearRed = floatArrayOf(
        -1f, -1f, 0.25f, 1f, 0f, 0f, 1f,
        1f, -1f, 0.25f, 1f, 0f, 0f, 1f,
        0f, 1f, 0.25f, 1f, 0f, 0f, 1f,
    )
    val indices = shortArrayOf(0, 1, 2)

    fun packFloats(src: FloatArray): ByteArray {
        val out = ByteArray(src.size * 4)
        for (i in src.indices) {
            writeLeU32(out, i * 4, src[i].toRawBits())
        }
        return out
    }

    val farBytes = packFloats(farGreen)
    val nearBytes = packFloats(nearRed)
    val indexBytes = ByteArray(indices.size * 2)
    for (i in indices.indices) {
        val v = indices[i].toInt() and 0xffff
        indexBytes[i * 2] = (v and 0xff).toByte()
        indexBytes[i * 2 + 1] = ((v ushr 8) and 0xff).toByte()
    }

    val colorTex = createTexture(
        TextureDescriptor(
            width = w,
            height = h,
            format = TextureFormat.RGBA8_UNORM,
            usage = TextureUsage.RENDER_ATTACHMENT or TextureUsage.COPY_SRC,
        ),
    )
    val colorView = colorTex.createView()
    val depthTex = createTexture(
        TextureDescriptor(
            width = w,
            height = h,
            format = TextureFormat.DEPTH24_PLUS,
            usage = TextureUsage.RENDER_ATTACHMENT,
        ),
    )
    val depthView = depthTex.createView()

    val vbFar = createBuffer(farBytes.size.toLong(), BufferUsage.VERTEX or BufferUsage.COPY_DST)
    val vbNear = createBuffer(nearBytes.size.toLong(), BufferUsage.VERTEX or BufferUsage.COPY_DST)
    val ib = createBuffer(indexBytes.size.toLong(), BufferUsage.INDEX or BufferUsage.COPY_DST)
    val bytesPerRow = textureCopyBytesPerRow(w)
    val staging = createBuffer(
        bytesPerRow.toLong() * h,
        BufferUsage.MAP_READ or BufferUsage.COPY_DST,
    )
    queue.writeBuffer(vbFar, 0L, farBytes)
    queue.writeBuffer(vbNear, 0L, nearBytes)
    queue.writeBuffer(ib, 0L, indexBytes)

    val vs = createShaderModule(
        """
        struct VOut {
            @builtin(position) pos: vec4f,
            @location(0) color: vec4f,
        };
        @vertex
        fn vs_main(@location(0) position: vec3f, @location(1) color: vec4f) -> VOut {
            var o: VOut;
            o.pos = vec4f(position.xy, position.z, 1.0);
            o.color = color;
            return o;
        }
        """.trimIndent(),
    )
    val fs = createShaderModule(
        """
        @fragment
        fn fs_main(@location(0) color: vec4f) -> @location(0) vec4f {
            return color;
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
                arrayStride = 28,
                attributes = listOf(
                    VertexAttribute(0, VertexFormat.FLOAT32X3, 0),
                    VertexAttribute(1, VertexFormat.FLOAT32X4, 12),
                ),
            ),
        ),
        depthStencil = DepthStencilState(
            format = TextureFormat.DEPTH24_PLUS,
            depthCompare = CompareFunction.LESS,
            depthWriteEnabled = true,
        ),
    )

    val enc = createCommandEncoder()
    val pass = enc.beginRenderPass(
        colorView,
        LoadOp.CLEAR,
        0f,
        0f,
        0f,
        1f,
        depthStencilView = depthView,
        clearDepth = 1f,
    )
    pass.setPipeline(pipeline)
    pass.setIndexBuffer(ib, IndexFormat.UINT16)
    // 先远后近：无 depth 时近红会盖绿；有 depth 时近红仍胜（LESS）
    pass.setVertexBuffer(0, vbFar)
    pass.drawIndexed(3)
    pass.setVertexBuffer(0, vbNear)
    pass.drawIndexed(3)
    pass.end()
    enc.copyTextureToBuffer(
        TexelCopyTextureInfo(colorTex),
        TexelCopyBufferInfo(staging, bytesPerRow = bytesPerRow),
        Extent3D(w, h, 1),
    )
    queue.submit(enc.finish())

    return DepthBuild(
        staging = staging,
        rest = listOf(
            { pipeline.destroy() },
            { pl.destroy() },
            { fs.destroy() },
            { vs.destroy() },
            { ib.destroy() },
            { vbNear.destroy() },
            { vbFar.destroy() },
            { depthView.destroy() },
            { depthTex.destroy() },
            { colorView.destroy() },
            { colorTex.destroy() },
        ),
    )
}

private fun assertCenterIsNearRed(
    rgba: ByteArray,
    width: Int,
    height: Int,
    bytesPerRow: Int = textureCopyBytesPerRow(width),
) {
    require(bytesPerRow % 256 == 0) { "bytesPerRow must be 256-aligned" }
    require(rgba.size >= bytesPerRow * height) { "rgba too small: ${rgba.size}" }
    val cx = width / 2
    val cy = height / 2
    val at = cy * bytesPerRow + cx * 4
    val r = rgba[at].toInt() and 0xff
    val g = rgba[at + 1].toInt() and 0xff
    val b = rgba[at + 2].toInt() and 0xff
    // 近红胜出：R 主导，G 应明显更低（否则远绿盖住或无 depth）
    if (r < 180 || g > 80 || b > 80) {
        throw IllegalStateException(
            "center expected near-red rgb=($r,$g,$b); depth occlusion likely failed",
        )
    }
}
