package com.jlj.kmp.wgpu

/**
 * P2 冒烟：离屏索引三角 → copyTextureToBuffer → mapRead，中心像素近似断言。
 * Android/iOS/Ohos：`runSync` 仅适合短样本（同步 map/block_on）；大 RT / 冷启动用 [runAsync]。
 * H5 必须 [runAsync]。
 */
object RenderPipelineSample {
    private const val W = 64
    private const val H = 64

    fun runSync(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(
                IllegalStateException("createDevice failed (sync unavailable on H5; use runAsync)"),
            )
        return try {
            device.renderIndexedTriangleAssert()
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
                val built = device.buildIndexedTriangle()
                built.staging.mapReadAsync { mapped ->
                    val result = runCatching {
                        val bytes = mapped.getOrThrow()
                        assertCenterPixel(bytes, W, H, textureCopyBytesPerRow(W))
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

    /** 故意失败：非法 texture format。 */
    fun runFailurePath(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            runCatching {
                device.createTexture(
                    TextureDescriptor(
                        width = 8,
                        height = 8,
                        format = 99,
                        usage = TextureUsage.RENDER_ATTACHMENT,
                    ),
                )
            }.fold(
                onSuccess = {
                    runCatching { it.destroy() }
                    Result.failure(IllegalStateException("expected createTexture to reject bad format"))
                },
                onFailure = { Result.success(Unit) },
            )
        } finally {
            runCatching { device.destroy() }
        }
    }
}

private class TriangleBuild(
    val staging: Buffer,
    private val rest: List<() -> Unit>,
) {
    fun close() {
        rest.forEach { runCatching { it() } }
        runCatching { staging.destroy() }
    }
}

private fun Device.renderIndexedTriangleAssert() {
    val built = buildIndexedTriangle()
    try {
        val bytes = built.staging.mapRead()
        assertCenterPixel(bytes, 64, 64)
    } finally {
        built.close()
    }
}

private fun Device.buildIndexedTriangle(): TriangleBuild {
    val w = 64
    val h = 64
    // pos xy + color rgba；覆盖中心的大三角
    val verts = floatArrayOf(
        -1f, -1f, 1f, 0f, 0f, 1f,
        1f, -1f, 0f, 1f, 0f, 1f,
        0f, 1f, 0f, 0f, 1f, 1f,
    )
    val indices = shortArrayOf(0, 1, 2)
    val vertBytes = ByteArray(verts.size * 4)
    for (i in verts.indices) {
        writeLeU32(vertBytes, i * 4, verts[i].toRawBits())
    }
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
    val vb = createBuffer(vertBytes.size.toLong(), BufferUsage.VERTEX or BufferUsage.COPY_DST)
    val ib = createBuffer(indexBytes.size.toLong(), BufferUsage.INDEX or BufferUsage.COPY_DST)
    val bytesPerRow = textureCopyBytesPerRow(w)
    val staging = createBuffer(
        (bytesPerRow.toLong() * h),
        BufferUsage.MAP_READ or BufferUsage.COPY_DST,
    )
    queue.writeBuffer(vb, 0L, vertBytes)
    queue.writeBuffer(ib, 0L, indexBytes)

    val vs = createShaderModule(
        """
        struct VOut {
            @builtin(position) pos: vec4f,
            @location(0) color: vec4f,
        };
        @vertex
        fn vs_main(@location(0) position: vec2f, @location(1) color: vec4f) -> VOut {
            var o: VOut;
            o.pos = vec4f(position, 0.0, 1.0);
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
                arrayStride = 24,
                attributes = listOf(
                    VertexAttribute(0, VertexFormat.FLOAT32X2, 0),
                    VertexAttribute(1, VertexFormat.FLOAT32X4, 8),
                ),
            ),
        ),
    )

    val enc = createCommandEncoder()
    val pass = enc.beginRenderPass(view, LoadOp.CLEAR, 0f, 0f, 0f, 1f)
    pass.setPipeline(pipeline)
    pass.setVertexBuffer(0, vb)
    pass.setIndexBuffer(ib, IndexFormat.UINT16)
    pass.drawIndexed(3)
    pass.end()
    enc.copyTextureToBuffer(
        TexelCopyTextureInfo(tex),
        TexelCopyBufferInfo(staging, bytesPerRow = bytesPerRow),
        Extent3D(w, h, 1),
    )
    queue.submit(enc.finish())

    return TriangleBuild(
        staging = staging,
        rest = listOf(
            { pipeline.destroy() },
            { pl.destroy() },
            { fs.destroy() },
            { vs.destroy() },
            { ib.destroy() },
            { vb.destroy() },
            { view.destroy() },
            { tex.destroy() },
        ),
    )
}

private fun assertCenterPixel(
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
    // 三角覆盖中心；插值色应非纯黑
    if (r + g + b < 40) {
        throw IllegalStateException("center pixel too dark rgb=($r,$g,$b); triangle likely missing")
    }
}
