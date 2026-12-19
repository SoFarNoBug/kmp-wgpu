package com.jlj.kmp.wgpu

/**
 * P1 冒烟：不用 ComputeReadback 糖，细 API 复现 `out[i] = in[i] * 2`。
 * H5 请用 [runAsync]（无同步 mapRead）。
 */
object ComputePipelineSample {
    fun runSync(input: FloatArray = floatArrayOf(1f, 2f, 3f, 4f)): Result<FloatArray> {
        val device = createDevice(emptySet())
            ?: return Result.failure(
                IllegalStateException("createDevice failed (sync unavailable on H5; use runAsync)"),
            )
        return try {
            Result.success(
                device.runStorageDouble(
                    COMPUTE_SAMPLE_DOUBLE_WGSL,
                    input,
                    ((input.size + 63) / 64).coerceAtLeast(1),
                ),
            )
        } catch (t: Throwable) {
            Result.failure(t)
        } finally {
            runCatching { device.destroy() }
        }
    }

    fun runAsync(
        input: FloatArray = floatArrayOf(1f, 2f, 3f, 4f),
        onDone: (Result<FloatArray>) -> Unit,
    ) {
        createDeviceAsync(emptySet()) { created ->
            val device = created.getOrElse {
                onDone(Result.failure(it))
                return@createDeviceAsync
            }
            device.runStorageDoubleAsync(
                COMPUTE_SAMPLE_DOUBLE_WGSL,
                input,
                ((input.size + 63) / 64).coerceAtLeast(1),
            ) { result ->
                runCatching { device.destroy() }
                onDone(result)
            }
        }
    }
}

internal fun Device.runStorageDouble(wgsl: String, input: FloatArray, workgroups: Int): FloatArray {
    val built = buildStorageDouble(wgsl, input, workgroups)
    return try {
        built.staging.mapRead().toFloatArrayLe()
    } finally {
        built.close()
    }
}

internal fun Device.runStorageDoubleAsync(
    wgsl: String,
    input: FloatArray,
    workgroups: Int,
    onDone: (Result<FloatArray>) -> Unit,
) {
    val built = try {
        buildStorageDouble(wgsl, input, workgroups)
    } catch (t: Throwable) {
        onDone(Result.failure(t))
        return
    }
    built.staging.mapReadAsync { mapped ->
        val result = mapped.map { it.toFloatArrayLe() }
        built.close()
        onDone(result)
    }
}

private class StorageDoubleBuild(
    val staging: Buffer,
    private val rest: List<() -> Unit>,
) {
    fun close() {
        rest.forEach { runCatching { it() } }
        runCatching { staging.destroy() }
    }
}

private fun Device.buildStorageDouble(
    wgsl: String,
    input: FloatArray,
    workgroups: Int,
): StorageDoubleBuild {
    if (input.isEmpty()) throw IllegalArgumentException("empty input")
    val bytes = input.toLeBytes()
    val n = bytes.size.toLong()
    val inputBuf = createBuffer(n, BufferUsage.STORAGE or BufferUsage.COPY_DST)
    val outputBuf = createBuffer(n, BufferUsage.STORAGE or BufferUsage.COPY_SRC)
    val staging = createBuffer(n, BufferUsage.MAP_READ or BufferUsage.COPY_DST)
    val module = createShaderModule(wgsl)
    val bgl = createBindGroupLayout(
        listOf(
            BindGroupLayoutEntry(
                0,
                ShaderStage.COMPUTE,
                BindGroupLayoutResource.Buffer(BufferBindingType.STORAGE_READ_ONLY),
            ),
            BindGroupLayoutEntry(
                1,
                ShaderStage.COMPUTE,
                BindGroupLayoutResource.Buffer(BufferBindingType.STORAGE_READ_WRITE),
            ),
        ),
    )
    val pl = createPipelineLayout(listOf(bgl))
    val pipeline = createComputePipeline(pl, module, "main")
    val bg = createBindGroup(
        bgl,
        listOf(
            BindGroupEntry.buffer(0, inputBuf),
            BindGroupEntry.buffer(1, outputBuf),
        ),
    )
    queue.writeBuffer(inputBuf, 0L, bytes)
    val encoder = createCommandEncoder()
    val pass = encoder.beginComputePass()
    pass.setPipeline(pipeline)
    pass.setBindGroup(0, bg)
    pass.dispatchWorkgroups(workgroups.coerceAtLeast(1), 1, 1)
    pass.end()
    encoder.copyBufferToBuffer(outputBuf, staging, n)
    queue.submit(encoder.finish())
    return StorageDoubleBuild(
        staging = staging,
        rest = listOf(
            { bg.destroy() },
            { pipeline.destroy() },
            { pl.destroy() },
            { bgl.destroy() },
            { module.destroy() },
            { outputBuf.destroy() },
            { inputBuf.destroy() },
        ),
    )
}
