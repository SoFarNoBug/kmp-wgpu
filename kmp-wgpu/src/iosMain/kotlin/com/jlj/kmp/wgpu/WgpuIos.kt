@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.jlj.kmp.wgpu

import kmp.wgpu.native.cinterop.kmp_wgpu_abi_version
import kmp.wgpu.native.cinterop.kmp_wgpu_device_available_features
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_bind_group
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_bind_group_layout
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_buffer
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_compute_pipeline
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_pipeline_layout
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_render_pipeline
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_sampler
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_shader_module
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_query_set
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_texture
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_texture_ex
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_texture_view
import kmp.wgpu.native.cinterop.kmp_wgpu_device_create_texture_view_ex
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_bind_group
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_bind_group_layout
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_buffer
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_compute_pipeline
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_pipeline_layout
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_query_set
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_render_pipeline
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_sampler
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_shader_module
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_texture
import kmp.wgpu.native.cinterop.kmp_wgpu_device_destroy_texture_view
import kmp.wgpu.native.cinterop.kmp_wgpu_device_resolve_query_set
import kmp.wgpu.native.cinterop.kmp_wgpu_device_timestamp_period
import kmp.wgpu.native.cinterop.kmp_wgpu_device_enabled_features
import kmp.wgpu.native.cinterop.kmp_wgpu_device_limits
import kmp.wgpu.native.cinterop.kmp_wgpu_device_map_read
import kmp.wgpu.native.cinterop.kmp_wgpu_device_submit_ops
import kmp.wgpu.native.cinterop.kmp_wgpu_device_write_buffer
import kmp.wgpu.native.cinterop.kmp_wgpu_device_write_texture
import kmp.wgpu.native.cinterop.kmp_wgpu_has_wgpu
import kmp.wgpu.native.cinterop.kmp_wgpu_last_create_error
import kmp.wgpu.native.cinterop.kmp_wgpu_model_backend_id
import kmp.wgpu.native.cinterop.kmp_wgpu_model_create_metal
import kmp.wgpu.native.cinterop.kmp_wgpu_model_destroy
import kmp.wgpu.native.cinterop.kmp_wgpu_model_last_error_code
import kmp.wgpu.native.cinterop.kmp_wgpu_model_last_error_message
import kmp.wgpu.native.cinterop.kmp_wgpu_model_resize
import kmp.wgpu.native.cinterop.kmp_wgpu_model_clear_base_color
import kmp.wgpu.native.cinterop.kmp_wgpu_model_set_base_color_rgba
import kmp.wgpu.native.cinterop.kmp_wgpu_model_set_eye
import kmp.wgpu.native.cinterop.kmp_wgpu_model_set_frame
import kmp.wgpu.native.cinterop.kmp_wgpu_model_set_lights
import kmp.wgpu.native.cinterop.kmp_wgpu_model_set_material
import kmp.wgpu.native.cinterop.kmp_wgpu_model_set_meshes
import kmp.wgpu.native.cinterop.kmp_wgpu_model_set_playing
import kmp.wgpu.native.cinterop.kmp_wgpu_model_tick
import kmp.wgpu.native.cinterop.kmp_wgpu_session_available_features
import kmp.wgpu.native.cinterop.kmp_wgpu_session_backend_id
import kmp.wgpu.native.cinterop.kmp_wgpu_session_create_current_view
import kmp.wgpu.native.cinterop.kmp_wgpu_session_create_metal
import kmp.wgpu.native.cinterop.kmp_wgpu_session_destroy
import kmp.wgpu.native.cinterop.kmp_wgpu_session_enabled_features
import kmp.wgpu.native.cinterop.kmp_wgpu_session_get_current_texture
import kmp.wgpu.native.cinterop.kmp_wgpu_session_last_error_code
import kmp.wgpu.native.cinterop.kmp_wgpu_session_last_error_message
import kmp.wgpu.native.cinterop.kmp_wgpu_session_limits
import kmp.wgpu.native.cinterop.kmp_wgpu_session_preferred_format
import kmp.wgpu.native.cinterop.kmp_wgpu_session_present
import kmp.wgpu.native.cinterop.kmp_wgpu_session_reset_drive_mode
import kmp.wgpu.native.cinterop.kmp_wgpu_session_resize
import kmp.wgpu.native.cinterop.kmp_wgpu_session_set_fragment_shader
import kmp.wgpu.native.cinterop.kmp_wgpu_session_set_playing
import kmp.wgpu.native.cinterop.kmp_wgpu_session_submit_ops
import kmp.wgpu.native.cinterop.kmp_wgpu_session_tick
import kotlin.concurrent.Volatile
import kotlinx.cinterop.ByteVar
import kotlinx.cinterop.COpaquePointer
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.ULongVar
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.allocArray
import kotlinx.cinterop.UByteVar
import kotlinx.cinterop.get
import kotlinx.cinterop.memScoped
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.toKString
import kotlinx.cinterop.usePinned

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: iOS kmp-wgpu 绑定；cinterop → KmpWgpuNative.xcframework（ADR 0009 C ABI）。
 * 粗粒度能力块：create / tick / resize / destroy；无逐 draw FFI。
 * App 仍须链 KmpWgpuNative.xcframework（与今日 Xcode 直链一致）。
 */

actual typealias WgpuHandle = Long

actual fun currentThreadId(): Long = platform.posix.pthread_self()!!.rawValue.toLong()

object IosWgpuPlatform : WgpuPlatform {
    @Volatile
    private var _probed: Boolean? = null

    override fun isLibraryLoaded(): Boolean {
        val cached = _probed
        if (cached != null) return cached
        val ok = runCatching {
            kmp_wgpu_abi_version()
            true
        }.getOrDefault(false)
        _probed = ok
        return ok
    }

    override fun isAvailable(): Boolean =
        isLibraryLoaded() && runCatching { kmp_wgpu_has_wgpu() }.getOrDefault(0u) == 1u

    override fun blockedMessage(): String {
        return if (!isLibraryLoaded()) {
            "kmp-wgpu BLOCKED: KmpWgpuNative.xcframework missing (run kmp-wgpu-native/build-ios.sh). No silent non-wgpu stack."
        } else {
            "kmp-wgpu BLOCKED: kmp_wgpu_native linked but has_wgpu=0. No silent GLES stand-in."
        }
    }

    override fun destroySurfaceDevice(handle: WgpuHandle) {
        if (handle == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_session_destroy(handle.toULong()) }
    }

    override fun createOffscreenDevice(requiredFeaturesMask: Int): WgpuHandle {
        if (!isLibraryLoaded()) return 0L
        return runCatching {
            kmp_wgpu_device_create(requiredFeaturesMask.toUInt()).toLong()
        }.getOrDefault(0L)
    }

    override fun destroyOffscreenDevice(handle: WgpuHandle) {
        if (handle == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy(handle.toULong()) }
    }

    override fun createBuffer(deviceHandle: WgpuHandle, sizeBytes: Long, usage: Int): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            kmp_wgpu_device_create_buffer(deviceHandle.toULong(), sizeBytes.toULong(), usage.toUInt()).toLong()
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
        if (data.isEmpty()) return false
        return data.usePinned { pinned ->
            runCatching {
                kmp_wgpu_device_write_buffer(
                    deviceHandle.toULong(),
                    bufferHandle.toULong(),
                    offset.toULong(),
                    pinned.addressOf(0).reinterpret(),
                    data.size.toUInt(),
                ) == 1u
            }.getOrDefault(false)
        }
    }

    override fun destroyBuffer(deviceHandle: WgpuHandle, bufferHandle: WgpuHandle) {
        if (bufferHandle == 0L || !isLibraryLoaded()) return
        runCatching {
            kmp_wgpu_device_destroy_buffer(deviceHandle.toULong(), bufferHandle.toULong())
        }
    }

    override fun lastGpuError(): String = lastCreateError()

    override fun createShaderModule(deviceHandle: WgpuHandle, wgsl: String): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            kmp_wgpu_device_create_shader_module(deviceHandle.toULong(), wgsl).toLong()
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyShaderModule(deviceHandle: WgpuHandle, module: WgpuHandle) {
        if (module == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_shader_module(deviceHandle.toULong(), module.toULong()) }
    }

    override fun createBindGroupLayout(deviceHandle: WgpuHandle, entries: ByteArray): WgpuHandle? =
        createFromBlob(deviceHandle, entries) { dev, ptr, len ->
            kmp_wgpu_device_create_bind_group_layout(dev, ptr, len).toLong()
        }

    override fun destroyBindGroupLayout(deviceHandle: WgpuHandle, layout: WgpuHandle) {
        if (layout == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_bind_group_layout(deviceHandle.toULong(), layout.toULong()) }
    }

    override fun createPipelineLayout(deviceHandle: WgpuHandle, layouts: ByteArray): WgpuHandle? =
        createFromBlob(deviceHandle, layouts) { dev, ptr, len ->
            kmp_wgpu_device_create_pipeline_layout(dev, ptr, len).toLong()
        }

    override fun destroyPipelineLayout(deviceHandle: WgpuHandle, layout: WgpuHandle) {
        if (layout == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_pipeline_layout(deviceHandle.toULong(), layout.toULong()) }
    }

    override fun createComputePipeline(
        deviceHandle: WgpuHandle,
        pipelineLayout: WgpuHandle,
        module: WgpuHandle,
        entryPoint: String,
    ): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            kmp_wgpu_device_create_compute_pipeline(
                deviceHandle.toULong(),
                pipelineLayout.toULong(),
                module.toULong(),
                entryPoint,
            ).toLong()
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyComputePipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle) {
        if (pipeline == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_compute_pipeline(deviceHandle.toULong(), pipeline.toULong()) }
    }

    override fun createBindGroup(deviceHandle: WgpuHandle, layout: WgpuHandle, entries: ByteArray): WgpuHandle? {
        if (deviceHandle == 0L || layout == 0L || entries.isEmpty() || !isLibraryLoaded()) return null
        return entries.usePinned { pinned ->
            val h = runCatching {
                kmp_wgpu_device_create_bind_group(
                    deviceHandle.toULong(),
                    layout.toULong(),
                    pinned.addressOf(0).reinterpret(),
                    entries.size.toUInt(),
                ).toLong()
            }.getOrDefault(0L)
            h.takeIf { it != 0L }
        }
    }

    override fun destroyBindGroup(deviceHandle: WgpuHandle, group: WgpuHandle) {
        if (group == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_bind_group(deviceHandle.toULong(), group.toULong()) }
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
            kmp_wgpu_device_create_texture(
                deviceHandle.toULong(),
                width.toUInt(),
                height.toUInt(),
                format.toUInt(),
                usage.toUInt(),
                mipLevelCount.toUInt(),
            ).toLong()
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyTexture(deviceHandle: WgpuHandle, texture: WgpuHandle) {
        if (texture == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_texture(deviceHandle.toULong(), texture.toULong()) }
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
            kmp_wgpu_device_create_texture_ex(
                deviceHandle.toULong(),
                width.toUInt(),
                height.toUInt(),
                format.toUInt(),
                usage.toUInt(),
                mipLevelCount.toUInt(),
                depthOrArrayLayers.toUInt(),
                viewDimension.toUInt(),
            ).toLong()
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun createTextureView(
        deviceHandle: WgpuHandle,
        texture: WgpuHandle,
        baseMipLevel: Int,
        mipLevelCount: Int,
    ): WgpuHandle? {
        if (deviceHandle == 0L || texture == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            kmp_wgpu_device_create_texture_view(
                deviceHandle.toULong(),
                texture.toULong(),
                baseMipLevel.toUInt(),
                mipLevelCount.toUInt(),
            ).toLong()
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
            kmp_wgpu_device_create_texture_view_ex(
                deviceHandle.toULong(),
                texture.toULong(),
                baseMipLevel.toUInt(),
                mipLevelCount.toUInt(),
                baseArrayLayer.toUInt(),
                arrayLayerCount.toUInt(),
                dimension.toUInt(),
            ).toLong()
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun createQuerySet(deviceHandle: WgpuHandle, type: Int, count: Int): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            kmp_wgpu_device_create_query_set(deviceHandle.toULong(), type.toUInt(), count.toUInt()).toLong()
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroyQuerySet(deviceHandle: WgpuHandle, querySet: WgpuHandle) {
        if (querySet == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_query_set(deviceHandle.toULong(), querySet.toULong()) }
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
            kmp_wgpu_device_resolve_query_set(
                deviceHandle.toULong(),
                querySet.toULong(),
                firstQuery.toUInt(),
                queryCount.toUInt(),
                destination.toULong(),
                destinationOffset.toULong(),
            ) != 0u
        }.getOrDefault(false)
    }

    override fun timestampPeriod(deviceHandle: WgpuHandle): Float {
        if (deviceHandle == 0L || !isLibraryLoaded()) return 0f
        return runCatching { kmp_wgpu_device_timestamp_period(deviceHandle.toULong()) }.getOrDefault(0f)
    }

    override fun destroyTextureView(deviceHandle: WgpuHandle, view: WgpuHandle) {
        if (view == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_texture_view(deviceHandle.toULong(), view.toULong()) }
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
            data.usePinned { pinned ->
                kmp_wgpu_device_write_texture(
                    deviceHandle.toULong(),
                    texture.toULong(),
                    mipLevel.toUInt(),
                    originX.toUInt(),
                    originY.toUInt(),
                    width.toUInt(),
                    height.toUInt(),
                    depth.toUInt(),
                    pinned.addressOf(0).reinterpret(),
                    data.size.toUInt(),
                    dataOffset.toUInt(),
                    bytesPerRow.toUInt(),
                    rowsPerImage.toUInt(),
                ).toInt() == 1
            }
        }.getOrDefault(false)
    }

    override fun createSampler(deviceHandle: WgpuHandle, descriptor: ByteArray): WgpuHandle? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            descriptor.usePinned { pinned ->
                kmp_wgpu_device_create_sampler(
                    deviceHandle.toULong(),
                    pinned.addressOf(0).reinterpret(),
                    descriptor.size.toUInt(),
                ).toLong()
            }
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun destroySampler(deviceHandle: WgpuHandle, sampler: WgpuHandle) {
        if (sampler == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_sampler(deviceHandle.toULong(), sampler.toULong()) }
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
        return vertexLayouts.usePinned { pinned ->
            val h = runCatching {
                kmp_wgpu_device_create_render_pipeline(
                    deviceHandle.toULong(),
                    (pipelineLayout ?: 0L).toULong(),
                    vsModule.toULong(),
                    vsEntry,
                    fsModule.toULong(),
                    fsEntry,
                    colorFormat.toUInt(),
                    pinned.addressOf(0).reinterpret(),
                    vertexLayouts.size.toUInt(),
                ).toLong()
            }.getOrDefault(0L)
            h.takeIf { it != 0L }
        }
    }

    override fun destroyRenderPipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle) {
        if (pipeline == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_device_destroy_render_pipeline(deviceHandle.toULong(), pipeline.toULong()) }
    }

    override fun submitOps(deviceHandle: WgpuHandle, ops: ByteArray): Boolean {
        if (deviceHandle == 0L || ops.isEmpty() || !isLibraryLoaded()) return false
        return ops.usePinned { pinned ->
            runCatching {
                kmp_wgpu_device_submit_ops(
                    deviceHandle.toULong(),
                    pinned.addressOf(0).reinterpret(),
                    ops.size.toUInt(),
                ) == 1u
            }.getOrDefault(false)
        }
    }

    override fun surfaceGetCurrentTexture(surfaceHandle: WgpuHandle): Boolean {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return false
        return runCatching {
            kmp_wgpu_session_get_current_texture(surfaceHandle.toULong()) == 1u
        }.getOrDefault(false)
    }

    override fun surfaceCreateCurrentView(surfaceHandle: WgpuHandle): WgpuHandle? {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return null
        val h = runCatching {
            kmp_wgpu_session_create_current_view(surfaceHandle.toULong()).toLong()
        }.getOrDefault(0L)
        return h.takeIf { it != 0L }
    }

    override fun surfacePresent(surfaceHandle: WgpuHandle): Boolean {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return false
        return runCatching {
            kmp_wgpu_session_present(surfaceHandle.toULong()) == 1u
        }.getOrDefault(false)
    }

    override fun surfacePreferredFormat(surfaceHandle: WgpuHandle): Int {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching {
            kmp_wgpu_session_preferred_format(surfaceHandle.toULong()).toInt()
        }.getOrDefault(0)
    }

    override fun surfaceSubmitOps(surfaceHandle: WgpuHandle, ops: ByteArray): Boolean {
        if (surfaceHandle == 0L || ops.isEmpty() || !isLibraryLoaded()) return false
        return ops.usePinned { pinned ->
            runCatching {
                kmp_wgpu_session_submit_ops(
                    surfaceHandle.toULong(),
                    pinned.addressOf(0).reinterpret(),
                    ops.size.toUInt(),
                ) == 1u
            }.getOrDefault(false)
        }
    }

    override fun surfaceLastErrorMessage(surfaceHandle: WgpuHandle): String =
        lastErrorMessage(surfaceHandle)

    override fun surfaceResetDriveMode(surfaceHandle: WgpuHandle): Boolean {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return false
        return runCatching {
            kmp_wgpu_session_reset_drive_mode(surfaceHandle.toULong()) == 1u
        }.getOrDefault(false)
    }

    override fun deviceAvailableFeatures(deviceHandle: WgpuHandle): Int {
        if (deviceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching {
            kmp_wgpu_device_available_features(deviceHandle.toULong()).toInt()
        }.getOrDefault(0)
    }

    override fun deviceEnabledFeatures(deviceHandle: WgpuHandle): Int {
        if (deviceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching {
            kmp_wgpu_device_enabled_features(deviceHandle.toULong()).toInt()
        }.getOrDefault(0)
    }

    override fun deviceLimits(deviceHandle: WgpuHandle): LongArray? {
        if (deviceHandle == 0L || !isLibraryLoaded()) return null
        return memScoped {
            val out = allocArray<ULongVar>(4)
            val ok = runCatching {
                kmp_wgpu_device_limits(deviceHandle.toULong(), out) == 1u
            }.getOrDefault(false)
            if (!ok) return@memScoped null
            longArrayOf(out[0].toLong(), out[1].toLong(), out[2].toLong(), out[3].toLong())
        }
    }

    override fun surfaceAvailableFeatures(surfaceHandle: WgpuHandle): Int {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching {
            kmp_wgpu_session_available_features(surfaceHandle.toULong()).toInt()
        }.getOrDefault(0)
    }

    override fun surfaceEnabledFeatures(surfaceHandle: WgpuHandle): Int {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return 0
        return runCatching {
            kmp_wgpu_session_enabled_features(surfaceHandle.toULong()).toInt()
        }.getOrDefault(0)
    }

    override fun surfaceLimits(surfaceHandle: WgpuHandle): LongArray? {
        if (surfaceHandle == 0L || !isLibraryLoaded()) return null
        return memScoped {
            val out = allocArray<ULongVar>(4)
            val ok = runCatching {
                kmp_wgpu_session_limits(surfaceHandle.toULong(), out) == 1u
            }.getOrDefault(false)
            if (!ok) return@memScoped null
            longArrayOf(out[0].toLong(), out[1].toLong(), out[2].toLong(), out[3].toLong())
        }
    }

    override fun mapRead(deviceHandle: WgpuHandle, buffer: WgpuHandle, out: ByteArray): Int {
        if (deviceHandle == 0L || buffer == 0L || out.isEmpty() || !isLibraryLoaded()) return -1
        return out.usePinned { pinned ->
            val n = runCatching {
                kmp_wgpu_device_map_read(
                    deviceHandle.toULong(),
                    buffer.toULong(),
                    pinned.addressOf(0).reinterpret(),
                    out.size.toUInt(),
                ).toInt()
            }.getOrDefault(0)
            if (n <= 0) -1 else n
        }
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

    private fun createFromBlob(
        deviceHandle: WgpuHandle,
        blob: ByteArray,
        call: (ULong, CPointer<UByteVar>, UInt) -> Long,
    ): WgpuHandle? {
        if (deviceHandle == 0L || blob.isEmpty() || !isLibraryLoaded()) return null
        return blob.usePinned { pinned ->
            val h = runCatching {
                call(deviceHandle.toULong(), pinned.addressOf(0).reinterpret(), blob.size.toUInt())
            }.getOrDefault(0L)
            h.takeIf { it != 0L }
        }
    }

    fun createSurfaceDeviceFromMetalLayer(
        layer: COpaquePointer?,
        width: Int,
        height: Int,
        requiredFeaturesMask: Int = 0,
    ): SurfaceDevice? {
        if (layer == null || !isLibraryLoaded()) return null
        val handle = runCatching {
            kmp_wgpu_session_create_metal(
                layer,
                width.coerceAtLeast(1).toUInt(),
                height.coerceAtLeast(1).toUInt(),
                requiredFeaturesMask.toUInt(),
            ).toLong()
        }.getOrDefault(0L)
        if (handle == 0L) return null
        return SurfaceDevice(handle, this)
    }

    fun abiVersion(): Int {
        if (!isLibraryLoaded()) return 0
        return runCatching { kmp_wgpu_abi_version().toInt() }.getOrDefault(0)
    }

    fun lastCreateError(): String {
        if (!isLibraryLoaded()) return ""
        return readCStringBuf { buf, len ->
            kmp_wgpu_last_create_error(buf, len)
        }
    }

    fun resize(handle: WgpuHandle, width: Int, height: Int) {
        if (handle == 0L) return
        runCatching {
            kmp_wgpu_session_resize(
                handle.toULong(),
                width.coerceAtLeast(1).toUInt(),
                height.coerceAtLeast(1).toUInt(),
            )
        }
    }

    fun setFragmentShader(handle: WgpuHandle, fs: String): Boolean {
        if (handle == 0L || !isLibraryLoaded()) return false
        return runCatching {
            kmp_wgpu_session_set_fragment_shader(handle.toULong(), fs) == 1u
        }.getOrDefault(false)
    }

    fun setPlaying(handle: WgpuHandle, playing: Boolean) {
        if (handle == 0L || !isLibraryLoaded()) return
        runCatching {
            kmp_wgpu_session_set_playing(handle.toULong(), if (playing) 1u else 0u)
        }
    }

    fun tick(handle: WgpuHandle, dtSecs: Float): Boolean {
        if (handle == 0L) return false
        return runCatching {
            kmp_wgpu_session_tick(handle.toULong(), dtSecs) == 1u
        }.getOrDefault(false)
    }

    fun backendId(handle: WgpuHandle): String {
        if (handle == 0L) return "wgpu-blocked"
        return readCStringBuf { buf, len ->
            kmp_wgpu_session_backend_id(handle.toULong(), buf, len)
        }.ifBlank { "wgpu-m0" }
    }

    override fun surfaceBackendId(surfaceHandle: WgpuHandle): String = backendId(surfaceHandle)

    fun lastErrorCode(handle: WgpuHandle): String {
        if (handle == 0L) return ""
        return readCStringBuf { buf, len ->
            kmp_wgpu_session_last_error_code(handle.toULong(), buf, len)
        }
    }

    fun lastErrorMessage(handle: WgpuHandle): String {
        if (handle == 0L) return ""
        return readCStringBuf { buf, len ->
            kmp_wgpu_session_last_error_message(handle.toULong(), buf, len)
        }
    }

    /**
     * iOS C ABI 无 drain；用 last_error 合成最多一条（对齐壳侧原先单错误读法）。
     */
    fun drainErrors(handle: WgpuHandle): List<Pair<String, String>> {
        if (handle == 0L) return emptyList()
        val code = lastErrorCode(handle)
        val msg = lastErrorMessage(handle)
        if (code.isBlank() && msg.isBlank()) return emptyList()
        return listOf(code to msg)
    }

    // --- ModelPass（与 Fullscreen Session 分表）---

    fun createModelFromMetalLayer(layer: COpaquePointer?, width: Int, height: Int): Long {
        if (layer == null || !isLibraryLoaded()) return 0L
        return runCatching {
            kmp_wgpu_model_create_metal(
                layer,
                width.coerceAtLeast(1).toUInt(),
                height.coerceAtLeast(1).toUInt(),
            ).toLong()
        }.getOrDefault(0L)
    }

    fun destroyModel(handle: Long) {
        if (handle == 0L || !isLibraryLoaded()) return
        runCatching { kmp_wgpu_model_destroy(handle.toULong()) }
    }

    fun resizeModel(handle: Long, width: Int, height: Int) {
        if (handle == 0L) return
        runCatching {
            kmp_wgpu_model_resize(
                handle.toULong(),
                width.coerceAtLeast(1).toUInt(),
                height.coerceAtLeast(1).toUInt(),
            )
        }
    }

    fun setMeshesModel(handle: Long, verts: FloatArray, indices: IntArray): Boolean {
        if (handle == 0L) return false
        return runCatching {
            if (verts.isEmpty() || indices.isEmpty()) {
                kmp_wgpu_model_set_meshes(handle.toULong(), null, 0u, null, 0u) == 1u
            } else {
                verts.usePinned { vp ->
                    indices.usePinned { ip ->
                        kmp_wgpu_model_set_meshes(
                            handle.toULong(),
                            vp.addressOf(0),
                            verts.size.toUInt(),
                            ip.addressOf(0),
                            indices.size.toUInt(),
                        ) == 1u
                    }
                }
            }
        }.getOrDefault(false)
    }

    fun setFrameModel(
        handle: Long,
        mvp: FloatArray,
        color: FloatArray,
        lit: Boolean,
        lightDir: FloatArray,
    ) {
        if (handle == 0L) return
        if (mvp.size < 16 || color.size < 4 || lightDir.size < 3) return
        runCatching {
            mvp.usePinned { mp ->
                color.usePinned { cp ->
                    lightDir.usePinned { lp ->
                        kmp_wgpu_model_set_frame(
                            handle.toULong(),
                            mp.addressOf(0),
                            cp.addressOf(0),
                            if (lit) 1u else 0u,
                            lp.addressOf(0),
                        )
                    }
                }
            }
        }
    }

    fun setModelMaterial(handle: Long, metallic: Float, roughness: Float) {
        if (handle == 0L) return
        runCatching {
            kmp_wgpu_model_set_material(handle.toULong(), metallic, roughness)
        }
    }

    fun setModelEye(handle: Long, eye: FloatArray) {
        if (handle == 0L || eye.size < 3) return
        runCatching {
            eye.usePinned { ep ->
                kmp_wgpu_model_set_eye(handle.toULong(), ep.addressOf(0))
            }
        }
    }

    fun setModelLights(
        handle: Long,
        dirs: FloatArray,
        colors: FloatArray,
        intensities: FloatArray,
    ) {
        if (handle == 0L) return
        val n = (dirs.size / 3).coerceAtMost(colors.size / 3).coerceAtMost(intensities.size).coerceAtMost(8)
        if (n <= 0) {
            runCatching {
                kmp_wgpu_model_set_lights(handle.toULong(), null, null, null, 0u)
            }
            return
        }
        runCatching {
            dirs.usePinned { dp ->
                colors.usePinned { cp ->
                    intensities.usePinned { ip ->
                        kmp_wgpu_model_set_lights(
                            handle.toULong(),
                            dp.addressOf(0),
                            cp.addressOf(0),
                            ip.addressOf(0),
                            n.toUInt(),
                        )
                    }
                }
            }
        }
    }

    fun setModelBaseColorRgba(handle: Long, rgba: ByteArray, width: Int, height: Int): Boolean {
        if (handle == 0L || width <= 0 || height <= 0) return false
        return runCatching {
            rgba.usePinned { rp ->
                kmp_wgpu_model_set_base_color_rgba(
                    handle.toULong(),
                    rp.addressOf(0).reinterpret<UByteVar>(),
                    rgba.size.toUInt(),
                    width.toUInt(),
                    height.toUInt(),
                ) == 1u
            }
        }.getOrDefault(false)
    }

    fun clearModelBaseColor(handle: Long) {
        if (handle == 0L) return
        runCatching {
            kmp_wgpu_model_clear_base_color(handle.toULong())
        }
    }

    fun setPlayingModel(handle: Long, playing: Boolean) {
        if (handle == 0L || !isLibraryLoaded()) return
        runCatching {
            kmp_wgpu_model_set_playing(handle.toULong(), if (playing) 1u else 0u)
        }
    }

    fun tickModel(handle: Long, dtSecs: Float): Boolean {
        if (handle == 0L) return false
        return runCatching {
            kmp_wgpu_model_tick(handle.toULong(), dtSecs) == 1u
        }.getOrDefault(false)
    }

    fun backendIdModel(handle: Long): String {
        if (handle == 0L) return "wgpu-blocked"
        return readCStringBuf { buf, len ->
            kmp_wgpu_model_backend_id(handle.toULong(), buf, len)
        }.ifBlank { "wgpu-m0" }
    }

    fun lastErrorCodeModel(handle: Long): String {
        if (handle == 0L) return ""
        return readCStringBuf { buf, len ->
            kmp_wgpu_model_last_error_code(handle.toULong(), buf, len)
        }
    }

    fun lastErrorMessageModel(handle: Long): String {
        if (handle == 0L) return ""
        return readCStringBuf { buf, len ->
            kmp_wgpu_model_last_error_message(handle.toULong(), buf, len)
        }
    }

    fun drainErrorsModel(handle: Long): List<Pair<String, String>> {
        if (handle == 0L) return emptyList()
        val code = lastErrorCodeModel(handle)
        val msg = lastErrorMessageModel(handle)
        if (code.isBlank() && msg.isBlank()) return emptyList()
        return listOf(code to msg)
    }

    private fun readCStringBuf(block: (buf: CPointer<ByteVar>, len: UInt) -> UInt): String =
        memScoped {
            val cap = 512u
            val buf = allocArray<ByteVar>(cap.toInt())
            runCatching { block(buf, cap) }.getOrDefault(0u)
            if (buf[0].toInt() == 0) return@memScoped ""
            buf.toKString()
        }
}

actual object WgpuRuntime {
    actual fun createInstance(): Instance = Instance(IosWgpuPlatform)

    actual fun isLibraryLoaded(): Boolean = IosWgpuPlatform.isLibraryLoaded()

    actual fun isAvailable(): Boolean = IosWgpuPlatform.isAvailable()

    actual fun blockedMessage(): String = IosWgpuPlatform.blockedMessage()
}

fun iosPlatform(): IosWgpuPlatform = IosWgpuPlatform
