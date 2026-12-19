package com.jlj.kmp.wgpu

/**
 * P0 冒烟：createDevice → createBuffer → queue.writeBuffer → destroy。
 * H5 请用 [runAsync]（无同步 createDevice）。
 */
object DeviceBufferSample {
    fun runSync(): Result<String> {
        val device = createDevice(emptySet())
            ?: return Result.failure(
                IllegalStateException("createDevice failed (sync unavailable on H5; use runAsync)"),
            )
        return try {
            device.ensureOwnerThread()
            val buf = device.createBuffer(
                sizeBytes = 16L,
                usage = BufferUsage.COPY_DST or BufferUsage.COPY_SRC,
            )
            val payload = byteArrayOf(1, 2, 3, 4, 5, 6, 7, 8)
            device.queue.writeBuffer(buf, 0L, payload)
            buf.destroy()
            Result.success("ok backend-agnostic buffer write ${payload.size}B")
        } catch (t: Throwable) {
            Result.failure(t)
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
                device.ensureOwnerThread()
                val buf = device.createBuffer(
                    sizeBytes = 16L,
                    usage = BufferUsage.COPY_DST or BufferUsage.COPY_SRC,
                )
                val payload = byteArrayOf(1, 2, 3, 4, 5, 6, 7, 8)
                device.queue.writeBuffer(buf, 0L, payload)
                buf.destroy()
                onDone(Result.success("ok buffer write ${payload.size}B"))
            } catch (t: Throwable) {
                onDone(Result.failure(t))
            } finally {
                runCatching { device.destroy() }
            }
        }
    }
}
