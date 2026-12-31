package com.jlj.kmp.wgpu

import android.view.Surface

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: Android kmp-wgpu 绑定；JNI 进 libkmp_wgpu_native.so。
 * 粗粒度能力块：create / tick / resize / destroy；无逐 draw FFI。
 */

actual typealias WgpuHandle = Long

actual fun currentThreadId(): Long = Thread.currentThread().id

actual fun wgpuHandleBits(handle: WgpuHandle): Long = handle

object AndroidWgpuPlatform : WgpuPlatform {
    @Volatile
    private var _libraryLoaded: Boolean? = null

    override fun isLibraryLoaded(): Boolean {
        val cached = _libraryLoaded
        if (cached != null) return cached
        val ok = runCatching {
            System.loadLibrary("kmp_wgpu_native")
            true
        }.getOrDefault(false)
        _libraryLoaded = ok
        return ok
    }

    override fun isAvailable(): Boolean = isLibraryLoaded() && runCatching { nativeHasWgpu() }.getOrDefault(0) == 1

    override fun blockedMessage(): String {
        return if (!isLibraryLoaded()) {
            "kmp-wgpu BLOCKED: libkmp_wgpu_native.so missing (run kmp-wgpu-native/build-android.ps1). No silent non-wgpu stack."
        } else {
            "kmp-wgpu BLOCKED: kmp_wgpu_native loaded but has_wgpu=0. No silent GLES stand-in."
        }
    }

    override fun destroySurfaceDevice(handle: WgpuHandle) {
        if (handle == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroy(handle) }
    }

    fun createSurfaceDeviceFromSurface(
        surface: Surface,
        width: Int,
        height: Int,
        requiredFeaturesMask: Int = 0,
    ): SurfaceDevice? {
        if (!isLibraryLoaded()) return null
        val handle = runCatching {
            nativeCreate(
                surface,
                width.coerceAtLeast(1),
                height.coerceAtLeast(1),
                requiredFeaturesMask,
            )
        }.getOrDefault(0L)
        if (handle == 0L) return null
        return SurfaceDevice(handle, this)
    }

    fun abiVersion(): Int {
        if (!isLibraryLoaded()) return 0
        return runCatching { nativeAbiVersion() }.getOrDefault(0)
    }

    fun lastCreateError(): String {
        if (!isLibraryLoaded()) return ""
        return runCatching { nativeLastCreateError() }.getOrDefault("")
    }

    fun resize(handle: WgpuHandle, width: Int, height: Int) {
        if (handle == 0L) return
        runCatching { nativeResize(handle, width, height) }
    }

    fun setFragmentShader(handle: WgpuHandle, fs: String): Boolean {
        if (handle == 0L) return false
        return runCatching { nativeSetFragmentShader(handle, fs) }.getOrDefault(false)
    }

    fun setPlaying(handle: WgpuHandle, playing: Boolean) {
        if (handle == 0L) return
        runCatching { nativeSetPlaying(handle, playing) }
    }

    fun tick(handle: WgpuHandle, dtSecs: Float): Boolean {
        if (handle == 0L) return false
        return runCatching { nativeTick(handle, dtSecs) }.getOrDefault(false)
    }

    fun backendId(handle: WgpuHandle): String {
        if (handle == 0L) return "wgpu-blocked"
        return runCatching { nativeBackendId(handle) }.getOrDefault("wgpu-m0")
    }

    override fun surfaceBackendId(surfaceHandle: WgpuHandle): String = backendId(surfaceHandle)

    fun lastErrorCode(handle: WgpuHandle): String {
        if (handle == 0L) return ""
        return runCatching { nativeLastErrorCode(handle) }.getOrDefault("")
    }

    fun lastErrorMessage(handle: WgpuHandle): String {
        if (handle == 0L) return ""
        return runCatching { nativeLastErrorMessage(handle) }.getOrDefault("")
    }

    fun drainErrors(handle: WgpuHandle): List<Pair<String, String>> {
        if (handle == 0L) return emptyList()
        val flat = runCatching { nativeDrainErrors(handle) }.getOrNull() ?: return emptyList()
        val out = ArrayList<Pair<String, String>>(flat.size / 2)
        var i = 0
        while (i + 1 < flat.size) {
            out.add(flat[i] to flat[i + 1])
            i += 2
        }
        return out
    }

    /** 无窗口 Device / ComputeReadback 共用句柄 · 与 Surface Session 分表。 */
    override fun createOffscreenDevice(requiredFeaturesMask: Int): WgpuHandle {
        if (!isLibraryLoaded()) return 0L
        return runCatching { nativeCreateOffscreenDevice(requiredFeaturesMask) }.getOrDefault(0L)
    }

    override fun destroyOffscreenDevice(handle: WgpuHandle) {
        if (handle == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyOffscreenDevice(handle) }
    }

    override fun createBuffer(deviceHandle: WgpuHandle, sizeBytes: Long, usage: Int): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            nativeCreateBuffer(deviceHandle, sizeBytes, usage)
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun writeBuffer(
        deviceHandle: WgpuHandle,
        bufferHandle: WgpuHandle,
        offset: Long,
        data: ByteArray,
    ): Boolean {
        if (deviceHandle == 0L || bufferHandle == 0L || !isLibraryLoaded()) return false
        return runCatching {
            nativeWriteBuffer(deviceHandle, bufferHandle, offset, data)
        }.getOrDefault(false)
    }

    override fun destroyBuffer(deviceHandle: WgpuHandle, bufferHandle: WgpuHandle) {
        if (deviceHandle == 0L || bufferHandle == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyBuffer(deviceHandle, bufferHandle) }
    }

    override fun lastGpuError(): String = lastCreateError()

    override fun createShaderModule(deviceHandle: WgpuHandle, wgsl: String): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching { nativeCreateShaderModule(deviceHandle, wgsl) }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyShaderModule(deviceHandle: WgpuHandle, module: WgpuHandle) {
        if (module == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyShaderModule(deviceHandle, module) }
    }

    override fun createBindGroupLayout(deviceHandle: WgpuHandle, entries: ByteArray): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching { nativeCreateBindGroupLayout(deviceHandle, entries) }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyBindGroupLayout(deviceHandle: WgpuHandle, layout: WgpuHandle) {
        if (layout == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyBindGroupLayout(deviceHandle, layout) }
    }

    override fun createPipelineLayout(deviceHandle: WgpuHandle, layouts: ByteArray): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching { nativeCreatePipelineLayout(deviceHandle, layouts) }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyPipelineLayout(deviceHandle: WgpuHandle, layout: WgpuHandle) {
        if (layout == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyPipelineLayout(deviceHandle, layout) }
    }

    override fun createComputePipeline(
        deviceHandle: WgpuHandle,
        pipelineLayout: WgpuHandle,
        module: WgpuHandle,
        entryPoint: String,
    ): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            nativeCreateComputePipeline(deviceHandle, pipelineLayout, module, entryPoint)
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyComputePipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle) {
        if (pipeline == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyComputePipeline(deviceHandle, pipeline) }
    }

    override fun createBindGroup(deviceHandle: WgpuHandle, layout: WgpuHandle, entries: ByteArray): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching { nativeCreateBindGroup(deviceHandle, layout, entries) }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyBindGroup(deviceHandle: WgpuHandle, group: WgpuHandle) {
        if (group == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyBindGroup(deviceHandle, group) }
    }

    override fun createTexture(
        deviceHandle: WgpuHandle,
        width: Int,
        height: Int,
        format: Int,
        usage: Int,
        mipLevelCount: Int,
    ): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            nativeCreateTexture(deviceHandle, width, height, format, usage, mipLevelCount)
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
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
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            nativeCreateTextureEx(
                deviceHandle,
                width,
                height,
                format,
                usage,
                mipLevelCount,
                depthOrArrayLayers,
                viewDimension,
            )
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyTexture(deviceHandle: WgpuHandle, texture: WgpuHandle) {
        if (texture == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyTexture(deviceHandle, texture) }
    }

    override fun createTextureView(
        deviceHandle: WgpuHandle,
        texture: WgpuHandle,
        baseMipLevel: Int,
        mipLevelCount: Int,
    ): WgpuHandle? {
        if (deviceHandle == 0L || texture == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            nativeCreateTextureView(deviceHandle, texture, baseMipLevel, mipLevelCount)
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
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
        if (deviceHandle == 0L || texture == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            nativeCreateTextureViewEx(
                deviceHandle, texture, baseMipLevel, mipLevelCount,
                baseArrayLayer, arrayLayerCount, dimension,
            )
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun createQuerySet(deviceHandle: WgpuHandle, type: Int, count: Int): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching { nativeCreateQuerySet(deviceHandle, type, count) }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyQuerySet(deviceHandle: WgpuHandle, querySet: WgpuHandle) {
        if (querySet == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyQuerySet(deviceHandle, querySet) }
    }

    override fun resolveQuerySet(
        deviceHandle: WgpuHandle,
        querySet: WgpuHandle,
        firstQuery: Int,
        queryCount: Int,
        destination: WgpuHandle,
        destinationOffset: Long,
    ): Boolean {
        if (deviceHandle == 0L || querySet == 0L || destination == 0L || !isLibraryLoaded()) return false
        return runCatching {
            nativeResolveQuerySet(
                deviceHandle, querySet, firstQuery, queryCount, destination, destinationOffset,
            )
        }.getOrDefault(false)
    }

    override fun timestampPeriod(deviceHandle: WgpuHandle): Float {
        if (deviceHandle == 0L || !isLibraryLoaded()) return 0f
        return runCatching { nativeTimestampPeriod(deviceHandle) }.getOrDefault(0f)
    }

    override fun destroyTextureView(deviceHandle: WgpuHandle, view: WgpuHandle) {
        if (view == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyTextureView(deviceHandle, view) }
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
        if (deviceHandle == 0L || texture == 0L || !isLibraryLoaded()) return false
        return runCatching {
            nativeWriteTexture(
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
        }.getOrDefault(false)
    }

    override fun createSampler(deviceHandle: WgpuHandle, descriptor: ByteArray): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching { nativeCreateSampler(deviceHandle, descriptor) }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroySampler(deviceHandle: WgpuHandle, sampler: WgpuHandle) {
        if (sampler == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroySampler(deviceHandle, sampler) }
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
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            nativeCreateRenderPipeline(
                deviceHandle,
                pipelineLayout ?: 0L,
                vsModule,
                vsEntry,
                fsModule,
                fsEntry,
                colorFormat,
                vertexLayouts,
            )
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyRenderPipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle) {
        if (pipeline == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyRenderPipeline(deviceHandle, pipeline) }
    }

    override fun submitOps(deviceHandle: WgpuHandle, ops: ByteArray): Boolean {
        if (deviceHandle == 0L || !isLibraryLoaded()) return false
        return runCatching { nativeSubmitOps(deviceHandle, ops) }.getOrDefault(false)
    }

    override fun surfaceGetCurrentTexture(surfaceHandle: WgpuHandle): Boolean {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return false
        return runCatching { nativeGetCurrentTexture(surfaceHandle) }.getOrDefault(false)
    }

    override fun surfaceCreateCurrentView(surfaceHandle: WgpuHandle): WgpuHandle? {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching { nativeCreateCurrentView(surfaceHandle) }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun surfacePresent(surfaceHandle: WgpuHandle): Boolean {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return false
        return runCatching { nativePresent(surfaceHandle) }.getOrDefault(false)
    }

    override fun surfacePreferredFormat(surfaceHandle: WgpuHandle): Int {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching { nativePreferredFormat(surfaceHandle) }.getOrDefault(0)
    }

    override fun surfaceSubmitOps(surfaceHandle: WgpuHandle, ops: ByteArray): Boolean {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return false
        return runCatching { nativeSubmitOpsSurface(surfaceHandle, ops) }.getOrDefault(false)
    }

    override fun surfaceLastErrorMessage(surfaceHandle: WgpuHandle): String {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return ""
        return runCatching { nativeLastErrorMessage(surfaceHandle) }.getOrDefault("")
    }

    override fun surfaceResetDriveMode(surfaceHandle: WgpuHandle): Boolean {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return false
        return runCatching { nativeResetDriveMode(surfaceHandle) }.getOrDefault(false)
    }

    override fun deviceAvailableFeatures(deviceHandle: WgpuHandle): Int {
        if (deviceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching { nativeDeviceAvailableFeatures(deviceHandle) }.getOrDefault(0)
    }

    override fun deviceEnabledFeatures(deviceHandle: WgpuHandle): Int {
        if (deviceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching { nativeDeviceEnabledFeatures(deviceHandle) }.getOrDefault(0)
    }

    override fun deviceLimits(deviceHandle: WgpuHandle): LongArray? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        return runCatching { nativeDeviceLimits(deviceHandle) }.getOrNull()
    }

    override fun surfaceAvailableFeatures(surfaceHandle: WgpuHandle): Int {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching { nativeSurfaceAvailableFeatures(surfaceHandle) }.getOrDefault(0)
    }

    override fun surfaceEnabledFeatures(surfaceHandle: WgpuHandle): Int {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching { nativeSurfaceEnabledFeatures(surfaceHandle) }.getOrDefault(0)
    }

    override fun surfaceLimits(surfaceHandle: WgpuHandle): LongArray? {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return null
        return runCatching { nativeSurfaceLimits(surfaceHandle) }.getOrNull()
    }

    override fun mapRead(deviceHandle: WgpuHandle, buffer: WgpuHandle, out: ByteArray): Int {
        if (deviceHandle == 0L || buffer == 0L || out.isEmpty() || !isLibraryLoaded()) return -1
        return runCatching { nativeMapRead(deviceHandle, buffer, out) }.getOrDefault(-1)
    }

    override fun mapReadAsync(
        deviceHandle: WgpuHandle,
        buffer: WgpuHandle,
        sizeBytes: Long,
        onDone: (Result<ByteArray>) -> Unit,
    ) {
        try {
            val out = ByteArray(sizeBytes.toInt())
            val n = mapRead(deviceHandle, buffer, out)
            if (n < 0) {
                onDone(Result.failure(IllegalStateException(lastGpuError().ifBlank { "mapRead failed" })))
            } else {
                onDone(Result.success(if (n == out.size) out else out.copyOf(n)))
            }
        } catch (t: Throwable) {
            onDone(Result.failure(t))
        }
    }

    fun computeReadback(
        handle: Long,
        wgsl: String,
        input: FloatArray,
        workgroupCountX: Int,
    ): FloatArray? {
        if (handle == 0L || !isLibraryLoaded()) return null
        return runCatching {
            nativeComputeReadback(handle, wgsl, input, workgroupCountX)
        }.getOrNull()
    }

    fun offscreenBackendId(handle: Long): String {
        if (handle == 0L || !isLibraryLoaded()) return "wgpu-blocked"
        return runCatching { nativeOffscreenBackendId(handle) }.getOrDefault("wgpu-m0")
    }

    /** ModelPass · 与 Fullscreen Session 分表。 */
    fun createModelFromSurface(surface: Surface, width: Int, height: Int): Long {
        if (!isLibraryLoaded()) return 0L
        return runCatching {
            nativeCreateModel(surface, width.coerceAtLeast(1), height.coerceAtLeast(1))
        }.getOrDefault(0L)
    }

    fun destroyModel(handle: Long) {
        if (handle == 0L || !isLibraryLoaded()) return
        runCatching { nativeDestroyModel(handle) }
    }

    fun resizeModel(handle: Long, width: Int, height: Int) {
        if (handle == 0L) return
        runCatching { nativeResizeModel(handle, width, height) }
    }

    fun setMeshes(handle: Long, verts: FloatArray, indices: IntArray): Boolean {
        if (handle == 0L) return false
        return runCatching { nativeSetMeshes(handle, verts, indices) }.getOrDefault(false)
    }

    fun setFrame(
        handle: Long,
        mvp: FloatArray,
        color: FloatArray,
        lit: Boolean,
        lightDir: FloatArray,
    ) {
        if (handle == 0L) return
        runCatching { nativeSetFrame(handle, mvp, color, lit, lightDir) }
    }

    fun setModelMaterial(handle: Long, metallic: Float, roughness: Float) {
        if (handle == 0L) return
        runCatching { nativeSetModelMaterial(handle, metallic, roughness) }
    }

    fun setModelEye(handle: Long, eye: FloatArray) {
        if (handle == 0L) return
        runCatching { nativeSetModelEye(handle, eye) }
    }

    fun setModelLights(
        handle: Long,
        dirs: FloatArray,
        colors: FloatArray,
        intensities: FloatArray,
    ) {
        if (handle == 0L) return
        runCatching { nativeSetModelLights(handle, dirs, colors, intensities) }
    }

    fun setModelBaseColorRgba(handle: Long, rgba: ByteArray, width: Int, height: Int): Boolean {
        if (handle == 0L) return false
        return runCatching {
            nativeSetModelBaseColorRgba(handle, rgba, width, height)
        }.getOrDefault(false)
    }

    fun clearModelBaseColor(handle: Long) {
        if (handle == 0L) return
        runCatching { nativeClearModelBaseColor(handle) }
    }

    fun setPlayingModel(handle: Long, playing: Boolean) {
        if (handle == 0L) return
        runCatching { nativeSetPlayingModel(handle, playing) }
    }

    fun tickModel(handle: Long, dtSecs: Float): Boolean {
        if (handle == 0L) return false
        return runCatching { nativeTickModel(handle, dtSecs) }.getOrDefault(false)
    }

    fun backendIdModel(handle: Long): String {
        if (handle == 0L) return "wgpu-blocked"
        return runCatching { nativeBackendIdModel(handle) }.getOrDefault("wgpu-m0")
    }

    fun lastErrorCodeModel(handle: Long): String {
        if (handle == 0L) return ""
        return runCatching { nativeLastErrorCodeModel(handle) }.getOrDefault("")
    }

    fun lastErrorMessageModel(handle: Long): String {
        if (handle == 0L) return ""
        return runCatching { nativeLastErrorMessageModel(handle) }.getOrDefault("")
    }

    fun drainErrorsModel(handle: Long): List<Pair<String, String>> {
        if (handle == 0L) return emptyList()
        val flat = runCatching { nativeDrainErrorsModel(handle) }.getOrNull() ?: return emptyList()
        val out = ArrayList<Pair<String, String>>(flat.size / 2)
        var i = 0
        while (i + 1 < flat.size) {
            out.add(flat[i] to flat[i + 1])
            i += 2
        }
        return out
    }

    internal external fun nativeIdlCall(op: Int, args: ByteArray): ByteArray
    internal external fun nativeIdlCanvasCreate(surface: Surface, width: Int, height: Int): Long
    private external fun nativeAbiVersion(): Int
    private external fun nativeHasWgpu(): Int
    private external fun nativeCreate(
        surface: Surface,
        width: Int,
        height: Int,
        requiredFeaturesMask: Int,
    ): Long
    private external fun nativeLastCreateError(): String
    private external fun nativeDestroy(handle: Long)
    private external fun nativeResize(handle: Long, width: Int, height: Int)
    private external fun nativeSetFragmentShader(handle: Long, fs: String): Boolean
    private external fun nativeSetPlaying(handle: Long, playing: Boolean)
    private external fun nativeTick(handle: Long, dtSecs: Float): Boolean
    private external fun nativeGetCurrentTexture(handle: Long): Boolean
    private external fun nativeCreateCurrentView(handle: Long): Long
    private external fun nativePresent(handle: Long): Boolean
    private external fun nativePreferredFormat(handle: Long): Int
    private external fun nativeSubmitOpsSurface(handle: Long, ops: ByteArray): Boolean
    private external fun nativeResetDriveMode(handle: Long): Boolean
    private external fun nativeSurfaceAvailableFeatures(handle: Long): Int
    private external fun nativeSurfaceEnabledFeatures(handle: Long): Int
    private external fun nativeSurfaceLimits(handle: Long): LongArray?
    private external fun nativeBackendId(handle: Long): String
    private external fun nativeLastErrorCode(handle: Long): String
    private external fun nativeLastErrorMessage(handle: Long): String
    private external fun nativeDrainErrors(handle: Long): Array<String>
    private external fun nativeCreateOffscreenDevice(requiredFeaturesMask: Int): Long
    private external fun nativeDestroyOffscreenDevice(handle: Long)
    private external fun nativeOffscreenBackendId(handle: Long): String
    private external fun nativeDeviceAvailableFeatures(handle: Long): Int
    private external fun nativeDeviceEnabledFeatures(handle: Long): Int
    private external fun nativeDeviceLimits(handle: Long): LongArray?
    private external fun nativeComputeReadback(
        handle: Long,
        wgsl: String,
        input: FloatArray,
        workgroupCountX: Int,
    ): FloatArray?
    private external fun nativeCreateBuffer(deviceHandle: Long, sizeBytes: Long, usage: Int): Long
    private external fun nativeWriteBuffer(
        deviceHandle: Long,
        bufferHandle: Long,
        offset: Long,
        data: ByteArray,
    ): Boolean
    private external fun nativeDestroyBuffer(deviceHandle: Long, bufferHandle: Long)
    private external fun nativeCreateShaderModule(deviceHandle: Long, wgsl: String): Long
    private external fun nativeDestroyShaderModule(deviceHandle: Long, module: Long)
    private external fun nativeCreateBindGroupLayout(deviceHandle: Long, blob: ByteArray): Long
    private external fun nativeDestroyBindGroupLayout(deviceHandle: Long, layout: Long)
    private external fun nativeCreatePipelineLayout(deviceHandle: Long, blob: ByteArray): Long
    private external fun nativeDestroyPipelineLayout(deviceHandle: Long, layout: Long)
    private external fun nativeCreateComputePipeline(
        deviceHandle: Long,
        layout: Long,
        module: Long,
        entryPoint: String,
    ): Long
    private external fun nativeDestroyComputePipeline(deviceHandle: Long, pipeline: Long)
    private external fun nativeCreateBindGroup(deviceHandle: Long, layout: Long, blob: ByteArray): Long
    private external fun nativeDestroyBindGroup(deviceHandle: Long, group: Long)
    private external fun nativeSubmitOps(deviceHandle: Long, ops: ByteArray): Boolean
    private external fun nativeMapRead(deviceHandle: Long, buffer: Long, out: ByteArray): Int
    private external fun nativeCreateTexture(
        deviceHandle: Long,
        width: Int,
        height: Int,
        format: Int,
        usage: Int,
        mipLevelCount: Int,
    ): Long
    private external fun nativeCreateTextureEx(
        deviceHandle: Long,
        width: Int,
        height: Int,
        format: Int,
        usage: Int,
        mipLevelCount: Int,
        depthOrArrayLayers: Int,
        viewDimension: Int,
    ): Long
    private external fun nativeDestroyTexture(deviceHandle: Long, texture: Long)
    private external fun nativeCreateTextureView(
        deviceHandle: Long,
        texture: Long,
        baseMipLevel: Int,
        mipLevelCount: Int,
    ): Long
    private external fun nativeCreateTextureViewEx(
        deviceHandle: Long,
        texture: Long,
        baseMipLevel: Int,
        mipLevelCount: Int,
        baseArrayLayer: Int,
        arrayLayerCount: Int,
        dimension: Int,
    ): Long
    private external fun nativeCreateQuerySet(deviceHandle: Long, type: Int, count: Int): Long
    private external fun nativeDestroyQuerySet(deviceHandle: Long, querySet: Long)
    private external fun nativeResolveQuerySet(
        deviceHandle: Long,
        querySet: Long,
        firstQuery: Int,
        queryCount: Int,
        destination: Long,
        destinationOffset: Long,
    ): Boolean
    private external fun nativeTimestampPeriod(deviceHandle: Long): Float
    private external fun nativeDestroyTextureView(deviceHandle: Long, view: Long)
    private external fun nativeWriteTexture(
        deviceHandle: Long,
        texture: Long,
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
    ): Boolean
    private external fun nativeCreateSampler(deviceHandle: Long, descriptor: ByteArray): Long
    private external fun nativeDestroySampler(deviceHandle: Long, sampler: Long)
    private external fun nativeCreateRenderPipeline(
        deviceHandle: Long,
        layout: Long,
        vs: Long,
        vsEntry: String,
        fs: Long,
        fsEntry: String,
        colorFormat: Int,
        vertexBlob: ByteArray,
    ): Long
    private external fun nativeDestroyRenderPipeline(deviceHandle: Long, pipeline: Long)
    private external fun nativeCreateModel(surface: Surface, width: Int, height: Int): Long
    private external fun nativeDestroyModel(handle: Long)
    private external fun nativeResizeModel(handle: Long, width: Int, height: Int)
    private external fun nativeSetMeshes(handle: Long, verts: FloatArray, indices: IntArray): Boolean
    private external fun nativeSetFrame(
        handle: Long,
        mvp: FloatArray,
        color: FloatArray,
        lit: Boolean,
        lightDir: FloatArray,
    )
    private external fun nativeSetModelMaterial(handle: Long, metallic: Float, roughness: Float)
    private external fun nativeSetModelEye(handle: Long, eye: FloatArray)
    private external fun nativeSetModelLights(
        handle: Long,
        dirs: FloatArray,
        colors: FloatArray,
        intensities: FloatArray,
    )
    private external fun nativeSetModelBaseColorRgba(
        handle: Long,
        rgba: ByteArray,
        width: Int,
        height: Int,
    ): Boolean
    private external fun nativeClearModelBaseColor(handle: Long)
    private external fun nativeSetPlayingModel(handle: Long, playing: Boolean)
    private external fun nativeTickModel(handle: Long, dtSecs: Float): Boolean
    private external fun nativeBackendIdModel(handle: Long): String
    private external fun nativeLastErrorCodeModel(handle: Long): String
    private external fun nativeLastErrorMessageModel(handle: Long): String
    private external fun nativeDrainErrorsModel(handle: Long): Array<String>
}

actual object WgpuRuntime {
    actual fun createInstance(): Instance = Instance(AndroidWgpuPlatform)

    actual fun isLibraryLoaded(): Boolean = AndroidWgpuPlatform.isLibraryLoaded()

    actual fun isAvailable(): Boolean = AndroidWgpuPlatform.isAvailable()

    actual fun blockedMessage(): String = AndroidWgpuPlatform.blockedMessage()
}

fun androidPlatform(): AndroidWgpuPlatform = AndroidWgpuPlatform
