package com.jlj.kmp.wgpu

/**
 * 0.4 P3 收齐冒烟（ADR 0005）：writeBuffer → copyBufferToTexture → Sampler+View bind → 离屏采样 →
 * copyTextureToBuffer 像素断言。次入口 [runWriteTexturePath] 回归 host 上传。
 * 故意失败：缺 TEXTURE_BINDING；坏 format；坏 bytesPerRow；缺 COPY_DST。
 * Android/iOS/Ohos：`runSync` / 同步 `mapRead` **仅短样本**；H5 用 [runAsync]。
 */
object TextureSampleSample {
    fun runSync(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(
                IllegalStateException("createDevice failed (sync unavailable on H5; use runAsync)"),
            )
        return try {
            device.sampleSolidTextureAssert(upload = UploadKind.CopyBufferToTexture)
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
                val built = device.buildSampleSolidTexture(UploadKind.CopyBufferToTexture)
                built.staging.mapReadAsync { mapped ->
                    val result = runCatching {
                        val bytes = mapped.getOrThrow()
                        assertSolidCenter(bytes, SAMPLE_RT, SAMPLE_RT, textureCopyBytesPerRow(SAMPLE_RT))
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

    /** 回归：主路径改 B→T 后，仍用 `queue.writeTexture` 上传。 */
    fun runWriteTexturePath(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            device.sampleSolidTextureAssert(upload = UploadKind.WriteTexture)
            Result.success(Unit)
        } catch (t: Throwable) {
            Result.failure(t)
        } finally {
            runCatching { device.destroy() }
        }
    }

    /** 故意失败：采样源缺 TEXTURE_BINDING（提交采样 draw 应失败）。 */
    fun runFailureMissingBinding(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            runCatching { device.drawWithTextureUsage(TextureUsage.COPY_DST) }.fold(
                onSuccess = {
                    Result.failure(IllegalStateException("expected missing TEXTURE_BINDING to fail"))
                },
                onFailure = { Result.success(Unit) },
            )
        } finally {
            runCatching { device.destroy() }
        }
    }

    /** 故意失败：非法 texture format。 */
    fun runFailureBadFormat(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            runCatching {
                device.createTexture(
                    TextureDescriptor(
                        width = 8,
                        height = 8,
                        format = 99,
                        usage = TextureUsage.TEXTURE_BINDING or TextureUsage.COPY_DST,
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

    /** 故意失败：copyBufferToTexture 的 bytesPerRow 非 256 对齐（encode 期抛）。 */
    fun runFailureBadBytesPerRow(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            runCatching {
                val src = device.createTexture(
                    TextureDescriptor(
                        width = 4,
                        height = 4,
                        format = TextureFormat.RGBA8_UNORM,
                        usage = TextureUsage.TEXTURE_BINDING or TextureUsage.COPY_DST,
                    ),
                )
                val staging = device.createBuffer(
                    64L,
                    BufferUsage.COPY_SRC or BufferUsage.COPY_DST,
                )
                try {
                    val enc = device.createCommandEncoder()
                    enc.copyBufferToTexture(
                        TexelCopyBufferInfo(staging, bytesPerRow = 16),
                        TexelCopyTextureInfo(src),
                        Extent3D(4, 4, 1),
                    )
                } finally {
                    runCatching { staging.destroy() }
                    runCatching { src.destroy() }
                }
            }.fold(
                onSuccess = {
                    Result.failure(IllegalStateException("expected bad bytesPerRow to fail at encode"))
                },
                onFailure = { Result.success(Unit) },
            )
        } finally {
            runCatching { device.destroy() }
        }
    }

    /** 故意失败：目标纹理缺 COPY_DST（submit 应失败）。 */
    fun runFailureMissingCopyDst(): Result<Unit> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            runCatching {
                val srcW = 4
                val srcH = 4
                val bpr = textureCopyBytesPerRow(srcW)
                val pixels = ByteArray(bpr * srcH)
                val src = device.createTexture(
                    TextureDescriptor(
                        width = srcW,
                        height = srcH,
                        format = TextureFormat.RGBA8_UNORM,
                        usage = TextureUsage.TEXTURE_BINDING,
                    ),
                )
                val staging = device.createBuffer(
                    pixels.size.toLong(),
                    BufferUsage.COPY_SRC or BufferUsage.COPY_DST,
                )
                try {
                    device.queue.writeBuffer(staging, 0, pixels)
                    val enc = device.createCommandEncoder()
                    enc.copyBufferToTexture(
                        TexelCopyBufferInfo(staging, bytesPerRow = bpr),
                        TexelCopyTextureInfo(src),
                        Extent3D(srcW, srcH, 1),
                    )
                    device.queue.submit(enc.finish())
                } finally {
                    runCatching { staging.destroy() }
                    runCatching { src.destroy() }
                }
            }.fold(
                onSuccess = {
                    Result.failure(IllegalStateException("expected missing COPY_DST to fail"))
                },
                onFailure = { Result.success(Unit) },
            )
        } finally {
            runCatching { device.destroy() }
        }
    }
}

private enum class UploadKind {
    CopyBufferToTexture,
    WriteTexture,
}

private class SampleBuild(
    val staging: Buffer,
    private val rest: List<() -> Unit>,
) {
    fun close() {
        rest.forEach { runCatching { it() } }
        runCatching { staging.destroy() }
    }
}

private fun Device.sampleSolidTextureAssert(upload: UploadKind) {
    val built = buildSampleSolidTexture(upload)
    try {
        assertSolidCenter(built.staging.mapRead(), SAMPLE_RT, SAMPLE_RT)
    } finally {
        built.close()
    }
}

private const val SAMPLE_RT = 64

/** 最小采样提交；[srcUsage] 缺 TEXTURE_BINDING 时用于故意失败。 */
private fun Device.drawWithTextureUsage(srcUsage: Int) {
    val src = createTexture(
        TextureDescriptor(
            width = 4,
            height = 4,
            format = TextureFormat.RGBA8_UNORM,
            usage = srcUsage,
        ),
    )
    val cleanups = ArrayList<() -> Unit>()
    cleanups.add { src.destroy() }
    try {
        val bpr = textureCopyBytesPerRow(4)
        val pixels = ByteArray(bpr * 4)
        for (y in 0 until 4) {
            for (x in 0 until 4) {
                val at = y * bpr + x * 4
                pixels[at] = 0xff.toByte()
                pixels[at + 3] = 0xff.toByte()
            }
        }
        if (srcUsage and TextureUsage.COPY_DST != 0) {
            queue.writeTexture(
                TexelCopyTextureInfo(src),
                pixels,
                TexelCopyBufferLayout(bytesPerRow = bpr),
                Extent3D(4, 4, 1),
            )
        }
        val srcView = src.createView()
        cleanups.add { srcView.destroy() }
        val sampler = createSampler()
        cleanups.add { sampler.destroy() }
        val rt = createTexture(
            TextureDescriptor(
                width = 8,
                height = 8,
                format = TextureFormat.RGBA8_UNORM,
                usage = TextureUsage.RENDER_ATTACHMENT or TextureUsage.COPY_SRC,
            ),
        )
        cleanups.add { rt.destroy() }
        val rtView = rt.createView()
        cleanups.add { rtView.destroy() }
        val vs = createShaderModule(
            """
            @vertex fn vs_main(@builtin(vertex_index) vid: u32) -> @builtin(position) vec4f {
                var p = array<vec2f, 3>(vec2f(-1.0,-1.0), vec2f(3.0,-1.0), vec2f(-1.0,3.0));
                return vec4f(p[vid], 0.0, 1.0);
            }
            """.trimIndent(),
        )
        cleanups.add { vs.destroy() }
        val fs = createShaderModule(
            """
            @group(0) @binding(0) var tex: texture_2d<f32>;
            @group(0) @binding(1) var samp: sampler;
            @fragment fn fs_main() -> @location(0) vec4f {
                return textureSample(tex, samp, vec2f(0.5, 0.5));
            }
            """.trimIndent(),
        )
        cleanups.add { fs.destroy() }
        val bgl = createBindGroupLayout(
            listOf(
                BindGroupLayoutEntry(0, ShaderStage.FRAGMENT, BindGroupLayoutResource.Texture()),
                BindGroupLayoutEntry(1, ShaderStage.FRAGMENT, BindGroupLayoutResource.Sampler()),
            ),
        )
        cleanups.add { bgl.destroy() }
        val pl = createPipelineLayout(listOf(bgl))
        cleanups.add { pl.destroy() }
        val pipeline = createRenderPipeline(pl, vs, fs, TextureFormat.RGBA8_UNORM, emptyList())
        cleanups.add { pipeline.destroy() }
        val bg = createBindGroup(
            bgl,
            listOf(BindGroupEntry.texture(0, srcView), BindGroupEntry.sampler(1, sampler)),
        )
        cleanups.add { bg.destroy() }
        val enc = createCommandEncoder()
        val pass = enc.beginRenderPass(rtView)
        pass.setPipeline(pipeline)
        pass.setBindGroup(0, bg)
        pass.draw(3)
        pass.end()
        queue.submit(enc.finish())
    } finally {
        for (i in cleanups.lastIndex downTo 0) {
            runCatching { cleanups[i]() }
        }
    }
}

private fun Device.buildSampleSolidTexture(upload: UploadKind): SampleBuild {
    val srcW = 8
    val srcH = 8
    val srcBpr = textureCopyBytesPerRow(srcW)
    val pixels = ByteArray(srcBpr * srcH)
    for (y in 0 until srcH) {
        for (x in 0 until srcW) {
            val at = y * srcBpr + x * 4
            pixels[at] = 0xff.toByte()
            pixels[at + 1] = 0x00
            pixels[at + 2] = 0x00
            pixels[at + 3] = 0xff.toByte()
        }
    }
    val src = createTexture(
        TextureDescriptor(
            width = srcW,
            height = srcH,
            format = TextureFormat.RGBA8_UNORM,
            usage = TextureUsage.TEXTURE_BINDING or TextureUsage.COPY_DST,
        ),
    )
    val uploadBuf = when (upload) {
        UploadKind.CopyBufferToTexture -> {
            val buf = createBuffer(
                pixels.size.toLong(),
                BufferUsage.COPY_SRC or BufferUsage.COPY_DST,
            )
            queue.writeBuffer(buf, 0, pixels)
            buf
        }
        UploadKind.WriteTexture -> {
            queue.writeTexture(
                TexelCopyTextureInfo(src),
                pixels,
                TexelCopyBufferLayout(bytesPerRow = srcBpr),
                Extent3D(srcW, srcH, 1),
            )
            null
        }
    }
    val srcView = src.createView()
    val sampler = createSampler(
        SamplerDescriptor(
            magFilter = FilterMode.NEAREST,
            minFilter = FilterMode.NEAREST,
        ),
    )

    val rt = createTexture(
        TextureDescriptor(
            width = SAMPLE_RT,
            height = SAMPLE_RT,
            format = TextureFormat.RGBA8_UNORM,
            usage = TextureUsage.RENDER_ATTACHMENT or TextureUsage.COPY_SRC,
        ),
    )
    val rtView = rt.createView()
    val bytesPerRow = textureCopyBytesPerRow(SAMPLE_RT)
    val staging = createBuffer(
        bytesPerRow.toLong() * SAMPLE_RT,
        BufferUsage.MAP_READ or BufferUsage.COPY_DST,
    )

    val vs = createShaderModule(
        """
        struct VOut {
            @builtin(position) pos: vec4f,
            @location(0) uv: vec2f,
        };
        @vertex
        fn vs_main(@builtin(vertex_index) vid: u32) -> VOut {
            var positions = array<vec2f, 3>(
                vec2f(-1.0, -1.0),
                vec2f( 3.0, -1.0),
                vec2f(-1.0,  3.0),
            );
            var uvs = array<vec2f, 3>(
                vec2f(0.0, 1.0),
                vec2f(2.0, 1.0),
                vec2f(0.0, -1.0),
            );
            var o: VOut;
            o.pos = vec4f(positions[vid], 0.0, 1.0);
            o.uv = uvs[vid];
            return o;
        }
        """.trimIndent(),
    )
    val fs = createShaderModule(
        """
        @group(0) @binding(0) var tex: texture_2d<f32>;
        @group(0) @binding(1) var samp: sampler;
        @fragment
        fn fs_main(@location(0) uv: vec2f) -> @location(0) vec4f {
            return textureSample(tex, samp, uv);
        }
        """.trimIndent(),
    )
    val bgl = createBindGroupLayout(
        listOf(
            BindGroupLayoutEntry(0, ShaderStage.FRAGMENT, BindGroupLayoutResource.Texture()),
            BindGroupLayoutEntry(1, ShaderStage.FRAGMENT, BindGroupLayoutResource.Sampler()),
        ),
    )
    val pl = createPipelineLayout(listOf(bgl))
    val pipeline = createRenderPipeline(
        layout = pl,
        vertexModule = vs,
        fragmentModule = fs,
        colorFormat = TextureFormat.RGBA8_UNORM,
        vertexBuffers = emptyList(),
    )
    val bg = createBindGroup(
        bgl,
        listOf(
            BindGroupEntry.texture(0, srcView),
            BindGroupEntry.sampler(1, sampler),
        ),
    )

    val enc = createCommandEncoder()
    if (uploadBuf != null) {
        enc.copyBufferToTexture(
            TexelCopyBufferInfo(uploadBuf, bytesPerRow = srcBpr),
            TexelCopyTextureInfo(src),
            Extent3D(srcW, srcH, 1),
        )
    }
    val pass = enc.beginRenderPass(rtView, LoadOp.CLEAR, 0f, 0f, 0f, 1f)
    pass.setPipeline(pipeline)
    pass.setBindGroup(0, bg)
    pass.draw(3)
    pass.end()
    enc.copyTextureToBuffer(
        TexelCopyTextureInfo(rt),
        TexelCopyBufferInfo(staging, bytesPerRow = bytesPerRow),
        Extent3D(SAMPLE_RT, SAMPLE_RT, 1),
    )
    queue.submit(enc.finish())

    return SampleBuild(
        staging = staging,
        rest = listOf(
            { bg.destroy() },
            { pipeline.destroy() },
            { pl.destroy() },
            { bgl.destroy() },
            { fs.destroy() },
            { vs.destroy() },
            { sampler.destroy() },
            { srcView.destroy() },
            { src.destroy() },
            { rtView.destroy() },
            { rt.destroy() },
            { uploadBuf?.destroy() },
        ),
    )
}

private fun assertSolidCenter(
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
    if (r < 200 || g > 40 || b > 40) {
        throw IllegalStateException("center pixel not solid red rgb=($r,$g,$b)")
    }
}
