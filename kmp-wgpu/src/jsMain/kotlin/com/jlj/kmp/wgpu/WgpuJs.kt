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

    override fun createOffscreenDevice(requiredFeaturesMask: Int): WgpuHandle {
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

    override fun createShaderModule(deviceHandle: WgpuHandle, wgsl: String): WgpuHandle? {
        return jsCallNum(deviceHandle, "createShaderModule", wgsl)
    }

    override fun destroyShaderModule(deviceHandle: WgpuHandle, module: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyShaderModule", module)
    }

    override fun createBindGroupLayout(deviceHandle: WgpuHandle, entries: ByteArray): WgpuHandle? {
        return jsCallBlob(deviceHandle, "createBindGroupLayout", entries)
    }

    override fun destroyBindGroupLayout(deviceHandle: WgpuHandle, layout: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyBindGroupLayout", layout)
    }

    override fun createPipelineLayout(deviceHandle: WgpuHandle, layouts: ByteArray): WgpuHandle? {
        return jsCallBlob(deviceHandle, "createPipelineLayout", layouts)
    }

    override fun destroyPipelineLayout(deviceHandle: WgpuHandle, layout: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyPipelineLayout", layout)
    }

    override fun createComputePipeline(
        deviceHandle: WgpuHandle,
        pipelineLayout: WgpuHandle,
        module: WgpuHandle,
        entryPoint: String,
    ): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, layout, module, entry){
                  if (!dev || typeof dev.createComputePipeline !== 'function') return null;
                  return dev.createComputePipeline(layout, module, entry);
                })
                """,
            ).unsafeCast<(Any?, Any?, Any?, String) -> Any?>()(
                deviceHandle,
                pipelineLayout,
                module,
                entryPoint,
            )
        } catch (_: Throwable) {
            null
        }
    }

    override fun destroyComputePipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyComputePipeline", pipeline)
    }

    override fun createBindGroup(deviceHandle: WgpuHandle, layout: WgpuHandle, entries: ByteArray): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, layout, data){
                  if (!dev || typeof dev.createBindGroup !== 'function') return null;
                  var u8 = new Uint8Array(data.length);
                  for (var i = 0; i < data.length; i++) u8[i] = data[i] & 0xff;
                  return dev.createBindGroup(layout, u8);
                })
                """,
            ).unsafeCast<(Any?, Any?, ByteArray) -> Any?>()(deviceHandle, layout, entries)
        } catch (_: Throwable) {
            null
        }
    }

    override fun destroyBindGroup(deviceHandle: WgpuHandle, group: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyBindGroup", group)
    }

    override fun createTexture(
        deviceHandle: WgpuHandle,
        width: Int,
        height: Int,
        format: Int,
        usage: Int,
        mipLevelCount: Int,
    ): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, w, h, fmt, usage, mips){
                  if (!dev || typeof dev.createTexture !== 'function') return null;
                  return dev.createTexture(w, h, fmt, usage, mips);
                })
                """,
            ).unsafeCast<(Any?, Int, Int, Int, Int, Int) -> Any?>()(
                deviceHandle,
                width,
                height,
                format,
                usage,
                mipLevelCount,
            )
        } catch (_: Throwable) {
            null
        }
    }

    override fun destroyTexture(deviceHandle: WgpuHandle, texture: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyTexture", texture)
    }

    override fun createTextureEx(
        deviceHandle: WgpuHandle,
        width: Int,
        height: Int,
        format: Int,
        usage: Int,
        mipLevelCount: Int,
        depthOrArrayLayers: Int,
        viewDimension: Int,
    ): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, w, h, fmt, usage, mips, layers, dim){
                  if (!dev) return null;
                  if (typeof dev.createTextureEx === 'function') {
                    return dev.createTextureEx(w, h, fmt, usage, mips, layers, dim);
                  }
                  if (typeof dev.createTexture !== 'function') return null;
                  return dev.createTexture(w, h, fmt, usage, mips);
                })
                """,
            ).unsafeCast<(Any?, Int, Int, Int, Int, Int, Int, Int) -> Any?>()(
                deviceHandle, width, height, format, usage, mipLevelCount,
                depthOrArrayLayers, viewDimension,
            )
        } catch (_: Throwable) {
            null
        }
    }

    override fun createTextureView(
        deviceHandle: WgpuHandle,
        texture: WgpuHandle,
        baseMipLevel: Int,
        mipLevelCount: Int,
    ): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, tex, base, count){
                  if (!dev || typeof dev.createTextureView !== 'function') return null;
                  return dev.createTextureView(tex, base, count);
                })
                """,
            ).unsafeCast<(Any?, Any?, Int, Int) -> Any?>()(
                deviceHandle,
                texture,
                baseMipLevel,
                mipLevelCount,
            )
        } catch (_: Throwable) {
            null
        }
    }

    override fun createTextureViewEx(
        deviceHandle: WgpuHandle,
        texture: WgpuHandle,
        baseMipLevel: Int,
        mipLevelCount: Int,
        baseArrayLayer: Int,
        arrayLayerCount: Int,
        dimension: Int,
    ): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, tex, baseMip, mipCount, baseLayer, layerCount, dim){
                  if (!dev) return null;
                  if (typeof dev.createTextureViewEx === 'function') {
                    return dev.createTextureViewEx(tex, baseMip, mipCount, baseLayer, layerCount, dim);
                  }
                  if (typeof dev.createTextureView !== 'function') return null;
                  return dev.createTextureView(tex, baseMip, mipCount);
                })
                """,
            ).unsafeCast<(Any?, Any?, Int, Int, Int, Int, Int) -> Any?>()(
                deviceHandle, texture, baseMipLevel, mipLevelCount,
                baseArrayLayer, arrayLayerCount, dimension,
            )
        } catch (_: Throwable) {
            null
        }
    }

    override fun createQuerySet(deviceHandle: WgpuHandle, type: Int, count: Int): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, ty, count){
                  if (!dev || typeof dev.createQuerySet !== 'function') return null;
                  return dev.createQuerySet(ty, count);
                })
                """,
            ).unsafeCast<(Any?, Int, Int) -> Any?>()(deviceHandle, type, count)
        } catch (_: Throwable) {
            null
        }
    }

    override fun destroyQuerySet(deviceHandle: WgpuHandle, querySet: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyQuerySet", querySet)
    }

    override fun resolveQuerySet(
        deviceHandle: WgpuHandle,
        querySet: WgpuHandle,
        firstQuery: Int,
        queryCount: Int,
        destination: WgpuHandle,
        destinationOffset: Long,
    ): Boolean {
        return try {
            js(
                """
                (function(dev, qs, first, count, dest, off){
                  if (!dev || typeof dev.resolveQuerySet !== 'function') return false;
                  return !!dev.resolveQuerySet(qs, first, count, dest, Number(off));
                })
                """,
            ).unsafeCast<(Any?, Any?, Int, Int, Any?, Long) -> Boolean>()(
                deviceHandle, querySet, firstQuery, queryCount, destination, destinationOffset,
            )
        } catch (_: Throwable) {
            false
        }
    }

    override fun timestampPeriod(deviceHandle: WgpuHandle): Float {
        // H5 wasm 缺导出时保持 0；上层按 NaN 诚实失败。
        return 0f
    }

    override fun destroyTextureView(deviceHandle: WgpuHandle, view: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyTextureView", view)
    }

    override fun writeTexture(
        deviceHandle: WgpuHandle,
        texture: WgpuHandle,
        mipLevel: Int,
        originX: Int,
        originY: Int,
        width: Int,
        height: Int,
        depth: Int,
        data: ByteArray,
        dataOffset: Long,
        bytesPerRow: Int,
        rowsPerImage: Int,
    ): Boolean {
        return try {
            js(
                """
                (function(dev, tex, mip, ox, oy, w, h, d, data, off, bpr, rpi){
                  if (!dev || typeof dev.writeTexture !== 'function') return false;
                  // ByteArray≈Int8Array：整段转 Uint8Array，禁止逐字节（大贴图会超时/变黑）
                  var u8;
                  if (data && data.buffer && typeof data.byteOffset === 'number') {
                    u8 = new Uint8Array(data.buffer, data.byteOffset, data.length);
                  } else {
                    u8 = new Uint8Array(data.length);
                    for (var i = 0; i < data.length; i++) u8[i] = data[i] & 0xff;
                  }
                  dev.writeTexture(tex, mip, ox, oy, w, h, d, u8, Number(off), bpr, rpi);
                  return true;
                })
                """,
            ).unsafeCast<(Any?, Any?, Int, Int, Int, Int, Int, Int, ByteArray, Long, Int, Int) -> Boolean>()(
                deviceHandle,
                texture,
                mipLevel,
                originX,
                originY,
                width,
                height,
                depth,
                data,
                dataOffset,
                bytesPerRow,
                rowsPerImage,
            )
        } catch (_: Throwable) {
            false
        }
    }

    override fun createSampler(deviceHandle: WgpuHandle, descriptor: ByteArray): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, data){
                  if (!dev || typeof dev.createSampler !== 'function') return null;
                  var u8 = new Uint8Array(data.length);
                  for (var i = 0; i < data.length; i++) u8[i] = data[i] & 0xff;
                  return dev.createSampler(u8);
                })
                """,
            ).unsafeCast<(Any?, ByteArray) -> Any?>()(deviceHandle, descriptor)
        } catch (_: Throwable) {
            null
        }
    }

    override fun destroySampler(deviceHandle: WgpuHandle, sampler: WgpuHandle) {
        jsVoid2(deviceHandle, "destroySampler", sampler)
    }

    override fun createRenderPipeline(
        deviceHandle: WgpuHandle,
        pipelineLayout: WgpuHandle?,
        vsModule: WgpuHandle,
        vsEntry: String,
        fsModule: WgpuHandle,
        fsEntry: String,
        colorFormat: Int,
        vertexLayouts: ByteArray,
    ): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, layout, vs, vsEntry, fs, fsEntry, fmt, data){
                  if (!dev || typeof dev.createRenderPipeline !== 'function') return null;
                  var u8 = new Uint8Array(data.length);
                  for (var i = 0; i < data.length; i++) u8[i] = data[i] & 0xff;
                  return dev.createRenderPipeline(layout || 0, vs, vsEntry, fs, fsEntry, fmt, u8);
                })
                """,
            ).unsafeCast<(Any?, Any?, Any?, String, Any?, String, Int, ByteArray) -> Any?>()(
                deviceHandle,
                pipelineLayout,
                vsModule,
                vsEntry,
                fsModule,
                fsEntry,
                colorFormat,
                vertexLayouts,
            )
        } catch (_: Throwable) {
            null
        }
    }

    override fun destroyRenderPipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle) {
        jsVoid2(deviceHandle, "destroyRenderPipeline", pipeline)
    }

    override fun submitOps(deviceHandle: WgpuHandle, ops: ByteArray): Boolean {
        return try {
            js(
                """
                (function(dev, data){
                  if (!dev || typeof dev.submitOps !== 'function') return false;
                  var u8 = new Uint8Array(data.length);
                  for (var i = 0; i < data.length; i++) u8[i] = data[i] & 0xff;
                  dev.submitOps(u8);
                  return true;
                })
                """,
            ).unsafeCast<(Any?, ByteArray) -> Boolean>()(deviceHandle, ops)
        } catch (_: Throwable) {
            false
        }
    }

    override fun surfaceGetCurrentTexture(surfaceHandle: WgpuHandle): Boolean {
        return try {
            js(
                """
                (function(s){
                  if (!s || typeof s.getCurrentTexture !== 'function') return false;
                  s.getCurrentTexture();
                  return true;
                })
                """,
            ).unsafeCast<(Any?) -> Boolean>()(surfaceHandle)
        } catch (_: Throwable) {
            false
        }
    }

    override fun surfaceCreateCurrentView(surfaceHandle: WgpuHandle): WgpuHandle? {
        return try {
            js(
                """
                (function(s){
                  if (!s || typeof s.createCurrentView !== 'function') return null;
                  return s.createCurrentView();
                })
                """,
            ).unsafeCast<(Any?) -> Any?>()(surfaceHandle)
        } catch (_: Throwable) {
            null
        }
    }

    override fun surfacePresent(surfaceHandle: WgpuHandle): Boolean {
        return try {
            js(
                """
                (function(s){
                  if (!s || typeof s.present !== 'function') return false;
                  s.present();
                  return true;
                })
                """,
            ).unsafeCast<(Any?) -> Boolean>()(surfaceHandle)
        } catch (_: Throwable) {
            false
        }
    }

    override fun surfacePreferredFormat(surfaceHandle: WgpuHandle): Int {
        return try {
            js(
                """
                (function(s){
                  if (!s || typeof s.preferredFormat !== 'function') return 0;
                  return s.preferredFormat()|0;
                })
                """,
            ).unsafeCast<(Any?) -> Int>()(surfaceHandle)
        } catch (_: Throwable) {
            0
        }
    }

    override fun surfaceSubmitOps(surfaceHandle: WgpuHandle, ops: ByteArray): Boolean {
        return try {
            js(
                """
                (function(s, data){
                  if (!s || typeof s.submitOps !== 'function') return false;
                  var u8 = new Uint8Array(data.length);
                  for (var i = 0; i < data.length; i++) u8[i] = data[i] & 0xff;
                  s.submitOps(u8);
                  return true;
                })
                """,
            ).unsafeCast<(Any?, ByteArray) -> Boolean>()(surfaceHandle, ops)
        } catch (_: Throwable) {
            false
        }
    }

    override fun surfaceLastErrorMessage(surfaceHandle: WgpuHandle): String {
        return try {
            js(
                """
                (function(s){
                  if (!s) return '';
                  if (typeof s.lastErrorMessage === 'function') return String(s.lastErrorMessage() || '');
                  return '';
                })
                """,
            ).unsafeCast<(Any?) -> String>()(surfaceHandle)
        } catch (_: Throwable) {
            ""
        }
    }

    override fun surfaceResetDriveMode(surfaceHandle: WgpuHandle): Boolean {
        return try {
            js(
                """
                (function(s){
                  if (!s || typeof s.resetDriveMode !== 'function') return false;
                  s.resetDriveMode();
                  return true;
                })
                """,
            ).unsafeCast<(Any?) -> Boolean>()(surfaceHandle)
        } catch (_: Throwable) {
            false
        }
    }

    override fun deviceAvailableFeatures(deviceHandle: WgpuHandle): Int {
        return try {
            js(
                """
                (function(dev){
                  if (!dev || typeof dev.availableFeatures !== 'function') return 0;
                  return (dev.availableFeatures()|0);
                })
                """,
            ).unsafeCast<(Any?) -> Int>()(deviceHandle)
        } catch (_: Throwable) {
            0
        }
    }

    override fun deviceEnabledFeatures(deviceHandle: WgpuHandle): Int {
        return try {
            js(
                """
                (function(dev){
                  if (!dev || typeof dev.enabledFeatures !== 'function') return 0;
                  return (dev.enabledFeatures()|0);
                })
                """,
            ).unsafeCast<(Any?) -> Int>()(deviceHandle)
        } catch (_: Throwable) {
            0
        }
    }

    override fun deviceLimits(deviceHandle: WgpuHandle): LongArray? {
        return try {
            val arr = js(
                """
                (function(dev){
                  if (!dev || typeof dev.limitsFlat !== 'function') return null;
                  var a = dev.limitsFlat();
                  if (!a || a.length < 4) return null;
                  return [Number(a[0]), Number(a[1]), Number(a[2]), Number(a[3])];
                })
                """,
            ).unsafeCast<(Any?) -> Array<Double>?>()(deviceHandle) ?: return null
            longArrayOf(arr[0].toLong(), arr[1].toLong(), arr[2].toLong(), arr[3].toLong())
        } catch (_: Throwable) {
            null
        }
    }

    override fun surfaceAvailableFeatures(surfaceHandle: WgpuHandle): Int {
        return try {
            js(
                """
                (function(s){
                  if (!s || typeof s.availableFeatures !== 'function') return 0;
                  return (s.availableFeatures()|0);
                })
                """,
            ).unsafeCast<(Any?) -> Int>()(surfaceHandle)
        } catch (_: Throwable) {
            0
        }
    }

    override fun surfaceEnabledFeatures(surfaceHandle: WgpuHandle): Int {
        return try {
            js(
                """
                (function(s){
                  if (!s || typeof s.enabledFeatures !== 'function') return 0;
                  return (s.enabledFeatures()|0);
                })
                """,
            ).unsafeCast<(Any?) -> Int>()(surfaceHandle)
        } catch (_: Throwable) {
            0
        }
    }

    override fun surfaceLimits(surfaceHandle: WgpuHandle): LongArray? {
        return try {
            val arr = js(
                """
                (function(s){
                  if (!s || typeof s.limitsFlat !== 'function') return null;
                  var a = s.limitsFlat();
                  if (!a || a.length < 4) return null;
                  return [Number(a[0]), Number(a[1]), Number(a[2]), Number(a[3])];
                })
                """,
            ).unsafeCast<(Any?) -> Array<Double>?>()(surfaceHandle) ?: return null
            longArrayOf(arr[0].toLong(), arr[1].toLong(), arr[2].toLong(), arr[3].toLong())
        } catch (_: Throwable) {
            null
        }
    }

    override fun mapRead(deviceHandle: WgpuHandle, buffer: WgpuHandle, out: ByteArray): Int = -1

    override fun mapReadAsync(
        deviceHandle: WgpuHandle,
        buffer: WgpuHandle,
        sizeBytes: Long,
        onDone: (Result<ByteArray>) -> Unit,
    ) {
        val done: (Any?, String?) -> Unit = { bytes, err ->
            if (err != null || bytes == null) {
                onDone(Result.failure(IllegalStateException(err ?: "mapRead failed")))
            } else {
                try {
                    val len = js("(function(a){ return a.length|0; })").unsafeCast<(Any) -> Int>()(bytes)
                    val out = ByteArray(len)
                    for (i in 0 until len) {
                        out[i] = js("(function(a,i){ return a[i]|0; })")
                            .unsafeCast<(Any, Int) -> Int>()(bytes, i)
                            .toByte()
                    }
                    onDone(Result.success(out))
                } catch (t: Throwable) {
                    onDone(Result.failure(t))
                }
            }
        }
        try {
            js(
                """
                (function(dev, buf, done){
                  if (!dev || typeof dev.mapRead !== 'function') {
                    done(null, 'mapRead missing');
                    return;
                  }
                  Promise.resolve(dev.mapRead(buf))
                    .then(function(u8){ done(u8, null); })
                    .catch(function(e){
                      done(null, (e && e.message) ? e.message : String(e));
                    });
                })
                """,
            ).unsafeCast<(Any?, Any?, (Any?, String?) -> Unit) -> Unit>()(deviceHandle, buffer, done)
        } catch (t: Throwable) {
            onDone(Result.failure(t))
        }
    }

    private fun jsCallNum(device: WgpuHandle, method: String, arg: String): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, method, arg){
                  if (!dev || typeof dev[method] !== 'function') return null;
                  return dev[method](arg);
                })
                """,
            ).unsafeCast<(Any?, String, String) -> Any?>()(device, method, arg)
        } catch (_: Throwable) {
            null
        }
    }

    private fun jsCallBlob(device: WgpuHandle, method: String, data: ByteArray): WgpuHandle? {
        return try {
            js(
                """
                (function(dev, method, data){
                  if (!dev || typeof dev[method] !== 'function') return null;
                  var u8 = new Uint8Array(data.length);
                  for (var i = 0; i < data.length; i++) u8[i] = data[i] & 0xff;
                  return dev[method](u8);
                })
                """,
            ).unsafeCast<(Any?, String, ByteArray) -> Any?>()(device, method, data)
        } catch (_: Throwable) {
            null
        }
    }

    private fun jsVoid2(device: WgpuHandle, method: String, handle: WgpuHandle) {
        js(
            """
            (function(dev, method, h){
              if (dev && typeof dev[method] === 'function') dev[method](h);
            })
            """,
        ).unsafeCast<(Any?, String, Any?) -> Unit>()(device, method, handle)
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
