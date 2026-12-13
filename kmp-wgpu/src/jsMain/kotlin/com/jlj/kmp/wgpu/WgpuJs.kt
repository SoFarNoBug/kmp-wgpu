package com.jlj.kmp.wgpu

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: H5 kmp-wgpu 绑定；依赖 window.__kmpWgpu（kmp_wgpu_native wasm）。
 */

actual typealias WgpuHandle = Any

actual fun currentThreadId(): Long = 1L

object JsWgpuPlatform : WgpuPlatform {
    override fun isLibraryLoaded(): Boolean {
        return js(
            "typeof window !== 'undefined' && !!window.__kmpWgpu && window.__kmpWgpu.ready === true",
        ).unsafeCast<Boolean>()
    }

    override fun isAvailable(): Boolean {
        if (!isLibraryLoaded()) return false
        return js(
            "typeof window.__kmpWgpu.hasWgpu === 'function' && window.__kmpWgpu.hasWgpu() === 1",
        ).unsafeCast<Boolean>()
    }

    override fun blockedMessage(): String {
        val loadErr = js(
            "typeof window !== 'undefined' && window.__kmpWgpu && window.__kmpWgpu.error",
        ).unsafeCast<String?>()
        return if (!loadErr.isNullOrBlank()) {
            "kmp-wgpu BLOCKED: kmp-wgpu-native wasm load failed: $loadErr"
        } else if (!isLibraryLoaded()) {
            "kmp-wgpu BLOCKED: kmp-wgpu-native wasm not loaded (build kmp-wgpu-native/build-wasm.ps1). No silent non-wgpu stack."
        } else {
            "kmp-wgpu BLOCKED: kmp-wgpu-native wasm loaded but has_wgpu=0. No silent GLES stand-in."
        }
    }

    override fun destroySurfaceDevice(handle: WgpuHandle) {
        js(
            "(function(s){ if (s && typeof s.free === 'function') s.free(); })",
        ).unsafeCast<(Any?) -> Unit>()(handle)
    }

    override fun createOffscreenDevice(): WgpuHandle {
        // H5 仅异步路径；同步 create 返回占位 0 语义用空对象不可用
        error("H5 createOffscreenDevice is async; use createDeviceAsync")
    }

    override fun destroyOffscreenDevice(handle: WgpuHandle) {
        js(
            """
            (function(s){
              if (!s) return;
              if (typeof s.destroy === 'function') s.destroy();
              else if (typeof s.free === 'function') s.free();
            })
            """,
        ).unsafeCast<(Any?) -> Unit>()(handle)
    }

    override fun createBuffer(deviceHandle: WgpuHandle, sizeBytes: Long, usage: Int): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, size, usage){
                  if (!dev || typeof dev.createBuffer !== 'function') return null;
                  return dev.createBuffer(Number(size), usage|0);
                })
                """,
            ).unsafeCast<(Any?, Double, Int) -> Any?>()(deviceHandle, sizeBytes.toDouble(), usage)
        } catch (_: Throwable) {
            null
        }
    }

    override fun writeBuffer(
        deviceHandle: WgpuHandle,
        bufferHandle: WgpuHandle,
        offset: Long,
        data: ByteArray,
    ): Boolean {
        return try {
            js(
                """
                (function(dev, buf, offset, data){
                  if (!dev || typeof dev.writeBuffer !== 'function') return false;
                  var u8 = new Uint8Array(data.length);
                  for (var i = 0; i < data.length; i++) u8[i] = data[i] & 0xff;
                  dev.writeBuffer(buf, Number(offset), u8);
                  return true;
                })
                """,
            ).unsafeCast<(Any?, Any?, Double, ByteArray) -> Boolean>()(
                deviceHandle,
                bufferHandle,
                offset.toDouble(),
                data,
            )
        } catch (_: Throwable) {
            false
        }
    }

    override fun destroyBuffer(deviceHandle: WgpuHandle, bufferHandle: WgpuHandle) {
        js(
            """
            (function(dev, buf){
              if (dev && typeof dev.destroyBuffer === 'function') dev.destroyBuffer(buf);
            })
            """,
        ).unsafeCast<(Any?, Any?) -> Unit>()(deviceHandle, bufferHandle)
    }

    override fun lastGpuError(): String {
        return js(
            "(window.__kmpWgpu && window.__kmpWgpu.lastError) ? String(window.__kmpWgpu.lastError) : ''",
        ).unsafeCast<String>()
    }
}

actual object WgpuRuntime {
    actual fun createInstance(): Instance = Instance(JsWgpuPlatform)

    actual fun isLibraryLoaded(): Boolean = JsWgpuPlatform.isLibraryLoaded()

    actual fun isAvailable(): Boolean = JsWgpuPlatform.isAvailable()

    actual fun blockedMessage(): String = JsWgpuPlatform.blockedMessage()
}

fun jsPlatform(): JsWgpuPlatform = JsWgpuPlatform

fun isLoadPending(): Boolean {
    return js(
        """
        (typeof window !== 'undefined' && !!window.__kmpWgpu
          && window.__kmpWgpu.ready !== true
          && !window.__kmpWgpu.error)
        """,
    ).unsafeCast<Boolean>()
}
