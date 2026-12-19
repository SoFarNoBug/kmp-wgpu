package com.jlj.kmp.wgpu

/**
 * P5 / ADR 0007 冒烟：读 availableFeatures / features / limits；
 * 故意超 maxBufferSize / maxTextureDimension2D，断言文案含 `limits exceeded`。
 * H5 请用 [runAsync]。
 */
object DeviceCapsSample {
    fun runSync(): Result<String> {
        val device = createDevice(emptySet())
            ?: return Result.failure(
                IllegalStateException("createDevice failed (sync unavailable on H5; use runAsync)"),
            )
        return try {
            runOnDevice(device)
        } finally {
            runCatching { device.destroy() }
        }
    }

    fun runAsync(onDone: (Result<String>) -> Unit) {
        createDeviceAsync(emptySet()) { created ->
            val device = created.getOrElse {
                onDone(Result.failure(it))
                return@createDeviceAsync
            }
            try {
                onDone(runOnDevice(device))
            } finally {
                runCatching { device.destroy() }
            }
        }
    }

    fun runFailureOverBufferSize(): Result<String> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            device.ensureOwnerThread()
            val lim = device.limits.maxBufferSize
            val over = if (lim == Long.MAX_VALUE) lim else lim + 1L
            runCatching {
                device.createBuffer(sizeBytes = over, usage = BufferUsage.COPY_DST)
            }.fold(
                onSuccess = {
                    runCatching { it.destroy() }
                    Result.failure(IllegalStateException("expected limits exceeded for buffer"))
                },
                onFailure = { t ->
                    val msg = t.message.orEmpty()
                    if (msg.contains("limits exceeded") && msg.contains("maxBufferSize")) {
                        Result.success("ok limits exceeded maxBufferSize")
                    } else {
                        Result.failure(IllegalStateException("unexpected error: $msg"))
                    }
                },
            )
        } finally {
            runCatching { device.destroy() }
        }
    }

    fun runFailureOverTextureSize(): Result<String> {
        val device = createDevice(emptySet())
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        return try {
            device.ensureOwnerThread()
            val lim = device.limits.maxTextureDimension2D
            val over = if (lim == Int.MAX_VALUE) lim else lim + 1
            runCatching {
                device.createTexture(
                    TextureDescriptor(
                        width = over,
                        height = 1,
                        format = TextureFormat.RGBA8_UNORM,
                        usage = TextureUsage.COPY_DST or TextureUsage.TEXTURE_BINDING,
                    ),
                )
            }.fold(
                onSuccess = {
                    runCatching { it.destroy() }
                    Result.failure(IllegalStateException("expected limits exceeded for texture"))
                },
                onFailure = { t ->
                    val msg = t.message.orEmpty()
                    if (msg.contains("limits exceeded") && msg.contains("maxTextureDimension2D")) {
                        Result.success("ok limits exceeded maxTextureDimension2D")
                    } else {
                        Result.failure(IllegalStateException("unexpected error: $msg"))
                    }
                },
            )
        } finally {
            runCatching { device.destroy() }
        }
    }

    private fun runOnDevice(device: Device): Result<String> {
        device.ensureOwnerThread()
        val lim = device.limits
        require(lim.maxTextureDimension2D >= 1) { "maxTextureDimension2D invalid" }
        require(lim.maxBufferSize >= 1L) { "maxBufferSize invalid" }
        require(lim.maxBindGroups >= 1) { "maxBindGroups invalid" }
        require(lim.maxComputeWorkgroupsPerDimension >= 1) {
            "maxComputeWorkgroupsPerDimension invalid"
        }
        // emptySet() 创建 → enabled 应为空/近空（0.6.1 开启见 DeviceFeaturesSample）
        require(device.features.isEmpty()) {
            "enabled features should be empty when requiredFeatures=emptySet"
        }
        val avail = device.availableFeatures
        val buf = device.createBuffer(
            sizeBytes = 16L,
            usage = BufferUsage.COPY_DST or BufferUsage.COPY_SRC,
        )
        buf.destroy()
        return Result.success(
            "ok caps tex2d=${lim.maxTextureDimension2D} buf=${lim.maxBufferSize} " +
                "bindGroups=${lim.maxBindGroups} avail=${avail.size}",
        )
    }
}
