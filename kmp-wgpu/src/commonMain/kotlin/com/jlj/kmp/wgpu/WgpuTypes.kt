package com.jlj.kmp.wgpu

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: kmp-wgpu 类型面（ADR 0001）：细 API Device 与 Present SurfaceDevice 分表。
 */

/** GPU 实例入口（与库加载 / wasm 就绪绑定）。 */
class Instance(internal val platform: WgpuPlatform)

/** 逻辑适配器占位（随 SurfaceDevice 创建选取）。 */
class Adapter(internal val surfaceDevice: SurfaceDevice)

/**
 * 精选 optional Feature（ADR 0007）；ordinal → ABI 位旗 `1 shl ordinal`。
 */
enum class Feature {
    TextureCompressionBc,
    TextureCompressionEtc2,
    TextureCompressionAstc,
    Float32Filterable,
    Depth32FloatStencil8,
    Rg11B10UfloatRenderable,
    ;

    val mask: Int get() = 1 shl ordinal
}

/** Device / SurfaceDevice 实际夹紧后的精选 limits（ADR 0007）。 */
data class SupportedLimits(
    val maxTextureDimension2D: Int,
    val maxBufferSize: Long,
    val maxBindGroups: Int,
    val maxComputeWorkgroupsPerDimension: Int,
)

internal fun featureSetFromBits(bits: Int): Set<Feature> =
    Feature.entries.filter { (bits and it.mask) != 0 }.toSet()

/** ADR 0008：`Set<Feature>` → ABI 位旗。 */
fun featureBits(features: Set<Feature>): Int =
    features.fold(0) { acc, f -> acc or f.mask }

/** ADR 0008：`Set<Feature>` → ABI 位旗。 */
fun featureMaskFromSet(features: Set<Feature>): Int =
    features.fold(0) { acc, f -> acc or f.mask }

internal fun supportedLimitsFromFlat(flat: LongArray): SupportedLimits {
    require(flat.size >= 4) { "limits flat needs 4 entries" }
    return SupportedLimits(
        maxTextureDimension2D = flat[0].toInt(),
        maxBufferSize = flat[1],
        maxBindGroups = flat[2].toInt(),
        maxComputeWorkgroupsPerDimension = flat[3].toInt(),
    )
}

/**
 * Present 侧 Session 句柄壳（绑窗口 / Surface / MetalLayer / XComponent / Canvas）。
 * 与细 API [Device] 分表（ADR 0001）。0.5 起可承载细 Present（ADR 0006）；勿与离屏 Device 混用句柄。
 */
class SurfaceDevice(
    val handle: WgpuHandle,
    internal val platform: WgpuPlatform,
) {
    fun destroy() {
        platform.destroySurfaceDevice(handle)
    }

    /** 机器支持的精选 Feature（adapter 快照）。 */
    val availableFeatures: Set<Feature>
        get() = featureSetFromBits(platform.surfaceAvailableFeatures(handle))

    /** 已启用 Feature（0.6 占位，通常为空）。 */
    val features: Set<Feature>
        get() = featureSetFromBits(platform.surfaceEnabledFeatures(handle))

    fun hasFeature(feature: Feature): Boolean = feature in availableFeatures

    /** Device 夹紧后的精选 limits。 */
    val limits: SupportedLimits
        get() {
            val flat = platform.surfaceLimits(handle)
                ?: throw IllegalStateException(
                    platform.surfaceLastErrorMessage(handle).ifBlank { "surface limits unavailable" },
                )
            return supportedLimitsFromFlat(flat)
        }

    /** 如 `wgpu-m0` / `wgpu-m0-gl`；供上层 GLES 安全回退。 */
    val backendId: String
        get() = platform.surfaceBackendId(handle)

    /** P4：acquire swap（与同 Session Fullscreen tick 互斥）。 */
    fun surfaceGetCurrentTexture(): Boolean = platform.surfaceGetCurrentTexture(handle)

    fun surfaceCreateCurrentView(): WgpuHandle? = platform.surfaceCreateCurrentView(handle)

    fun surfacePresent(): Boolean = platform.surfacePresent(handle)

    fun surfacePreferredFormat(): Int = platform.surfacePreferredFormat(handle)

    fun surfaceSubmitOps(ops: ByteArray): Boolean = platform.surfaceSubmitOps(handle, ops)

    fun surfaceLastErrorMessage(): String = platform.surfaceLastErrorMessage(handle)

    /** 停旧泵 → Idle；Fine ↔ Fullscreen 切换前调用（pending 须已 present）。 */
    fun resetDriveMode(): Boolean = platform.surfaceResetDriveMode(handle)

    companion object {
        fun wrap(handle: WgpuHandle, platform: WgpuPlatform): SurfaceDevice =
            SurfaceDevice(handle, platform)
    }
}

/** 细 API 命令/视图归属：离屏 [Device] 或 Present [SurfaceDevice]（ADR 0006）。 */
sealed class FineGpuOwner {
    abstract val platform: WgpuPlatform
    /** 资源创建/销毁传入 native 的 Device 或 Present Session 句柄。 */
    abstract val resourceHandle: WgpuHandle
    abstract fun ensureOwnerThread()
    abstract fun submitOps(ops: ByteArray): Boolean
    abstract fun destroyTextureView(view: WgpuHandle)
    abstract fun sameAs(other: FineGpuOwner): Boolean

    class Offscreen(val device: Device) : FineGpuOwner() {
        override val platform: WgpuPlatform get() = device.platform
        override val resourceHandle: WgpuHandle get() = device.handle
        override fun ensureOwnerThread() = device.ensureOwnerThread()
        override fun submitOps(ops: ByteArray): Boolean = device.platform.submitOps(device.handle, ops)
        override fun destroyTextureView(view: WgpuHandle) {
            device.platform.destroyTextureView(device.handle, view)
        }
        override fun sameAs(other: FineGpuOwner): Boolean =
            other is Offscreen && other.device === device
    }

    class Present(val surfaceDevice: SurfaceDevice) : FineGpuOwner() {
        override val platform: WgpuPlatform get() = surfaceDevice.platform
        override val resourceHandle: WgpuHandle get() = surfaceDevice.handle
        override fun ensureOwnerThread() { /* Present 泵由宿主线程；与 Session 同线程约定 */ }
        override fun submitOps(ops: ByteArray): Boolean =
            surfaceDevice.surfaceSubmitOps(ops)
        override fun destroyTextureView(view: WgpuHandle) {
            surfaceDevice.platform.destroyTextureView(surfaceDevice.handle, view)
        }
        override fun sameAs(other: FineGpuOwner): Boolean =
            other is Present && other.surfaceDevice === surfaceDevice
    }
}

/**
 * 细 API 无窗口 Device（资源创建归属）。
 * 单线程亲和：创建线程为唯一允许调用线程（ADR 0001）。
 */
class Device internal constructor(
    val handle: WgpuHandle,
    internal val platform: WgpuPlatform,
    private val ownerThreadId: Long,
    private val destroyFn: (WgpuHandle) -> Unit,
) {
    private var alive: Boolean = true
    val queue: Queue = Queue(this)

    val isAlive: Boolean get() = alive

    /** 机器支持的精选 Feature（adapter 快照 · ADR 0007）。 */
    val availableFeatures: Set<Feature>
        get() {
            ensureOwnerThread()
            return featureSetFromBits(platform.deviceAvailableFeatures(handle))
        }

    /** 已启用 Feature（0.6 占位，通常为空）。 */
    val features: Set<Feature>
        get() {
            ensureOwnerThread()
            return featureSetFromBits(platform.deviceEnabledFeatures(handle))
        }

    fun hasFeature(feature: Feature): Boolean = feature in availableFeatures

    /** Device 夹紧后的精选 limits。 */
    val limits: SupportedLimits
        get() {
            ensureOwnerThread()
            val flat = platform.deviceLimits(handle)
                ?: throw IllegalStateException(platform.lastGpuError().ifBlank { "device limits unavailable" })
            return supportedLimitsFromFlat(flat)
        }

    fun ensureOwnerThread() {
        val cur = currentThreadId()
        if (cur != ownerThreadId) {
            throw IllegalStateException(
                "kmp-wgpu Device thread affinity violated: created on thread=$ownerThreadId, called on thread=$cur",
            )
        }
    }

    fun destroy() {
        ensureOwnerThread()
        if (!alive) return
        alive = false
        destroyFn(handle)
    }
}

/** 细 API Queue：submit + host 写入（近 WebGPU GPUQueue · ADR 0004）。 */
class Queue internal constructor(internal val device: Device) {
    fun submit(commandBuffer: CommandBuffer) {
        device.ensureOwnerThread()
        if (!device.isAlive) throw IllegalStateException("Device destroyed")
        if (!device.platform.submitOps(device.handle, commandBuffer.ops)) {
            throw IllegalStateException(device.platform.lastGpuError().ifBlank { "queue.submit failed" })
        }
    }

    fun writeBuffer(buffer: Buffer, offset: Long, data: ByteArray) {
        device.ensureOwnerThread()
        if (!device.isAlive) throw IllegalStateException("Device destroyed")
        if (!buffer.isAlive) throw IllegalStateException("Buffer destroyed")
        if (!buffer.owner.sameAs(FineGpuOwner.Offscreen(device))) {
            throw IllegalArgumentException("Buffer belongs to another Device")
        }
        if (offset < 0L || offset + data.size > buffer.size) {
            throw IllegalArgumentException("write out of range")
        }
        if (!device.platform.writeBuffer(device.handle, buffer.handle, offset, data)) {
            throw IllegalStateException(device.platform.lastGpuError().ifBlank { "writeBuffer failed" })
        }
    }

    fun writeTexture(
        destination: TexelCopyTextureInfo,
        data: ByteArray,
        dataLayout: TexelCopyBufferLayout,
        size: Extent3D,
    ) {
        device.ensureOwnerThread()
        if (!device.isAlive) throw IllegalStateException("Device destroyed")
        val tex = destination.texture
        if (!tex.isAlive) throw IllegalStateException("Texture destroyed")
        if (!tex.owner.sameAs(FineGpuOwner.Offscreen(device))) {
            throw IllegalArgumentException("Texture belongs to another Device")
        }
        if (size.width < 1 || size.height < 1 || size.depthOrArrayLayers < 1) {
            throw IllegalArgumentException("bad writeTexture size")
        }
        val bpr = dataLayout.bytesPerRow
        if (bpr != null && (bpr <= 0 || bpr % 256 != 0)) {
            throw IllegalArgumentException("bytesPerRow must be a positive multiple of 256 (got $bpr)")
        }
        val bytesPerRow = bpr ?: textureCopyBytesPerRow(size.width)
        val rowsPerImage = dataLayout.rowsPerImage ?: size.height
        if (!device.platform.writeTexture(
                device.handle,
                tex.handle,
                destination.mipLevel,
                destination.originX,
                destination.originY,
                size.width,
                size.height,
                size.depthOrArrayLayers,
                data,
                dataLayout.offset,
                bytesPerRow,
                rowsPerImage,
            )
        ) {
            throw IllegalStateException(device.platform.lastGpuError().ifBlank { "writeTexture failed" })
        }
    }
}

/**
 * 细 API Buffer。
 * P0：create / write / destroy；usage 见 [BufferUsage]。
 */
class Buffer internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
    val size: Long,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive
    /** 离屏路径兼容；Present 为 null。 */
    val device: Device? get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun destroy() {
        owner.ensureOwnerThread()
        if (!alive) return
        alive = false
        owner.platform.destroyBuffer(owner.resourceHandle, handle)
    }

    /** 同步 map 读（MAP_READ staging）。H5 无同步 → [mapReadAsync]。离屏与 Present 均可。 */
    fun mapRead(): ByteArray {
        owner.ensureOwnerThread()
        if (!alive) throw IllegalStateException("Buffer destroyed")
        val cap = size.toInt()
        val out = ByteArray(cap)
        val n = owner.platform.mapRead(owner.resourceHandle, handle, out)
        if (n < 0) {
            throw IllegalStateException(owner.platform.lastGpuError().ifBlank { "mapRead failed" })
        }
        return if (n == out.size) out else out.copyOf(n)
    }

    fun mapReadAsync(onDone: (Result<ByteArray>) -> Unit) {
        try {
            owner.ensureOwnerThread()
            if (!alive) {
                onDone(Result.failure(IllegalStateException("Buffer destroyed")))
                return
            }
        } catch (t: Throwable) {
            onDone(Result.failure(t))
            return
        }
        owner.platform.mapReadAsync(owner.resourceHandle, handle, size, onDone)
    }

    fun unmap() {
        // mapRead / mapReadAsync 在 native 内读完即 unmap；保留空方法对齐 WebGPU 心智。
        owner.ensureOwnerThread()
    }
}

/** Buffer usage 位旗（子集；对齐 WebGPU 常用位）。 */
object BufferUsage {
    const val MAP_READ: Int = 1
    const val MAP_WRITE: Int = 2
    const val COPY_SRC: Int = 4
    const val COPY_DST: Int = 8
    const val INDEX: Int = 0x10
    const val VERTEX: Int = 0x20
    const val UNIFORM: Int = 0x40
    const val STORAGE: Int = 0x80
    /** WebGPU QUERY_RESOLVE；resolveQuerySet 目标缓冲。 */
    const val QUERY_RESOLVE: Int = 0x200
}

/** Texture usage 位旗（对齐 WebGPU）。 */
object TextureUsage {
    const val COPY_SRC: Int = 0x01
    const val COPY_DST: Int = 0x02
    const val TEXTURE_BINDING: Int = 0x04
    const val RENDER_ATTACHMENT: Int = 0x10
}

/** Texture format（色四档 + depth + 0.8 HDR/影；H5 canvas 常为 BGRA）。 */
object TextureFormat {
    const val RGBA8_UNORM: Int = 0
    const val RGBA8_UNORM_SRGB: Int = 1
    /** ADR 0009 Engine substrate。 */
    const val DEPTH24_PLUS: Int = 2
    const val BGRA8_UNORM: Int = 3
    const val BGRA8_UNORM_SRGB: Int = 4
    /** ADR 0010 Engine-HDR：中间缓冲 / bloom。 */
    const val RGBA16_FLOAT: Int = 5
    const val DEPTH32_FLOAT: Int = 6
    /** Packed HDR（需 Feature.Rg11B10UfloatRenderable）。 */
    const val RG11B10_UFLOAT: Int = 7
}

/** Vertex step mode（blob step_mode；0.7 起 native 生效）。 */
object VertexStepMode {
    const val VERTEX: Int = 0
    const val INSTANCE: Int = 1
}

/** createRenderPipeline 可选深度状态（ADR 0009）。 */
class DepthStencilState(
    val format: Int = TextureFormat.DEPTH24_PLUS,
    val depthCompare: Int = CompareFunction.LESS,
    val depthWriteEnabled: Boolean = true,
)

/** BindGroupLayout visibility（对齐 WebGPU GPUShaderStage）。 */
object ShaderStage {
    const val VERTEX: Int = 0x1
    const val FRAGMENT: Int = 0x2
    const val COMPUTE: Int = 0x4
}

object FilterMode {
    const val NEAREST: Int = 0
    const val LINEAR: Int = 1
}

object AddressMode {
    const val CLAMP_TO_EDGE: Int = 0
    const val REPEAT: Int = 1
    const val MIRROR_REPEAT: Int = 2
}

/** 0 = None（不启用 compare）。 */
object CompareFunction {
    const val NONE: Int = 0
    const val NEVER: Int = 1
    const val LESS: Int = 2
    const val EQUAL: Int = 3
    const val LESS_EQUAL: Int = 4
    const val GREATER: Int = 5
    const val NOT_EQUAL: Int = 6
    const val GREATER_EQUAL: Int = 7
    const val ALWAYS: Int = 8
}

object TextureSampleType {
    const val FLOAT: Int = 0
    /** 深度纹理采样（阴影比较；配对 [SamplerBindingType.COMPARISON]）。 */
    const val DEPTH: Int = 1
    /** 不可过滤 float（部分 HDR / 整数路径）。 */
    const val UNFILTERABLE_FLOAT: Int = 2
}

object TextureViewDimension {
    const val D2: Int = 0
    /** 立方体贴图视图（底层 texture 为 2D + 6 layers）。 */
    const val CUBE: Int = 1
    const val D2_ARRAY: Int = 2
}

/** GPU 查询类型（ADR 0010）。 */
object QueryType {
    const val OCCLUSION: Int = 0
    const val TIMESTAMP: Int = 1
}

object SamplerBindingType {
    const val FILTERING: Int = 0
    const val NON_FILTERING: Int = 1
    const val COMPARISON: Int = 2
}

object BufferBindingType {
    const val STORAGE_READ_ONLY: Int = 0
    const val STORAGE_READ_WRITE: Int = 1
    const val UNIFORM: Int = 2
}

/** @deprecated 用 [BufferBindingType]；保留别名以免旧注释断链。 */
object BindingType {
    const val STORAGE_READ_ONLY: Int = BufferBindingType.STORAGE_READ_ONLY
    const val STORAGE_READ_WRITE: Int = BufferBindingType.STORAGE_READ_WRITE
    const val UNIFORM: Int = BufferBindingType.UNIFORM
}

class Extent3D(
    val width: Int,
    val height: Int = 1,
    val depthOrArrayLayers: Int = 1,
)

class TextureDescriptor(
    val width: Int,
    val height: Int,
    val format: Int,
    val usage: Int,
    val mipLevelCount: Int = 1,
    /** 2D=1；cube=6；2D array=N。 */
    val depthOrArrayLayers: Int = 1,
    /**
     * 视图意图提示：写入时仍为 D2 纹理；[TextureViewDimension.CUBE] 表示 6 层立方体。
     * 传给 native 以选择 dimension/view 默认。
     */
    val viewDimension: Int = TextureViewDimension.D2,
)

class TextureViewDescriptor(
    val baseMipLevel: Int = 0,
    val mipLevelCount: Int? = null,
    val baseArrayLayer: Int = 0,
    val arrayLayerCount: Int? = null,
    val dimension: Int = TextureViewDimension.D2,
)

/**
 * Timestamp / occlusion 查询集（ADR 0010）。
 * 失败路径：平台不支持时 [Device.createQuerySet] 抛错或返回不可用。
 */
class QuerySet internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
    val type: Int,
    val count: Int,
) {
    private var _alive: Boolean = true
    val isAlive: Boolean get() = _alive

    fun destroy() {
        owner.ensureOwnerThread()
        if (!_alive) return
        _alive = false
        owner.platform.destroyQuerySet(owner.resourceHandle, handle)
    }
}

class SamplerDescriptor(
    val magFilter: Int = FilterMode.NEAREST,
    val minFilter: Int = FilterMode.NEAREST,
    val mipmapFilter: Int = FilterMode.NEAREST,
    val addressModeU: Int = AddressMode.CLAMP_TO_EDGE,
    val addressModeV: Int = AddressMode.CLAMP_TO_EDGE,
    val addressModeW: Int = AddressMode.CLAMP_TO_EDGE,
    val lodMinClamp: Float = 0f,
    val lodMaxClamp: Float = 32f,
    val compare: Int = CompareFunction.NONE,
)

class TexelCopyTextureInfo(
    val texture: Texture,
    val mipLevel: Int = 0,
    val originX: Int = 0,
    val originY: Int = 0,
    val originZ: Int = 0,
)

class TexelCopyBufferInfo(
    val buffer: Buffer,
    val offset: Long = 0L,
    val bytesPerRow: Int? = null,
    val rowsPerImage: Int? = null,
)

class TexelCopyBufferLayout(
    val offset: Long = 0L,
    val bytesPerRow: Int? = null,
    val rowsPerImage: Int? = null,
)

sealed class BindGroupLayoutResource {
    class Buffer(
        val type: Int,
        val hasDynamicOffset: Boolean = false,
        val minBindingSize: Long = 0L,
    ) : BindGroupLayoutResource()

    class Texture(
        val sampleType: Int = TextureSampleType.FLOAT,
        val viewDimension: Int = TextureViewDimension.D2,
        val multisampled: Boolean = false,
    ) : BindGroupLayoutResource()

    class Sampler(
        val type: Int = SamplerBindingType.FILTERING,
    ) : BindGroupLayoutResource()
}

object LoadOp {
    const val CLEAR: Int = 0
    const val LOAD: Int = 1
}

object IndexFormat {
    const val UINT16: Int = 0
    const val UINT32: Int = 1
}

object VertexFormat {
    const val FLOAT32: Int = 0
    const val FLOAT32X2: Int = 1
    const val FLOAT32X3: Int = 2
    const val FLOAT32X4: Int = 3
}

class VertexAttribute(
    val shaderLocation: Int,
    val format: Int,
    val offset: Long,
)

/**
 * Vertex buffer layout；[stepMode] 为 [VertexStepMode.VERTEX] 或 [VertexStepMode.INSTANCE]（0.7）。
 */
class VertexBufferLayout(
    val arrayStride: Long,
    val attributes: List<VertexAttribute>,
    val stepMode: Int = VertexStepMode.VERTEX,
)

/** WebGPU：`copyTextureToBuffer` 的 `bytesPerRow` 须为 256 的倍数。 */
fun textureCopyBytesPerRow(width: Int, bytesPerPixel: Int = 4): Int {
    require(width > 0 && bytesPerPixel > 0) { "bad textureCopyBytesPerRow args" }
    val raw = width * bytesPerPixel
    return ((raw + 255) / 256) * 256
}

class Texture internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
    val width: Int,
    val height: Int,
    val format: Int,
    val mipLevelCount: Int,
) {
    private var _alive: Boolean = true
    val isAlive: Boolean get() = _alive
    val device: Device? get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun createView(descriptor: TextureViewDescriptor? = null): TextureView {
        owner.ensureOwnerThread()
        if (!_alive) throw IllegalStateException("Texture destroyed")
        val base = descriptor?.baseMipLevel ?: 0
        val count = descriptor?.mipLevelCount ?: 0
        if (base < 0 || base >= mipLevelCount) {
            throw IllegalArgumentException("baseMipLevel out of range")
        }
        if (count < 0) throw IllegalArgumentException("mipLevelCount < 0")
        if (count > 0 && base + count > mipLevelCount) {
            throw IllegalArgumentException("mip view range exceeds texture")
        }
        val baseLayer = descriptor?.baseArrayLayer ?: 0
        val layerCount = descriptor?.arrayLayerCount ?: 0
        val dim = descriptor?.dimension ?: TextureViewDimension.D2
        val h = owner.platform.createTextureViewEx(
            owner.resourceHandle,
            handle,
            base,
            count,
            baseLayer,
            layerCount,
            dim,
        ) ?: owner.platform.createTextureView(owner.resourceHandle, handle, base, count)
            ?: throw IllegalStateException(owner.platform.lastGpuError().ifBlank { "createTextureView failed" })
        return TextureView(h, owner, this)
    }

    fun destroy() {
        owner.ensureOwnerThread()
        if (!_alive) return
        _alive = false
        owner.platform.destroyTexture(owner.resourceHandle, handle)
    }
}

class TextureView internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
    internal val texture: Texture? = null,
) {
    private var _alive: Boolean = true
    val isAlive: Boolean get() = _alive
    /** 离屏路径兼容；Present 表面 view 为 null。 */
    val device: Device?
        get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun destroy() {
        owner.ensureOwnerThread()
        if (!_alive) return
        _alive = false
        owner.destroyTextureView(handle)
    }
}

class Sampler internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
) {
    private var _alive: Boolean = true
    val isAlive: Boolean get() = _alive
    /** 离屏兼容；Present 为 null。 */
    val device: Device? get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun destroy() {
        owner.ensureOwnerThread()
        if (!_alive) return
        _alive = false
        owner.platform.destroySampler(owner.resourceHandle, handle)
    }
}

class RenderPipeline internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
) {
    private var _alive: Boolean = true
    val isAlive: Boolean get() = _alive
    val device: Device? get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun destroy() {
        owner.ensureOwnerThread()
        if (!_alive) return
        _alive = false
        owner.platform.destroyRenderPipeline(owner.resourceHandle, handle)
    }
}

class BindGroupLayoutEntry(
    val binding: Int,
    val visibility: Int,
    val resource: BindGroupLayoutResource,
)

class BindGroupEntry private constructor(
    val binding: Int,
    val buffer: Buffer?,
    val offset: Long,
    val size: Long,
    val textureView: TextureView?,
    val sampler: Sampler?,
) {
    companion object {
        fun buffer(binding: Int, buffer: Buffer, offset: Long = 0L, size: Long = 0L): BindGroupEntry =
            BindGroupEntry(binding, buffer, offset, size, null, null)

        fun texture(binding: Int, view: TextureView): BindGroupEntry =
            BindGroupEntry(binding, null, 0L, 0L, view, null)

        fun sampler(binding: Int, sampler: Sampler): BindGroupEntry =
            BindGroupEntry(binding, null, 0L, 0L, null, sampler)
    }
}

class ShaderModule internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive
    val device: Device? get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun destroy() {
        owner.ensureOwnerThread()
        if (!alive) return
        alive = false
        owner.platform.destroyShaderModule(owner.resourceHandle, handle)
    }
}

class BindGroupLayout internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive
    val device: Device? get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun destroy() {
        owner.ensureOwnerThread()
        if (!alive) return
        alive = false
        owner.platform.destroyBindGroupLayout(owner.resourceHandle, handle)
    }
}

class PipelineLayout internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive
    val device: Device? get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun destroy() {
        owner.ensureOwnerThread()
        if (!alive) return
        alive = false
        owner.platform.destroyPipelineLayout(owner.resourceHandle, handle)
    }
}

class ComputePipeline internal constructor(
    val handle: WgpuHandle,
    internal val device: Device,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive

    fun destroy() {
        device.ensureOwnerThread()
        if (!alive) return
        alive = false
        device.platform.destroyComputePipeline(device.handle, handle)
    }
}

class BindGroup internal constructor(
    val handle: WgpuHandle,
    internal val owner: FineGpuOwner,
) {
    private var alive: Boolean = true
    val isAlive: Boolean get() = alive
    val device: Device? get() = (owner as? FineGpuOwner.Offscreen)?.device

    fun destroy() {
        owner.ensureOwnerThread()
        if (!alive) return
        alive = false
        owner.platform.destroyBindGroup(owner.resourceHandle, handle)
    }
}

/**
 * 细 API 命令清单（Kotlin 侧累积，[finish] 后由 Queue/Present submit 一次进 native）。
 * ops version=6（ADR 0010）。可挂离屏 [Device] 或 Present [SurfaceDevice]（ADR 0006）。
 */
class CommandEncoder internal constructor(
    internal val owner: FineGpuOwner,
) {
    private val chunks = ArrayList<ByteArray>()
    private var opCount: Int = 0
    private var passKind: Int = PASS_NONE
    private var finished: Boolean = false

    /** 离屏路径兼容。 */
    internal val device: Device
        get() = (owner as? FineGpuOwner.Offscreen)?.device
            ?: throw IllegalStateException("CommandEncoder is Present-owned")

    fun beginComputePass(): ComputePassEncoder {
        owner.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "pass already open" }
        check(owner is FineGpuOwner.Offscreen) { "compute pass only on offscreen Device" }
        passKind = PASS_COMPUTE
        chunks.add(GpuOps.op(GpuOps.BEGIN_COMPUTE_PASS))
        opCount++
        return ComputePassEncoder(this)
    }

    fun beginRenderPass(
        view: TextureView,
        loadOp: Int = LoadOp.CLEAR,
        clearR: Float = 0f,
        clearG: Float = 0f,
        clearB: Float = 0f,
        clearA: Float = 1f,
        depthStencilView: TextureView? = null,
        depthLoadOp: Int = LoadOp.CLEAR,
        clearDepth: Float = 1f,
    ): RenderPassEncoder {
        owner.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "pass already open" }
        if (!owner.sameAs(view.owner)) throw IllegalArgumentException("TextureView belongs to another owner")
        if (!view.isAlive) throw IllegalStateException("TextureView destroyed")
        if (loadOp != LoadOp.CLEAR && loadOp != LoadOp.LOAD) {
            throw IllegalArgumentException("unsupported loadOp $loadOp")
        }
        val depthBits = if (depthStencilView != null) {
            if (!owner.sameAs(depthStencilView.owner)) {
                throw IllegalArgumentException("depth TextureView belongs to another owner")
            }
            if (!depthStencilView.isAlive) throw IllegalStateException("depth TextureView destroyed")
            if (depthLoadOp != LoadOp.CLEAR && depthLoadOp != LoadOp.LOAD) {
                throw IllegalArgumentException("unsupported depthLoadOp $depthLoadOp")
            }
            wgpuHandleBits(depthStencilView.handle)
        } else {
            0L
        }
        passKind = PASS_RENDER
        chunks.add(
            GpuOps.opBeginRenderPass(
                wgpuHandleBits(view.handle),
                loadOp,
                clearR,
                clearG,
                clearB,
                clearA,
                depthBits,
                depthLoadOp,
                clearDepth,
            ),
        )
        opCount++
        return RenderPassEncoder(this)
    }

    fun copyBufferToBuffer(
        source: Buffer,
        destination: Buffer,
        size: Long,
        sourceOffset: Long = 0L,
        destinationOffset: Long = 0L,
    ) {
        owner.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "copyBufferToBuffer inside pass" }
        if (!owner.sameAs(source.owner) || !owner.sameAs(destination.owner)) {
            throw IllegalArgumentException("Buffer belongs to another owner")
        }
        chunks.add(
            GpuOps.opCopy(
                wgpuHandleBits(source.handle),
                sourceOffset,
                wgpuHandleBits(destination.handle),
                destinationOffset,
                size,
            ),
        )
        opCount++
    }

    /**
     * 近 WebGPU `copyTextureToBuffer`。[destination.bytesPerRow] 默认按 copy 宽 256 对齐。
     */
    fun copyTextureToBuffer(
        source: TexelCopyTextureInfo,
        destination: TexelCopyBufferInfo,
        copySize: Extent3D,
    ) {
        owner.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "copyTextureToBuffer inside pass" }
        val texture = source.texture
        val buffer = destination.buffer
        if (!owner.sameAs(texture.owner) || !owner.sameAs(buffer.owner)) {
            throw IllegalArgumentException("resource belongs to another owner")
        }
        if (!texture.isAlive || !buffer.isAlive) {
            throw IllegalStateException("texture or buffer destroyed")
        }
        if (copySize.width < 1 || copySize.height < 1 || copySize.depthOrArrayLayers < 1) {
            throw IllegalArgumentException("bad copy size")
        }
        val bytesPerRow = destination.bytesPerRow ?: textureCopyBytesPerRow(copySize.width)
        if (bytesPerRow <= 0 || bytesPerRow % 256 != 0) {
            throw IllegalArgumentException("bytesPerRow must be a positive multiple of 256 (got $bytesPerRow)")
        }
        if (bytesPerRow < copySize.width * 4) {
            throw IllegalArgumentException("bytesPerRow $bytesPerRow < width*4")
        }
        val rowsPerImage = destination.rowsPerImage ?: copySize.height
        chunks.add(
            GpuOps.opCopyTextureToBuffer(
                texture = wgpuHandleBits(texture.handle),
                mipLevel = source.mipLevel,
                originX = source.originX,
                originY = source.originY,
                buffer = wgpuHandleBits(buffer.handle),
                bufferOffset = destination.offset,
                bytesPerRow = bytesPerRow,
                rowsPerImage = rowsPerImage,
                width = copySize.width,
                height = copySize.height,
                depth = copySize.depthOrArrayLayers,
            ),
        )
        opCount++
    }

    /**
     * 近 WebGPU `copyBufferToTexture`（ADR 0005 / ops v4）。[source.bytesPerRow] 默认按 copy 宽 256 对齐。
     */
    fun copyBufferToTexture(
        source: TexelCopyBufferInfo,
        destination: TexelCopyTextureInfo,
        copySize: Extent3D,
    ) {
        owner.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "copyBufferToTexture inside pass" }
        val buffer = source.buffer
        val texture = destination.texture
        if (!owner.sameAs(buffer.owner) || !owner.sameAs(texture.owner)) {
            throw IllegalArgumentException("resource belongs to another owner")
        }
        if (!buffer.isAlive || !texture.isAlive) {
            throw IllegalStateException("buffer or texture destroyed")
        }
        if (copySize.width < 1 || copySize.height < 1 || copySize.depthOrArrayLayers < 1) {
            throw IllegalArgumentException("bad copy size")
        }
        val bytesPerRow = source.bytesPerRow ?: textureCopyBytesPerRow(copySize.width)
        if (bytesPerRow <= 0 || bytesPerRow % 256 != 0) {
            throw IllegalArgumentException("bytesPerRow must be a positive multiple of 256 (got $bytesPerRow)")
        }
        if (bytesPerRow < copySize.width * 4) {
            throw IllegalArgumentException("bytesPerRow $bytesPerRow < width*4")
        }
        val rowsPerImage = source.rowsPerImage ?: copySize.height
        chunks.add(
            GpuOps.opCopyBufferToTexture(
                buffer = wgpuHandleBits(buffer.handle),
                bufferOffset = source.offset,
                bytesPerRow = bytesPerRow,
                rowsPerImage = rowsPerImage,
                texture = wgpuHandleBits(texture.handle),
                mipLevel = destination.mipLevel,
                originX = destination.originX,
                originY = destination.originY,
                width = copySize.width,
                height = copySize.height,
                depth = copySize.depthOrArrayLayers,
            ),
        )
        opCount++
    }

    /**
     * 近 WebGPU `copyTextureToTexture`（ADR 0010 / ops v6）。
     */
    /**
     * 在 pass 外写入时间戳（需 TIMESTAMP_QUERY）。
     */
    fun writeTimestamp(querySet: QuerySet, queryIndex: Int) {
        owner.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "writeTimestamp inside pass" }
        if (!owner.sameAs(querySet.owner)) {
            throw IllegalArgumentException("QuerySet belongs to another owner")
        }
        if (!querySet.isAlive) throw IllegalStateException("QuerySet destroyed")
        if (queryIndex < 0 || queryIndex >= querySet.count) {
            throw IllegalArgumentException("queryIndex out of range")
        }
        chunks.add(GpuOps.opWriteTimestamp(wgpuHandleBits(querySet.handle), queryIndex))
        opCount++
    }

    fun copyTextureToTexture(
        source: TexelCopyTextureInfo,
        destination: TexelCopyTextureInfo,
        copySize: Extent3D,
    ) {
        owner.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "copyTextureToTexture inside pass" }
        val srcTex = source.texture
        val dstTex = destination.texture
        if (!owner.sameAs(srcTex.owner) || !owner.sameAs(dstTex.owner)) {
            throw IllegalArgumentException("resource belongs to another owner")
        }
        if (!srcTex.isAlive || !dstTex.isAlive) {
            throw IllegalStateException("texture destroyed")
        }
        if (copySize.width < 1 || copySize.height < 1 || copySize.depthOrArrayLayers < 1) {
            throw IllegalArgumentException("bad copy size")
        }
        chunks.add(
            GpuOps.opCopyTextureToTexture(
                src = wgpuHandleBits(srcTex.handle),
                srcMip = source.mipLevel,
                srcOx = source.originX,
                srcOy = source.originY,
                srcOz = source.originZ,
                dst = wgpuHandleBits(dstTex.handle),
                dstMip = destination.mipLevel,
                dstOx = destination.originX,
                dstOy = destination.originY,
                dstOz = destination.originZ,
                width = copySize.width,
                height = copySize.height,
                depth = copySize.depthOrArrayLayers,
            ),
        )
        opCount++
    }

    fun finish(): CommandBuffer {
        owner.ensureOwnerThread()
        check(!finished) { "encoder finished" }
        check(passKind == PASS_NONE) { "pass not ended" }
        finished = true
        return CommandBuffer(GpuOps.pack(opCount, chunks))
    }

    internal fun endComputePass() {
        check(passKind == PASS_COMPUTE) { "no compute pass" }
        passKind = PASS_NONE
        chunks.add(GpuOps.op(GpuOps.END_COMPUTE_PASS))
        opCount++
    }

    internal fun endRenderPass() {
        check(passKind == PASS_RENDER) { "no render pass" }
        passKind = PASS_NONE
        chunks.add(GpuOps.op(GpuOps.END_RENDER_PASS))
        opCount++
    }

    internal fun setComputePipeline(pipeline: ComputePipeline) {
        check(passKind == PASS_COMPUTE)
        chunks.add(GpuOps.opU64(GpuOps.SET_COMPUTE_PIPELINE, wgpuHandleBits(pipeline.handle)))
        opCount++
    }

    internal fun setRenderPipeline(pipeline: RenderPipeline) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opU64(GpuOps.SET_RENDER_PIPELINE, wgpuHandleBits(pipeline.handle)))
        opCount++
    }

    internal fun setBindGroup(index: Int, group: BindGroup) {
        check(passKind == PASS_COMPUTE || passKind == PASS_RENDER)
        chunks.add(GpuOps.opSetBindGroup(index, wgpuHandleBits(group.handle)))
        opCount++
    }

    internal fun dispatch(x: Int, y: Int, z: Int) {
        check(passKind == PASS_COMPUTE)
        chunks.add(GpuOps.opDispatch(x, y, z))
        opCount++
    }

    internal fun setVertexBuffer(slot: Int, buffer: Buffer, offset: Long) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opSetVertexBuffer(slot, wgpuHandleBits(buffer.handle), offset))
        opCount++
    }

    internal fun setIndexBuffer(buffer: Buffer, offset: Long, indexFormat: Int) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opSetIndexBuffer(wgpuHandleBits(buffer.handle), offset, indexFormat))
        opCount++
    }

    internal fun draw(vertexCount: Int, instanceCount: Int, firstVertex: Int, firstInstance: Int) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opDraw(vertexCount, instanceCount, firstVertex, firstInstance))
        opCount++
    }

    internal fun drawIndexed(
        indexCount: Int,
        instanceCount: Int,
        firstIndex: Int,
        baseVertex: Int,
        firstInstance: Int,
    ) {
        check(passKind == PASS_RENDER)
        chunks.add(GpuOps.opDrawIndexed(indexCount, instanceCount, firstIndex, baseVertex, firstInstance))
        opCount++
    }

    companion object {
        private const val PASS_NONE = 0
        private const val PASS_COMPUTE = 1
        private const val PASS_RENDER = 2
    }
}

class ComputePassEncoder internal constructor(
    private val encoder: CommandEncoder,
) {
    private var ended: Boolean = false

    fun setPipeline(pipeline: ComputePipeline) {
        check(!ended)
        encoder.setComputePipeline(pipeline)
    }

    fun setBindGroup(index: Int, group: BindGroup) {
        check(!ended)
        encoder.setBindGroup(index, group)
    }

    fun dispatchWorkgroups(x: Int, y: Int = 1, z: Int = 1) {
        check(!ended)
        encoder.dispatch(x, y, z)
    }

    fun end() {
        check(!ended)
        ended = true
        encoder.endComputePass()
    }
}

class RenderPassEncoder internal constructor(
    private val encoder: CommandEncoder,
) {
    private var ended: Boolean = false

    fun setPipeline(pipeline: RenderPipeline) {
        check(!ended)
        encoder.setRenderPipeline(pipeline)
    }

    fun setBindGroup(index: Int, group: BindGroup) {
        check(!ended)
        encoder.setBindGroup(index, group)
    }

    fun setVertexBuffer(slot: Int, buffer: Buffer, offset: Long = 0L) {
        check(!ended)
        if (!encoder.owner.sameAs(buffer.owner)) {
            throw IllegalArgumentException("Buffer belongs to another owner")
        }
        encoder.setVertexBuffer(slot, buffer, offset)
    }

    fun setIndexBuffer(buffer: Buffer, indexFormat: Int, offset: Long = 0L) {
        check(!ended)
        if (!encoder.owner.sameAs(buffer.owner)) {
            throw IllegalArgumentException("Buffer belongs to another owner")
        }
        encoder.setIndexBuffer(buffer, offset, indexFormat)
    }

    fun draw(
        vertexCount: Int,
        instanceCount: Int = 1,
        firstVertex: Int = 0,
        firstInstance: Int = 0,
    ) {
        check(!ended)
        encoder.draw(vertexCount, instanceCount, firstVertex, firstInstance)
    }

    fun drawIndexed(
        indexCount: Int,
        instanceCount: Int = 1,
        firstIndex: Int = 0,
        baseVertex: Int = 0,
        firstInstance: Int = 0,
    ) {
        check(!ended)
        encoder.drawIndexed(indexCount, instanceCount, firstIndex, baseVertex, firstInstance)
    }

    fun end() {
        check(!ended)
        ended = true
        encoder.endRenderPass()
    }
}

class CommandBuffer internal constructor(
    /** Encoder 打包后的 ops blob（surface PresentQueue 跨模块 submit 用）。 */
    val ops: ByteArray,
)

internal object GpuOps {
    /** ADR 0010：v6 = COPY_TEXTURE_TO_TEXTURE；拒收 v5。 */
    const val VERSION: Int = 6
    const val BEGIN_COMPUTE_PASS: Int = 1
    const val SET_COMPUTE_PIPELINE: Int = 2
    const val SET_BIND_GROUP: Int = 3
    const val DISPATCH: Int = 4
    const val END_COMPUTE_PASS: Int = 5
    const val COPY_BUFFER_TO_BUFFER: Int = 6
    const val BEGIN_RENDER_PASS: Int = 7
    const val END_RENDER_PASS: Int = 8
    const val SET_RENDER_PIPELINE: Int = 9
    const val SET_VERTEX_BUFFER: Int = 10
    const val SET_INDEX_BUFFER: Int = 11
    const val DRAW: Int = 12
    const val DRAW_INDEXED: Int = 13
    const val COPY_TEXTURE_TO_BUFFER: Int = 14
    const val COPY_BUFFER_TO_TEXTURE: Int = 15
    const val COPY_TEXTURE_TO_TEXTURE: Int = 16
    const val WRITE_TIMESTAMP: Int = 17

    fun op(code: Int): ByteArray = u32(code)

    fun opWriteTimestamp(querySet: Long, queryIndex: Int): ByteArray {
        val out = ByteArray(4 + 8 + 4)
        writeU32(out, 0, WRITE_TIMESTAMP)
        writeU64(out, 4, querySet)
        writeU32(out, 12, queryIndex)
        return out
    }

    fun opU64(code: Int, value: Long): ByteArray {
        val out = ByteArray(4 + 8)
        writeU32(out, 0, code)
        writeU64(out, 4, value)
        return out
    }

    fun opSetBindGroup(index: Int, handle: Long): ByteArray {
        val out = ByteArray(4 + 4 + 8)
        writeU32(out, 0, SET_BIND_GROUP)
        writeU32(out, 4, index)
        writeU64(out, 8, handle)
        return out
    }

    fun opDispatch(x: Int, y: Int, z: Int): ByteArray {
        val out = ByteArray(16)
        writeU32(out, 0, DISPATCH)
        writeU32(out, 4, x)
        writeU32(out, 8, y)
        writeU32(out, 12, z)
        return out
    }

    fun opCopy(src: Long, srcOff: Long, dst: Long, dstOff: Long, size: Long): ByteArray {
        val out = ByteArray(4 + 8 * 5)
        writeU32(out, 0, COPY_BUFFER_TO_BUFFER)
        writeU64(out, 4, src)
        writeU64(out, 12, srcOff)
        writeU64(out, 20, dst)
        writeU64(out, 28, dstOff)
        writeU64(out, 36, size)
        return out
    }

    fun opBeginRenderPass(
        view: Long,
        loadOp: Int,
        r: Float,
        g: Float,
        b: Float,
        a: Float,
        depthView: Long = 0L,
        depthLoadOp: Int = LoadOp.CLEAR,
        clearDepth: Float = 1f,
    ): ByteArray {
        // opcode + color view + loadOp + rgba + depth view + depthLoadOp + clearDepth
        val out = ByteArray(4 + 8 + 4 + 16 + 8 + 4 + 4)
        writeU32(out, 0, BEGIN_RENDER_PASS)
        writeU64(out, 4, view)
        writeU32(out, 12, loadOp)
        writeU32(out, 16, r.toRawBits())
        writeU32(out, 20, g.toRawBits())
        writeU32(out, 24, b.toRawBits())
        writeU32(out, 28, a.toRawBits())
        writeU64(out, 32, depthView)
        writeU32(out, 40, depthLoadOp)
        writeU32(out, 44, clearDepth.toRawBits())
        return out
    }

    fun opSetVertexBuffer(slot: Int, buffer: Long, offset: Long): ByteArray {
        val out = ByteArray(4 + 4 + 8 + 8)
        writeU32(out, 0, SET_VERTEX_BUFFER)
        writeU32(out, 4, slot)
        writeU64(out, 8, buffer)
        writeU64(out, 16, offset)
        return out
    }

    fun opSetIndexBuffer(buffer: Long, offset: Long, indexFormat: Int): ByteArray {
        val out = ByteArray(4 + 8 + 8 + 4)
        writeU32(out, 0, SET_INDEX_BUFFER)
        writeU64(out, 4, buffer)
        writeU64(out, 12, offset)
        writeU32(out, 20, indexFormat)
        return out
    }

    fun opDraw(vertexCount: Int, instanceCount: Int, firstVertex: Int, firstInstance: Int): ByteArray {
        val out = ByteArray(20)
        writeU32(out, 0, DRAW)
        writeU32(out, 4, vertexCount)
        writeU32(out, 8, instanceCount)
        writeU32(out, 12, firstVertex)
        writeU32(out, 16, firstInstance)
        return out
    }

    fun opDrawIndexed(
        indexCount: Int,
        instanceCount: Int,
        firstIndex: Int,
        baseVertex: Int,
        firstInstance: Int,
    ): ByteArray {
        val out = ByteArray(24)
        writeU32(out, 0, DRAW_INDEXED)
        writeU32(out, 4, indexCount)
        writeU32(out, 8, instanceCount)
        writeU32(out, 12, firstIndex)
        writeU32(out, 16, baseVertex)
        writeU32(out, 20, firstInstance)
        return out
    }

    fun opCopyTextureToBuffer(
        texture: Long,
        mipLevel: Int,
        originX: Int,
        originY: Int,
        buffer: Long,
        bufferOffset: Long,
        bytesPerRow: Int,
        rowsPerImage: Int,
        width: Int,
        height: Int,
        depth: Int,
    ): ByteArray {
        // op + tex + mip/ox/oy + buf + offset + bpr/rpi + w/h/d
        val out = ByteArray(4 + 8 + 12 + 8 + 8 + 8 + 12)
        writeU32(out, 0, COPY_TEXTURE_TO_BUFFER)
        writeU64(out, 4, texture)
        writeU32(out, 12, mipLevel)
        writeU32(out, 16, originX)
        writeU32(out, 20, originY)
        writeU64(out, 24, buffer)
        writeU64(out, 32, bufferOffset)
        writeU32(out, 40, bytesPerRow)
        writeU32(out, 44, rowsPerImage)
        writeU32(out, 48, width)
        writeU32(out, 52, height)
        writeU32(out, 56, depth)
        return out
    }

    fun opCopyBufferToTexture(
        buffer: Long,
        bufferOffset: Long,
        bytesPerRow: Int,
        rowsPerImage: Int,
        texture: Long,
        mipLevel: Int,
        originX: Int,
        originY: Int,
        width: Int,
        height: Int,
        depth: Int,
    ): ByteArray {
        // op + buf + offset + bpr/rpi + tex + mip/ox/oy + w/h/d
        val out = ByteArray(4 + 8 + 8 + 8 + 8 + 12 + 12)
        writeU32(out, 0, COPY_BUFFER_TO_TEXTURE)
        writeU64(out, 4, buffer)
        writeU64(out, 12, bufferOffset)
        writeU32(out, 20, bytesPerRow)
        writeU32(out, 24, rowsPerImage)
        writeU64(out, 28, texture)
        writeU32(out, 36, mipLevel)
        writeU32(out, 40, originX)
        writeU32(out, 44, originY)
        writeU32(out, 48, width)
        writeU32(out, 52, height)
        writeU32(out, 56, depth)
        return out
    }

    fun opCopyTextureToTexture(
        src: Long,
        srcMip: Int,
        srcOx: Int,
        srcOy: Int,
        srcOz: Int,
        dst: Long,
        dstMip: Int,
        dstOx: Int,
        dstOy: Int,
        dstOz: Int,
        width: Int,
        height: Int,
        depth: Int,
    ): ByteArray {
        // op + src + mip/ox/oy/oz + dst + mip/ox/oy/oz + w/h/d
        val out = ByteArray(4 + 8 + 16 + 8 + 16 + 12)
        writeU32(out, 0, COPY_TEXTURE_TO_TEXTURE)
        writeU64(out, 4, src)
        writeU32(out, 12, srcMip)
        writeU32(out, 16, srcOx)
        writeU32(out, 20, srcOy)
        writeU32(out, 24, srcOz)
        writeU64(out, 28, dst)
        writeU32(out, 36, dstMip)
        writeU32(out, 40, dstOx)
        writeU32(out, 44, dstOy)
        writeU32(out, 48, dstOz)
        writeU32(out, 52, width)
        writeU32(out, 56, height)
        writeU32(out, 60, depth)
        return out
    }

    fun pack(opCount: Int, chunks: List<ByteArray>): ByteArray {
        var n = 8
        for (c in chunks) n += c.size
        val out = ByteArray(n)
        writeU32(out, 0, VERSION)
        writeU32(out, 4, opCount)
        var at = 8
        for (c in chunks) {
            c.copyInto(out, at)
            at += c.size
        }
        return out
    }

    private fun u32(v: Int): ByteArray {
        val out = ByteArray(4)
        writeU32(out, 0, v)
        return out
    }

    private fun writeU32(out: ByteArray, at: Int, v: Int) {
        out[at] = (v and 0xff).toByte()
        out[at + 1] = ((v ushr 8) and 0xff).toByte()
        out[at + 2] = ((v ushr 16) and 0xff).toByte()
        out[at + 3] = ((v ushr 24) and 0xff).toByte()
    }

    private fun writeU64(out: ByteArray, at: Int, v: Long) {
        var x = v
        for (i in 0 until 8) {
            out[at + i] = (x and 0xff).toByte()
            x = x ushr 8
        }
    }
}

internal expect fun wgpuHandleBits(handle: WgpuHandle): Long

/** 平台句柄（Android Long / H5 dynamic session）。 */
expect class WgpuHandle

expect fun currentThreadId(): Long

/** 平台能力：库探测、Present SurfaceDevice、细 API Device/Buffer。 */
interface WgpuPlatform {
    fun isLibraryLoaded(): Boolean
    fun isAvailable(): Boolean
    fun blockedMessage(): String
    fun destroySurfaceDevice(handle: WgpuHandle)
    /** @param requiredFeaturesMask ADR 0008 精选 Feature 位旗（可 0） */
    fun createOffscreenDevice(requiredFeaturesMask: Int): WgpuHandle
    fun destroyOffscreenDevice(handle: WgpuHandle)
    fun createBuffer(deviceHandle: WgpuHandle, sizeBytes: Long, usage: Int): WgpuHandle?
    fun writeBuffer(
        deviceHandle: WgpuHandle,
        bufferHandle: WgpuHandle,
        offset: Long,
        data: ByteArray,
    ): Boolean
    fun destroyBuffer(deviceHandle: WgpuHandle, bufferHandle: WgpuHandle)
    fun createShaderModule(deviceHandle: WgpuHandle, wgsl: String): WgpuHandle?
    fun destroyShaderModule(deviceHandle: WgpuHandle, module: WgpuHandle)
    fun createBindGroupLayout(deviceHandle: WgpuHandle, entries: ByteArray): WgpuHandle?
    fun destroyBindGroupLayout(deviceHandle: WgpuHandle, layout: WgpuHandle)
    fun createPipelineLayout(deviceHandle: WgpuHandle, layouts: ByteArray): WgpuHandle?
    fun destroyPipelineLayout(deviceHandle: WgpuHandle, layout: WgpuHandle)
    fun createComputePipeline(
        deviceHandle: WgpuHandle,
        pipelineLayout: WgpuHandle,
        module: WgpuHandle,
        entryPoint: String,
    ): WgpuHandle?
    fun destroyComputePipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle)
    fun createBindGroup(deviceHandle: WgpuHandle, layout: WgpuHandle, entries: ByteArray): WgpuHandle?
    fun destroyBindGroup(deviceHandle: WgpuHandle, group: WgpuHandle)
    fun createTexture(
        deviceHandle: WgpuHandle,
        width: Int,
        height: Int,
        format: Int,
        usage: Int,
        mipLevelCount: Int,
    ): WgpuHandle?
    /**
     * ADR 0010：带 depthOrArrayLayers + viewDimension。
     * 旧 native 未实现时可返回 null，调用方回退 [createTexture]。
     */
    fun createTextureEx(
        deviceHandle: WgpuHandle,
        width: Int,
        height: Int,
        format: Int,
        usage: Int,
        mipLevelCount: Int,
        depthOrArrayLayers: Int,
        viewDimension: Int,
    ): WgpuHandle? = createTexture(deviceHandle, width, height, format, usage, mipLevelCount)

    fun destroyTexture(deviceHandle: WgpuHandle, texture: WgpuHandle)
    fun createTextureView(
        deviceHandle: WgpuHandle,
        texture: WgpuHandle,
        baseMipLevel: Int,
        mipLevelCount: Int,
    ): WgpuHandle?
    fun createTextureViewEx(
        deviceHandle: WgpuHandle,
        texture: WgpuHandle,
        baseMipLevel: Int,
        mipLevelCount: Int,
        baseArrayLayer: Int,
        arrayLayerCount: Int,
        dimension: Int,
    ): WgpuHandle? = createTextureView(deviceHandle, texture, baseMipLevel, mipLevelCount)

    fun destroyTextureView(deviceHandle: WgpuHandle, view: WgpuHandle)
    fun createQuerySet(deviceHandle: WgpuHandle, type: Int, count: Int): WgpuHandle? = null
    fun destroyQuerySet(deviceHandle: WgpuHandle, querySet: WgpuHandle) {}
    fun resolveQuerySet(
        deviceHandle: WgpuHandle,
        querySet: WgpuHandle,
        firstQuery: Int,
        queryCount: Int,
        destination: WgpuHandle,
        destinationOffset: Long,
    ): Boolean = false
    /** 纳秒/tick；0 表示未知（上层按 1 处理）。 */
    fun timestampPeriod(deviceHandle: WgpuHandle): Float = 0f
    fun writeTexture(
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
    ): Boolean
    fun createSampler(deviceHandle: WgpuHandle, descriptor: ByteArray): WgpuHandle?
    fun destroySampler(deviceHandle: WgpuHandle, sampler: WgpuHandle)
    fun createRenderPipeline(
        deviceHandle: WgpuHandle,
        pipelineLayout: WgpuHandle?,
        vsModule: WgpuHandle,
        vsEntry: String,
        fsModule: WgpuHandle,
        fsEntry: String,
        colorFormat: Int,
        vertexLayouts: ByteArray,
    ): WgpuHandle?
    fun destroyRenderPipeline(deviceHandle: WgpuHandle, pipeline: WgpuHandle)
    fun submitOps(deviceHandle: WgpuHandle, ops: ByteArray): Boolean
    /** 返回读到的字节数；失败 -1。H5 同步不可用 → -1 且 lastGpuError。 */
    fun mapRead(deviceHandle: WgpuHandle, buffer: WgpuHandle, out: ByteArray): Int
    fun mapReadAsync(
        deviceHandle: WgpuHandle,
        buffer: WgpuHandle,
        sizeBytes: Long,
        onDone: (Result<ByteArray>) -> Unit,
    )
    fun lastGpuError(): String

    /** P4 细 Present：acquire swap（与 Fullscreen/Model tick 互斥）。 */
    fun surfaceGetCurrentTexture(surfaceHandle: WgpuHandle): Boolean
    fun surfaceCreateCurrentView(surfaceHandle: WgpuHandle): WgpuHandle?
    fun surfacePresent(surfaceHandle: WgpuHandle): Boolean
    fun surfacePreferredFormat(surfaceHandle: WgpuHandle): Int
    fun surfaceSubmitOps(surfaceHandle: WgpuHandle, ops: ByteArray): Boolean
    fun surfaceLastErrorMessage(surfaceHandle: WgpuHandle): String
    fun surfaceResetDriveMode(surfaceHandle: WgpuHandle): Boolean

    /** P5 caps（ADR 0007）。 */
    fun deviceAvailableFeatures(deviceHandle: WgpuHandle): Int
    fun deviceEnabledFeatures(deviceHandle: WgpuHandle): Int
    fun deviceLimits(deviceHandle: WgpuHandle): LongArray?
    fun surfaceAvailableFeatures(surfaceHandle: WgpuHandle): Int
    fun surfaceEnabledFeatures(surfaceHandle: WgpuHandle): Int
    fun surfaceLimits(surfaceHandle: WgpuHandle): LongArray?
    /** Present Session 后端标签；默认占位。Android/GL 为 `wgpu-m0-gl`。 */
    fun surfaceBackendId(surfaceHandle: WgpuHandle): String = "wgpu-m0"
}

/** Present 表 TextureView 工厂（跨模块；构造器 internal）。 */
fun presentTextureView(handle: WgpuHandle, surfaceDevice: SurfaceDevice): TextureView =
    TextureView(handle, FineGpuOwner.Present(surfaceDevice), texture = null)

/** Present 表 CommandEncoder 工厂。 */
fun presentCommandEncoder(surfaceDevice: SurfaceDevice): CommandEncoder =
    CommandEncoder(FineGpuOwner.Present(surfaceDevice))

expect object WgpuRuntime {
    fun createInstance(): Instance
    fun isLibraryLoaded(): Boolean
    fun isAvailable(): Boolean
    fun blockedMessage(): String
}
