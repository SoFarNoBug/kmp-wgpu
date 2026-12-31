package com.jlj.kmp.wgpu.idl

/**
 * 0.9 IDL runtime samples covering the major WebGPU capability families.
 * Pure commonMain; runnable on any platform whose IdlNativeBridge is available.
 */
object IdlFeatureSamples {
    private const val TRIANGLE_WGSL = """
@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    var pos = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(pos[i], 0.0, 1.0);
}
@fragment
fn fs() -> @location(0) vec4f {
    return vec4f(0.0, 1.0, 0.0, 1.0);
}
"""

    /** Queries adapter/device capabilities: features (typed + strings) and limits. */
    fun adapterCapsSummary(): Result<String> = runCatching {
        val adapter = GPU.requestAdapterSync()
        val device = adapter.requestDeviceSync()
        buildString {
            append("backend=").append(device.adapterInfo.backendId)
            append(" features=").append(device.features.asStrings().size)
            append(" limits.maxTextureDimension2D=").append(device.limits.maxTextureDimension2D)
            append(" subgroup=").append(device.adapterInfo.subgroupMinSize)
                .append("..").append(device.adapterInfo.subgroupMaxSize)
        }
    }

    /** Render pass clear + copyTextureToBuffer + map readback (4x4 RGBA8Unorm). */
    fun renderClearReadback(): Result<IntArray> = runCatching {
        val device = GPU.requestAdapterSync().requestDeviceSync()
        val texture = device.createTexture(
            GPUTextureDescriptor(
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT or GPUTextureUsage.COPY_SRC,
            ),
        )
        val view = texture.createView()
        val readback = device.createBuffer(
            GPUBufferDescriptor(
                size = 1024,
                usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST,
            ),
        )
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginRenderPass(
            GPURenderPassDescriptor(
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = view,
                        clearValue = GPUColor(0.25, 0.5, 0.75, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
            ),
        )
        pass.end()
        encoder.copyTextureToBuffer(
            GPUTexelCopyTextureInfo(texture = texture),
            GPUTexelCopyBufferInfo(buffer = readback, bytesPerRow = 256, rowsPerImage = 4),
            GPUExtent3D(4, 4, 1),
        )
        device.queue.submit(encoder.finish())
        val bytes = readback.mapSync(GPUMapMode.READ)
        IntArray(4) { i -> bytes[i].toInt() and 0xFF }
    }

    /** Render pipeline (vertex + fragment) drawing a full-screen green triangle. */
    fun renderTriangleReadback(): Result<IntArray> = runCatching {
        val device = GPU.requestAdapterSync().requestDeviceSync()
        val texture = device.createTexture(
            GPUTextureDescriptor(
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT or GPUTextureUsage.COPY_SRC,
            ),
        )
        val view = texture.createView()
        val readback = device.createBuffer(
            GPUBufferDescriptor(size = 1024, usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST),
        )
        val module = device.createShaderModule(GPUShaderModuleDescriptor(code = TRIANGLE_WGSL))
        val pipeline = device.createRenderPipeline(
            GPURenderPipelineDescriptor(
                layout = null,
                vertex = GPUVertexState(module = module, entryPoint = "vs"),
                primitive = GPUPrimitiveState(topology = GPUPrimitiveTopology.TRIANGLE_LIST),
                multisample = GPUMultisampleState(count = 1),
                fragment = GPUFragmentState(
                    module = module,
                    entryPoint = "fs",
                    targets = listOf(GPUColorTargetState(format = GPUTextureFormat.RGBA8UNORM)),
                ),
            ),
        )
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginRenderPass(
            GPURenderPassDescriptor(
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = view,
                        clearValue = GPUColor(0.0, 0.0, 0.0, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
            ),
        )
        pass.setPipeline(pipeline)
        pass.draw(3)
        pass.end()
        encoder.copyTextureToBuffer(
            GPUTexelCopyTextureInfo(texture = texture),
            GPUTexelCopyBufferInfo(buffer = readback, bytesPerRow = 256, rowsPerImage = 4),
            GPUExtent3D(4, 4, 1),
        )
        device.queue.submit(encoder.finish())
        val bytes = readback.mapSync(GPUMapMode.READ)
        IntArray(4) { i -> bytes[i].toInt() and 0xFF }
    }

    /** RenderBundleEncoder recording + executeBundles in a render pass. */
    fun renderBundleReadback(): Result<IntArray> = runCatching {
        val device = GPU.requestAdapterSync().requestDeviceSync()
        val texture = device.createTexture(
            GPUTextureDescriptor(
                size = GPUExtent3D(4, 4, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.RENDER_ATTACHMENT or GPUTextureUsage.COPY_SRC,
            ),
        )
        val view = texture.createView()
        val readback = device.createBuffer(
            GPUBufferDescriptor(size = 1024, usage = GPUBufferUsage.MAP_READ or GPUBufferUsage.COPY_DST),
        )
        val module = device.createShaderModule(GPUShaderModuleDescriptor(code = TRIANGLE_WGSL))
        val pipeline = device.createRenderPipeline(
            GPURenderPipelineDescriptor(
                layout = null,
                vertex = GPUVertexState(module = module, entryPoint = "vs"),
                primitive = GPUPrimitiveState(topology = GPUPrimitiveTopology.TRIANGLE_LIST),
                fragment = GPUFragmentState(
                    module = module,
                    entryPoint = "fs",
                    targets = listOf(GPUColorTargetState(format = GPUTextureFormat.RGBA8UNORM)),
                ),
            ),
        )
        val bundleEncoder = device.createRenderBundleEncoder(
            GPURenderBundleEncoderDescriptor(
                colorFormats = listOf(GPUTextureFormat.RGBA8UNORM),
                sampleCount = 1,
            ),
        )
        bundleEncoder.setPipeline(pipeline)
        bundleEncoder.draw(3)
        val bundle = bundleEncoder.finish()
        val encoder = device.createCommandEncoder()
        val pass = encoder.beginRenderPass(
            GPURenderPassDescriptor(
                colorAttachments = listOf(
                    GPURenderPassColorAttachment(
                        view = view,
                        clearValue = GPUColor(0.0, 0.0, 0.0, 1.0),
                        loadOp = GPULoadOp.CLEAR,
                        storeOp = GPUStoreOp.STORE,
                    ),
                ),
            ),
        )
        pass.executeBundles(listOf(bundle))
        pass.end()
        encoder.copyTextureToBuffer(
            GPUTexelCopyTextureInfo(texture = texture),
            GPUTexelCopyBufferInfo(buffer = readback, bytesPerRow = 256, rowsPerImage = 4),
            GPUExtent3D(4, 4, 1),
        )
        device.queue.submit(encoder.finish())
        val bytes = readback.mapSync(GPUMapMode.READ)
        IntArray(4) { i -> bytes[i].toInt() and 0xFF }
    }

    /** Error scope captures a validation error from invalid WGSL. */
    fun errorScopeValidation(): Result<String> = runCatching {
        val device = GPU.requestAdapterSync().requestDeviceSync()
        device.pushErrorScope(GPUErrorFilter.VALIDATION)
        device.createShaderModule(GPUShaderModuleDescriptor(code = "this is not valid wgsl"))
        val error = device.popErrorScopeSync()
        error?.message ?: error("expected a captured validation error")
    }

    /** External texture import must fail honestly on unsupported backends. */
    fun externalTextureHonestFailure(): Result<String> = runCatching {
        val device = GPU.requestAdapterSync().requestDeviceSync()
        val error = runCatching {
            device.importExternalTexture(GPUExternalTextureDescriptor(source = ExternalImageSourceToken("none")))
        }.exceptionOrNull()
        error?.message ?: error("expected importExternalTexture to fail")
    }

    /** External image copy must fail honestly. */
    fun copyExternalImageHonestFailure(): Result<String> = runCatching {
        val device = GPU.requestAdapterSync().requestDeviceSync()
        val error = runCatching {
            device.queue.copyExternalImageToTexture(
                GPUCopyExternalImageSourceInfo(source = ExternalImageSourceToken("none")),
                GPUCopyExternalImageDestInfo(texture = device.createTexture(
                    GPUTextureDescriptor(
                        size = GPUExtent3D(1, 1, 1),
                        format = GPUTextureFormat.RGBA8UNORM,
                        usage = GPUTextureUsage.COPY_DST or GPUTextureUsage.TEXTURE_BINDING,
                    ),
                )),
                GPUExtent3D(1, 1, 1),
            )
        }.exceptionOrNull()
        error?.message ?: error("expected copyExternalImageToTexture to fail")
    }

    /** Configure a native canvas context, clear it, and present one frame. */
    fun canvasClearPresent(context: GPUCanvasContext, device: GPUDevice, format: GPUTextureFormat): Result<String> =
        runCatching {
            context.configure(
                GPUCanvasConfiguration(
                    device = device,
                    format = format,
                    usage = GPUTextureUsage.RENDER_ATTACHMENT,
                    alphaMode = GPUCanvasAlphaMode.OPAQUE,
                ),
            )
            val frame = context.getCurrentTexture()
            val encoder = device.createCommandEncoder()
            val pass = encoder.beginRenderPass(
                GPURenderPassDescriptor(
                    colorAttachments = listOf(
                        GPURenderPassColorAttachment(
                            view = frame.createView(),
                            clearValue = GPUColor(0.1, 0.2, 0.3, 1.0),
                            loadOp = GPULoadOp.CLEAR,
                            storeOp = GPUStoreOp.STORE,
                        ),
                    ),
                ),
            )
            pass.end()
            device.queue.submit(encoder.finish())
            context.present()
            "presented ${frame.width}x${frame.height} ${format.idlName}"
        }
}

private class ExternalImageSourceToken(private val token: String) : ExternalImageSource {
    override val idlToken: String get() = token
}
