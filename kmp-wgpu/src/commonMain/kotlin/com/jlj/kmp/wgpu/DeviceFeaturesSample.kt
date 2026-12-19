package com.jlj.kmp.wgpu

/**
 * 0.6.1 / ADR 0008 冒烟：按表开启 requiredFeatures。
 * - 成功：从 availableFeatures 挑一项 create → features.containsAll
 * - 失败：挑缺失项 request → create 须失败；六项全有则 SKIP
 * H5 请用 [runAsync] / [runFailureAsync]。
 */
object DeviceFeaturesSample {
    fun runSync(): Result<String> {
        val avail = probeAvailable()
            ?: return Result.failure(
                IllegalStateException("createDevice failed (sync unavailable on H5; use runAsync)"),
            )
        if (avail.isEmpty()) {
            return Result.success("SKIP: availableFeatures empty (nothing to enable)")
        }
        val picked = avail.first()
        val device = createDevice(setOf(picked))
            ?: return Result.failure(IllegalStateException("createDevice with $picked failed"))
        return try {
            device.ensureOwnerThread()
            if (!device.features.containsAll(setOf(picked))) {
                Result.failure(
                    IllegalStateException(
                        "features missing required: enabled=${device.features} required=$picked",
                    ),
                )
            } else {
                Result.success("ok enabled contains $picked (enabled=${device.features.size})")
            }
        } finally {
            runCatching { device.destroy() }
        }
    }

    fun runAsync(onDone: (Result<String>) -> Unit) {
        createDeviceAsync(emptySet()) { created ->
            val probe = created.getOrElse {
                onDone(Result.failure(it))
                return@createDeviceAsync
            }
            val avail = try {
                probe.ensureOwnerThread()
                probe.availableFeatures
            } finally {
                runCatching { probe.destroy() }
            }
            if (avail.isEmpty()) {
                onDone(Result.success("SKIP: availableFeatures empty (nothing to enable)"))
                return@createDeviceAsync
            }
            val picked = avail.first()
            createDeviceAsync(setOf(picked)) { enabledCreated ->
                val device = enabledCreated.getOrElse {
                    onDone(Result.failure(it))
                    return@createDeviceAsync
                }
                try {
                    device.ensureOwnerThread()
                    val ok = device.features.containsAll(setOf(picked))
                    onDone(
                        if (ok) {
                            Result.success("ok enabled contains $picked (enabled=${device.features.size})")
                        } else {
                            Result.failure(
                                IllegalStateException(
                                    "features missing required: enabled=${device.features} required=$picked",
                                ),
                            )
                        },
                    )
                } finally {
                    runCatching { device.destroy() }
                }
            }
        }
    }

    fun runFailureSync(): Result<String> {
        val avail = probeAvailable()
            ?: return Result.failure(IllegalStateException("createDevice failed"))
        val missing = Feature.entries.firstOrNull { it !in avail }
            ?: return Result.success("SKIP: all Features available (nothing to fail)")
        val device = createDevice(setOf(missing))
        if (device != null) {
            runCatching { device.destroy() }
            return Result.failure(
                IllegalStateException("expected create failure for missing $missing"),
            )
        }
        return Result.success("ok create failed for missing $missing")
    }

    fun runFailureAsync(onDone: (Result<String>) -> Unit) {
        createDeviceAsync(emptySet()) { created ->
            val probe = created.getOrElse {
                onDone(Result.failure(it))
                return@createDeviceAsync
            }
            val avail = try {
                probe.ensureOwnerThread()
                probe.availableFeatures
            } finally {
                runCatching { probe.destroy() }
            }
            val missing = Feature.entries.firstOrNull { it !in avail }
            if (missing == null) {
                onDone(Result.success("SKIP: all Features available (nothing to fail)"))
                return@createDeviceAsync
            }
            createDeviceAsync(setOf(missing)) { failed ->
                if (failed.isSuccess) {
                    runCatching { failed.getOrNull()?.destroy() }
                    onDone(
                        Result.failure(
                            IllegalStateException("expected create failure for missing $missing"),
                        ),
                    )
                } else {
                    val msg = failed.exceptionOrNull()?.message.orEmpty()
                    if (msg.contains("required feature not supported") || msg.contains(missing.name)) {
                        onDone(Result.success("ok create failed for missing $missing"))
                    } else {
                        // H5 / 部分宿主可能只给笼统错误；null create 语义已由 isFailure 覆盖
                        onDone(Result.success("ok create failed for missing $missing (msg=$msg)"))
                    }
                }
            }
        }
    }

    private fun probeAvailable(): Set<Feature>? {
        val probe = createDevice(emptySet()) ?: return null
        return try {
            probe.ensureOwnerThread()
            probe.availableFeatures
        } finally {
            runCatching { probe.destroy() }
        }
    }
}
