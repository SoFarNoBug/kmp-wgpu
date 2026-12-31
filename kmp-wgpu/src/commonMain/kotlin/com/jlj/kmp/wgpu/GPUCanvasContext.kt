package com.jlj.kmp.wgpu

/** Canvas context backed by a platform surface; created via `kmp-wgpu-surface` `*Surfaces.createCanvasContext(...)`. */
class GPUCanvasContext internal constructor(
    internal val nativeHandle: Long,
    width: Int,
    height: Int,
) : IdlNativeHandle {
    var width: Int = width
        internal set
    var height: Int = height
        internal set
    override val handle: Long get() = nativeHandle
    override val idlKind: String get() = "canvas"
    val canvas: Any? = null
    private var configuration: GPUCanvasConfiguration? = null

    fun configure(configuration: GPUCanvasConfiguration) {
        idlCall(200) {
            beginDict(2)
            putHandleField("canvas", nativeHandle)
            field("configuration")
            writeGPUCanvasConfiguration(configuration)
        }
        this.configuration = configuration
    }

    fun unconfigure() {
        idlCall(201) { beginDict(1); putHandleField("canvas", nativeHandle) }
        configuration = null
    }

    fun getConfiguration(): GPUCanvasConfiguration? = configuration

    fun getCurrentTexture(): GPUTexture {
        val cfg = configuration ?: throw GpuException("getCurrentTexture: canvas is not configured")
        val ok = idlCall(203) { beginDict(1); putHandleField("canvas", nativeHandle) }
        val textureHandle = ok.handle("texture") ?: throw GpuException("getCurrentTexture: missing texture handle")
        val descriptor = GPUTextureDescriptor(
            label = "canvas",
            size = GPUExtent3D(width, height, 1),
            mipLevelCount = 1,
            sampleCount = 1,
            dimension = GPUTextureDimension.D2D,
            format = cfg.format,
            usage = cfg.usage,
        )
        return GPUTexture(cfg.device, textureHandle, descriptor)
    }

    /** Present the texture acquired by [getCurrentTexture]. */
    fun present() {
        idlCall(204) { beginDict(1); putHandleField("canvas", nativeHandle) }
    }
}
