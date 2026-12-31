# WebGPU IDL 覆盖率账本（0.9）

- **口径**：WebGPU 1.0 核心 IDL 全量公开接口与成员（排除 DOM/Canvas 宿主绑定细节）；生成器自检：任何 IDL 成员缺登记即构建失败。
- 快照：`docs/idl/webgpu.idl`（W3C CRD 2026-11-16，见 `docs/idl/README.md`）。
- ✅ API 可用 · ⚠️ API 存在但该端/该能力按 WebGPU 语义诚实失败（见备注）

## GPUSupportedLimits

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute maxTextureDimension1D: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxTextureDimension2D: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxTextureDimension3D: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxTextureArrayLayers: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxBindGroups: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxBindGroupsPlusVertexBuffers: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxImmediateSize: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxBindingsPerBindGroup: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxDynamicUniformBuffersPerPipelineLayout: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxDynamicStorageBuffersPerPipelineLayout: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxSampledTexturesPerShaderStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxSamplersPerShaderStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxStorageBuffersPerShaderStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxStorageBuffersInVertexStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxStorageBuffersInFragmentStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxStorageTexturesPerShaderStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxStorageTexturesInVertexStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxStorageTexturesInFragmentStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxUniformBuffersPerShaderStage: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxUniformBufferBindingSize: unsigned long long` | ⏳ | 0.9 实现中 |
| `attribute maxStorageBufferBindingSize: unsigned long long` | ⏳ | 0.9 实现中 |
| `attribute minUniformBufferOffsetAlignment: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute minStorageBufferOffsetAlignment: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxVertexBuffers: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxBufferSize: unsigned long long` | ⏳ | 0.9 实现中 |
| `attribute maxVertexAttributes: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxVertexBufferArrayStride: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxInterStageShaderVariables: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxColorAttachments: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxColorAttachmentBytesPerSample: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxComputeWorkgroupStorageSize: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxComputeInvocationsPerWorkgroup: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxComputeWorkgroupSizeX: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxComputeWorkgroupSizeY: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxComputeWorkgroupSizeZ: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute maxComputeWorkgroupsPerDimension: unsigned long` | ⏳ | 0.9 实现中 |

## GPUSupportedFeatures

| 成员 | 状态 | 备注 |
|---|---|---|
| `setlike<DOMString>` | ⏳ | 0.9 实现中 |

## WGSLLanguageFeatures

| 成员 | 状态 | 备注 |
|---|---|---|
| `setlike<DOMString>` | ⏳ | 0.9 实现中 |

## GPUAdapterInfo

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute vendor: DOMString` | ⏳ | 0.9 实现中 |
| `attribute architecture: DOMString` | ⏳ | 0.9 实现中 |
| `attribute device: DOMString` | ⏳ | 0.9 实现中 |
| `attribute description: DOMString` | ⏳ | 0.9 实现中 |
| `attribute subgroupMinSize: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute subgroupMaxSize: unsigned long` | ⏳ | 0.9 实现中 |
| `attribute isFallbackAdapter: boolean` | ⏳ | 0.9 实现中 |

## GPU

| 成员 | 状态 | 备注 |
|---|---|---|
| `requestAdapter(GPURequestAdapterOptions options)` | ⏳ | 0.9 实现中 |
| `getPreferredCanvasFormat()` | ⏳ | 0.9 实现中 |
| `attribute wgslLanguageFeatures: WGSLLanguageFeatures` | ⏳ | 0.9 实现中 |

## GPUAdapter

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute features: GPUSupportedFeatures` | ⏳ | 0.9 实现中 |
| `attribute limits: GPUSupportedLimits` | ⏳ | 0.9 实现中 |
| `attribute info: GPUAdapterInfo` | ⏳ | 0.9 实现中 |
| `requestDevice(GPUDeviceDescriptor descriptor)` | ⏳ | 0.9 实现中 |

## GPUDevice

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute features: GPUSupportedFeatures` | ⏳ | 0.9 实现中 |
| `attribute limits: GPUSupportedLimits` | ⏳ | 0.9 实现中 |
| `attribute adapterInfo: GPUAdapterInfo` | ⏳ | 0.9 实现中 |
| `attribute queue: GPUQueue` | ⏳ | 0.9 实现中 |
| `destroy()` | ⏳ | 0.9 实现中 |
| `createBuffer(GPUBufferDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createTexture(GPUTextureDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createSampler(GPUSamplerDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `importExternalTexture(GPUExternalTextureDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createBindGroupLayout(GPUBindGroupLayoutDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createPipelineLayout(GPUPipelineLayoutDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createBindGroup(GPUBindGroupDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createShaderModule(GPUShaderModuleDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createComputePipeline(GPUComputePipelineDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createRenderPipeline(GPURenderPipelineDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createComputePipelineAsync(GPUComputePipelineDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createRenderPipelineAsync(GPURenderPipelineDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createCommandEncoder(GPUCommandEncoderDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createRenderBundleEncoder(GPURenderBundleEncoderDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `createQuerySet(GPUQuerySetDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `attribute lost: Promise<GPUDeviceLostInfo>` | ⏳ | 0.9 实现中 |
| `pushErrorScope(GPUErrorFilter filter)` | ⏳ | 0.9 实现中 |
| `popErrorScope()` | ⏳ | 0.9 实现中 |
| `attribute onuncapturederror: EventHandler` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUBuffer

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute size: GPUSize64Out` | ⏳ | 0.9 实现中 |
| `attribute usage: GPUFlagsConstant` | ⏳ | 0.9 实现中 |
| `attribute mapState: GPUBufferMapState` | ⏳ | 0.9 实现中 |
| `mapAsync(GPUMapModeFlags mode, GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `getMappedRange(GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `unmap()` | ⏳ | 0.9 实现中 |
| `destroy()` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUTexture

| 成员 | 状态 | 备注 |
|---|---|---|
| `createView(GPUTextureViewDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `destroy()` | ⏳ | 0.9 实现中 |
| `attribute width: GPUIntegerCoordinateOut` | ⏳ | 0.9 实现中 |
| `attribute height: GPUIntegerCoordinateOut` | ⏳ | 0.9 实现中 |
| `attribute depthOrArrayLayers: GPUIntegerCoordinateOut` | ⏳ | 0.9 实现中 |
| `attribute mipLevelCount: GPUIntegerCoordinateOut` | ⏳ | 0.9 实现中 |
| `attribute sampleCount: GPUSize32Out` | ⏳ | 0.9 实现中 |
| `attribute dimension: GPUTextureDimension` | ⏳ | 0.9 实现中 |
| `attribute format: GPUTextureFormat` | ⏳ | 0.9 实现中 |
| `attribute usage: GPUFlagsConstant` | ⏳ | 0.9 实现中 |
| `attribute textureBindingViewDimension: (GPUTextureViewDimension or undefined)` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUTextureView

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUExternalTexture

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUSampler

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUBindGroupLayout

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUBindGroup

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUPipelineLayout

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUShaderModule

| 成员 | 状态 | 备注 |
|---|---|---|
| `getCompilationInfo()` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUCompilationMessage

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute message: DOMString` | ⏳ | 0.9 实现中 |
| `attribute type: GPUCompilationMessageType` | ⏳ | 0.9 实现中 |
| `attribute lineNum: unsigned long long` | ⏳ | 0.9 实现中 |
| `attribute linePos: unsigned long long` | ⏳ | 0.9 实现中 |
| `attribute offset: unsigned long long` | ⏳ | 0.9 实现中 |
| `attribute length: unsigned long long` | ⏳ | 0.9 实现中 |

## GPUCompilationInfo

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute messages: FrozenArray<GPUCompilationMessage>` | ⏳ | 0.9 实现中 |

## GPUPipelineError

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute reason: GPUPipelineErrorReason` | ⏳ | 0.9 实现中 |

## GPUPipelineBase

| 成员 | 状态 | 备注 |
|---|---|---|
| `getBindGroupLayout(unsigned long index)` | ⏳ | 0.9 实现中 |

## GPUComputePipeline

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |
| `getBindGroupLayout(unsigned long index)` | ⏳ | 0.9 实现中 |

## GPURenderPipeline

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |
| `getBindGroupLayout(unsigned long index)` | ⏳ | 0.9 实现中 |

## GPUCommandBuffer

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUCommandEncoder

| 成员 | 状态 | 备注 |
|---|---|---|
| `beginRenderPass(GPURenderPassDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `beginComputePass(GPUComputePassDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `copyBufferToBuffer(GPUBuffer source, GPUBuffer destination, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `copyBufferToBuffer(GPUBuffer source, GPUSize64 sourceOffset, GPUBuffer destination, GPUSize64 destinationOffset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `copyBufferToTexture(GPUTexelCopyBufferInfo source, GPUTexelCopyTextureInfo destination, GPUExtent3D copySize)` | ⏳ | 0.9 实现中 |
| `copyTextureToBuffer(GPUTexelCopyTextureInfo source, GPUTexelCopyBufferInfo destination, GPUExtent3D copySize)` | ⏳ | 0.9 实现中 |
| `copyTextureToTexture(GPUTexelCopyTextureInfo source, GPUTexelCopyTextureInfo destination, GPUExtent3D copySize)` | ⏳ | 0.9 实现中 |
| `clearBuffer(GPUBuffer buffer, GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `resolveQuerySet(GPUQuerySet querySet, GPUSize32 firstQuery, GPUSize32 queryCount, GPUBuffer destination, GPUSize64 destinationOffset)` | ⏳ | 0.9 实现中 |
| `finish(GPUCommandBufferDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |
| `pushDebugGroup(USVString groupLabel)` | ⏳ | 0.9 实现中 |
| `popDebugGroup()` | ⏳ | 0.9 实现中 |
| `insertDebugMarker(USVString markerLabel)` | ⏳ | 0.9 实现中 |

## GPUBindingCommandsMixin

| 成员 | 状态 | 备注 |
|---|---|---|
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, sequence<GPUBufferDynamicOffset> dynamicOffsets)` | ⏳ | 0.9 实现中 |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, Uint32Array dynamicOffsetsData, GPUSize64 dynamicOffsetsDataStart, GPUSize32 dynamicOffsetsDataLength)` | ⏳ | 0.9 实现中 |
| `setImmediates(GPUSize32 rangeOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 dataSize)` | ⏳ | 0.9 实现中 |

## GPUDebugCommandsMixin

| 成员 | 状态 | 备注 |
|---|---|---|
| `pushDebugGroup(USVString groupLabel)` | ⏳ | 0.9 实现中 |
| `popDebugGroup()` | ⏳ | 0.9 实现中 |
| `insertDebugMarker(USVString markerLabel)` | ⏳ | 0.9 实现中 |

## GPUComputePassEncoder

| 成员 | 状态 | 备注 |
|---|---|---|
| `setPipeline(GPUComputePipeline pipeline)` | ⏳ | 0.9 实现中 |
| `dispatchWorkgroups(GPUSize32 workgroupCountX, GPUSize32 workgroupCountY, GPUSize32 workgroupCountZ)` | ⏳ | 0.9 实现中 |
| `dispatchWorkgroupsIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ⏳ | 0.9 实现中 |
| `end()` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |
| `pushDebugGroup(USVString groupLabel)` | ⏳ | 0.9 实现中 |
| `popDebugGroup()` | ⏳ | 0.9 实现中 |
| `insertDebugMarker(USVString markerLabel)` | ⏳ | 0.9 实现中 |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, sequence<GPUBufferDynamicOffset> dynamicOffsets)` | ⏳ | 0.9 实现中 |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, Uint32Array dynamicOffsetsData, GPUSize64 dynamicOffsetsDataStart, GPUSize32 dynamicOffsetsDataLength)` | ⏳ | 0.9 实现中 |
| `setImmediates(GPUSize32 rangeOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 dataSize)` | ⏳ | 0.9 实现中 |

## GPURenderPassEncoder

| 成员 | 状态 | 备注 |
|---|---|---|
| `setViewport(float x, float y, float width, float height, float minDepth, float maxDepth)` | ⏳ | 0.9 实现中 |
| `setScissorRect(GPUIntegerCoordinate x, GPUIntegerCoordinate y, GPUIntegerCoordinate width, GPUIntegerCoordinate height)` | ⏳ | 0.9 实现中 |
| `setBlendConstant(GPUColor color)` | ⏳ | 0.9 实现中 |
| `setStencilReference(GPUStencilValue reference)` | ⏳ | 0.9 实现中 |
| `beginOcclusionQuery(GPUSize32 queryIndex)` | ⏳ | 0.9 实现中 |
| `endOcclusionQuery()` | ⏳ | 0.9 实现中 |
| `executeBundles(sequence<GPURenderBundle> bundles)` | ⏳ | 0.9 实现中 |
| `end()` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |
| `pushDebugGroup(USVString groupLabel)` | ⏳ | 0.9 实现中 |
| `popDebugGroup()` | ⏳ | 0.9 实现中 |
| `insertDebugMarker(USVString markerLabel)` | ⏳ | 0.9 实现中 |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, sequence<GPUBufferDynamicOffset> dynamicOffsets)` | ⏳ | 0.9 实现中 |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, Uint32Array dynamicOffsetsData, GPUSize64 dynamicOffsetsDataStart, GPUSize32 dynamicOffsetsDataLength)` | ⏳ | 0.9 实现中 |
| `setImmediates(GPUSize32 rangeOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 dataSize)` | ⏳ | 0.9 实现中 |
| `setPipeline(GPURenderPipeline pipeline)` | ⏳ | 0.9 实现中 |
| `setIndexBuffer(GPUBuffer buffer, GPUIndexFormat indexFormat, GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `setVertexBuffer(GPUIndex32 slot, GPUBuffer? buffer, GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `draw(GPUSize32 vertexCount, GPUSize32 instanceCount, GPUSize32 firstVertex, GPUSize32 firstInstance)` | ⏳ | 0.9 实现中 |
| `drawIndexed(GPUSize32 indexCount, GPUSize32 instanceCount, GPUSize32 firstIndex, GPUSignedOffset32 baseVertex, GPUSize32 firstInstance)` | ⏳ | 0.9 实现中 |
| `drawIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ⏳ | 0.9 实现中 |
| `drawIndexedIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ⏳ | 0.9 实现中 |

## GPURenderCommandsMixin

| 成员 | 状态 | 备注 |
|---|---|---|
| `setPipeline(GPURenderPipeline pipeline)` | ⏳ | 0.9 实现中 |
| `setIndexBuffer(GPUBuffer buffer, GPUIndexFormat indexFormat, GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `setVertexBuffer(GPUIndex32 slot, GPUBuffer? buffer, GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `draw(GPUSize32 vertexCount, GPUSize32 instanceCount, GPUSize32 firstVertex, GPUSize32 firstInstance)` | ⏳ | 0.9 实现中 |
| `drawIndexed(GPUSize32 indexCount, GPUSize32 instanceCount, GPUSize32 firstIndex, GPUSignedOffset32 baseVertex, GPUSize32 firstInstance)` | ⏳ | 0.9 实现中 |
| `drawIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ⏳ | 0.9 实现中 |
| `drawIndexedIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ⏳ | 0.9 实现中 |

## GPURenderBundle

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPURenderBundleEncoder

| 成员 | 状态 | 备注 |
|---|---|---|
| `finish(GPURenderBundleDescriptor descriptor)` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |
| `pushDebugGroup(USVString groupLabel)` | ⏳ | 0.9 实现中 |
| `popDebugGroup()` | ⏳ | 0.9 实现中 |
| `insertDebugMarker(USVString markerLabel)` | ⏳ | 0.9 实现中 |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, sequence<GPUBufferDynamicOffset> dynamicOffsets)` | ⏳ | 0.9 实现中 |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, Uint32Array dynamicOffsetsData, GPUSize64 dynamicOffsetsDataStart, GPUSize32 dynamicOffsetsDataLength)` | ⏳ | 0.9 实现中 |
| `setImmediates(GPUSize32 rangeOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 dataSize)` | ⏳ | 0.9 实现中 |
| `setPipeline(GPURenderPipeline pipeline)` | ⏳ | 0.9 实现中 |
| `setIndexBuffer(GPUBuffer buffer, GPUIndexFormat indexFormat, GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `setVertexBuffer(GPUIndex32 slot, GPUBuffer? buffer, GPUSize64 offset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `draw(GPUSize32 vertexCount, GPUSize32 instanceCount, GPUSize32 firstVertex, GPUSize32 firstInstance)` | ⏳ | 0.9 实现中 |
| `drawIndexed(GPUSize32 indexCount, GPUSize32 instanceCount, GPUSize32 firstIndex, GPUSignedOffset32 baseVertex, GPUSize32 firstInstance)` | ⏳ | 0.9 实现中 |
| `drawIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ⏳ | 0.9 实现中 |
| `drawIndexedIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ⏳ | 0.9 实现中 |

## GPUQueue

| 成员 | 状态 | 备注 |
|---|---|---|
| `submit(sequence<GPUCommandBuffer> commandBuffers)` | ⏳ | 0.9 实现中 |
| `onSubmittedWorkDone()` | ⏳ | 0.9 实现中 |
| `writeBuffer(GPUBuffer buffer, GPUSize64 bufferOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 size)` | ⏳ | 0.9 实现中 |
| `writeTexture(GPUTexelCopyTextureInfo destination, AllowSharedBufferSource data, GPUTexelCopyBufferLayout dataLayout, GPUExtent3D size)` | ⏳ | 0.9 实现中 |
| `copyExternalImageToTexture(GPUCopyExternalImageSourceInfo source, GPUCopyExternalImageDestInfo destination, GPUExtent3D copySize)` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUQuerySet

| 成员 | 状态 | 备注 |
|---|---|---|
| `destroy()` | ⏳ | 0.9 实现中 |
| `attribute type: GPUQueryType` | ⏳ | 0.9 实现中 |
| `attribute count: GPUSize32Out` | ⏳ | 0.9 实现中 |
| `attribute label: USVString` | ⏳ | 0.9 实现中 |

## GPUCanvasContext

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute canvas: (HTMLCanvasElement or OffscreenCanvas)` | ⏳ | 0.9 实现中 |
| `configure(GPUCanvasConfiguration configuration)` | ⏳ | 0.9 实现中 |
| `unconfigure()` | ⏳ | 0.9 实现中 |
| `getConfiguration()` | ⏳ | 0.9 实现中 |
| `getCurrentTexture()` | ⏳ | 0.9 实现中 |

## GPUDeviceLostInfo

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute reason: GPUDeviceLostReason` | ⏳ | 0.9 实现中 |
| `attribute message: DOMString` | ⏳ | 0.9 实现中 |

## GPUError

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute message: DOMString` | ⏳ | 0.9 实现中 |

## GPUValidationError

| 成员 | 状态 | 备注 |
|---|---|---|
| （无成员对象） | ✅ | 句柄类型 |

## GPUOutOfMemoryError

| 成员 | 状态 | 备注 |
|---|---|---|
| （无成员对象） | ✅ | 句柄类型 |

## GPUInternalError

| 成员 | 状态 | 备注 |
|---|---|---|
| （无成员对象） | ✅ | 句柄类型 |

## GPUUncapturedErrorEvent

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute error: GPUError` | ⏳ | 0.9 实现中 |

