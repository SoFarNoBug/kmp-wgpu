# WebGPU IDL 覆盖率账本（0.9）

- **口径**：WebGPU 1.0 核心 IDL 全量公开接口与成员（排除 DOM/Canvas 宿主绑定细节）；生成器自检：任何 IDL 成员缺登记即构建失败。
- 快照：`docs/idl/webgpu.idl`（W3C CRD 2026-11-16，见 `docs/idl/README.md`）。
- ✅ API 可用 · ⚠️ API 存在但该端/该能力按 WebGPU 语义诚实失败（见备注）

## GPUSupportedLimits

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute maxTextureDimension1D: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxTextureDimension2D: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxTextureDimension3D: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxTextureArrayLayers: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxBindGroups: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxBindGroupsPlusVertexBuffers: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxImmediateSize: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxBindingsPerBindGroup: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxDynamicUniformBuffersPerPipelineLayout: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxDynamicStorageBuffersPerPipelineLayout: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxSampledTexturesPerShaderStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxSamplersPerShaderStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxStorageBuffersPerShaderStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxStorageBuffersInVertexStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxStorageBuffersInFragmentStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxStorageTexturesPerShaderStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxStorageTexturesInVertexStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxStorageTexturesInFragmentStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxUniformBuffersPerShaderStage: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxUniformBufferBindingSize: unsigned long long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxStorageBufferBindingSize: unsigned long long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute minUniformBufferOffsetAlignment: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute minStorageBufferOffsetAlignment: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxVertexBuffers: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxBufferSize: unsigned long long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxVertexAttributes: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxVertexBufferArrayStride: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxInterStageShaderVariables: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxColorAttachments: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxColorAttachmentBytesPerSample: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxComputeWorkgroupStorageSize: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxComputeInvocationsPerWorkgroup: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxComputeWorkgroupSizeX: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxComputeWorkgroupSizeY: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxComputeWorkgroupSizeZ: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute maxComputeWorkgroupsPerDimension: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUSupportedFeatures

| 成员 | 状态 | 备注 |
|---|---|---|
| `setlike<DOMString>` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## WGSLLanguageFeatures

| 成员 | 状态 | 备注 |
|---|---|---|
| `setlike<DOMString>` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUAdapterInfo

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute vendor: DOMString` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute architecture: DOMString` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute device: DOMString` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute description: DOMString` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute subgroupMinSize: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute subgroupMaxSize: unsigned long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute isFallbackAdapter: boolean` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPU

| 成员 | 状态 | 备注 |
|---|---|---|
| `requestAdapter(GPURequestAdapterOptions options)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `getPreferredCanvasFormat()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute wgslLanguageFeatures: WGSLLanguageFeatures` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUAdapter

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute features: GPUSupportedFeatures` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute limits: GPUSupportedLimits` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute info: GPUAdapterInfo` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `requestDevice(GPUDeviceDescriptor descriptor)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUDevice

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute features: GPUSupportedFeatures` | ✅ | 0.9 IDL 运行时 |
| `attribute limits: GPUSupportedLimits` | ✅ | 0.9 IDL 运行时 |
| `attribute adapterInfo: GPUAdapterInfo` | ✅ | 0.9 IDL 运行时 |
| `attribute queue: GPUQueue` | ✅ | 0.9 IDL 运行时 |
| `destroy()` | ✅ | 0.9 IDL 运行时 |
| `createBuffer(GPUBufferDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createTexture(GPUTextureDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createSampler(GPUSamplerDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `importExternalTexture(GPUExternalTextureDescriptor descriptor)` | ⚠️ | 本机 wgpu 30 不支持（DX12/Metal in-progress），按标准语义报错 |
| `createBindGroupLayout(GPUBindGroupLayoutDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createPipelineLayout(GPUPipelineLayoutDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createBindGroup(GPUBindGroupDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createShaderModule(GPUShaderModuleDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createComputePipeline(GPUComputePipelineDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createRenderPipeline(GPURenderPipelineDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createComputePipelineAsync(GPUComputePipelineDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createRenderPipelineAsync(GPURenderPipelineDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createCommandEncoder(GPUCommandEncoderDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createRenderBundleEncoder(GPURenderBundleEncoderDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `createQuerySet(GPUQuerySetDescriptor descriptor)` | ✅ | 0.9 IDL 运行时 |
| `attribute lost: Promise<GPUDeviceLostInfo>` | ✅ | 0.9 IDL 运行时 |
| `pushErrorScope(GPUErrorFilter filter)` | ✅ | 0.9 IDL 运行时 |
| `popErrorScope()` | ✅ | 0.9 IDL 运行时 |
| `attribute onuncapturederror: EventHandler` | ✅ | 0.9 IDL 运行时 |
| `attribute label: USVString` | ✅ | 0.9 IDL 运行时 |

## GPUBuffer

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute size: GPUSize64Out` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute usage: GPUFlagsConstant` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute mapState: GPUBufferMapState` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `mapAsync(GPUMapModeFlags mode, GPUSize64 offset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `getMappedRange(GPUSize64 offset, GPUSize64 size)` | ✅ | Kotlin 返回 ByteArray 副本（无 JS ArrayBuffer 原地写语义） |
| `unmap()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `destroy()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUTexture

| 成员 | 状态 | 备注 |
|---|---|---|
| `createView(GPUTextureViewDescriptor descriptor)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `destroy()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute width: GPUIntegerCoordinateOut` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute height: GPUIntegerCoordinateOut` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute depthOrArrayLayers: GPUIntegerCoordinateOut` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute mipLevelCount: GPUIntegerCoordinateOut` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute sampleCount: GPUSize32Out` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute dimension: GPUTextureDimension` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute format: GPUTextureFormat` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute usage: GPUFlagsConstant` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute textureBindingViewDimension: (GPUTextureViewDimension or undefined)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUTextureView
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUExternalTexture
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUSampler
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUBindGroupLayout
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUBindGroup
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUPipelineLayout
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUShaderModule

| 成员 | 状态 | 备注 |
|---|---|---|
| `getCompilationInfo()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUCompilationMessage

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute message: DOMString` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute type: GPUCompilationMessageType` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute lineNum: unsigned long long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute linePos: unsigned long long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute offset: unsigned long long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute length: unsigned long long` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUCompilationInfo

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute messages: FrozenArray<GPUCompilationMessage>` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUPipelineError

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute reason: GPUPipelineErrorReason` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUPipelineBase

| 成员 | 状态 | 备注 |
|---|---|---|
| `getBindGroupLayout(unsigned long index)` | ✅ | 0.9 IDL 运行时（wgpu get_bind_group_layout） |

## GPUComputePipeline
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |
| `getBindGroupLayout(unsigned long index)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPURenderPipeline
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |
| `getBindGroupLayout(unsigned long index)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUCommandBuffer
> 句柄类型（由对应 create 方法产出）

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUCommandEncoder

| 成员 | 状态 | 备注 |
|---|---|---|
| `beginRenderPass(GPURenderPassDescriptor descriptor)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `beginComputePass(GPUComputePassDescriptor descriptor)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `copyBufferToBuffer(GPUBuffer source, GPUBuffer destination, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `copyBufferToBuffer(GPUBuffer source, GPUSize64 sourceOffset, GPUBuffer destination, GPUSize64 destinationOffset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `copyBufferToTexture(GPUTexelCopyBufferInfo source, GPUTexelCopyTextureInfo destination, GPUExtent3D copySize)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `copyTextureToBuffer(GPUTexelCopyTextureInfo source, GPUTexelCopyBufferInfo destination, GPUExtent3D copySize)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `copyTextureToTexture(GPUTexelCopyTextureInfo source, GPUTexelCopyTextureInfo destination, GPUExtent3D copySize)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `clearBuffer(GPUBuffer buffer, GPUSize64 offset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `resolveQuerySet(GPUQuerySet querySet, GPUSize32 firstQuery, GPUSize32 queryCount, GPUBuffer destination, GPUSize64 destinationOffset)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `finish(GPUCommandBufferDescriptor descriptor)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |
| `pushDebugGroup(USVString groupLabel)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `popDebugGroup()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `insertDebugMarker(USVString markerLabel)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUBindingCommandsMixin

| 成员 | 状态 | 备注 |
|---|---|---|
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, sequence<GPUBufferDynamicOffset> dynamicOffsets)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, Uint32Array dynamicOffsetsData, GPUSize64 dynamicOffsetsDataStart, GPUSize32 dynamicOffsetsDataLength)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setImmediates(GPUSize32 rangeOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 dataSize)` | ✅ | 0.9 IDL 运行时（计算/渲染通道已接线；bundle 内不支持如实报错） |

## GPUDebugCommandsMixin

| 成员 | 状态 | 备注 |
|---|---|---|
| `pushDebugGroup(USVString groupLabel)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `popDebugGroup()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `insertDebugMarker(USVString markerLabel)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUComputePassEncoder

| 成员 | 状态 | 备注 |
|---|---|---|
| `setPipeline(GPUComputePipeline pipeline)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `dispatchWorkgroups(GPUSize32 workgroupCountX, GPUSize32 workgroupCountY, GPUSize32 workgroupCountZ)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `dispatchWorkgroupsIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `end()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |
| `pushDebugGroup(USVString groupLabel)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `popDebugGroup()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `insertDebugMarker(USVString markerLabel)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, sequence<GPUBufferDynamicOffset> dynamicOffsets)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, Uint32Array dynamicOffsetsData, GPUSize64 dynamicOffsetsDataStart, GPUSize32 dynamicOffsetsDataLength)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setImmediates(GPUSize32 rangeOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 dataSize)` | ✅ | 0.9 IDL 运行时（wgpu set_immediates） |

## GPURenderPassEncoder

| 成员 | 状态 | 备注 |
|---|---|---|
| `setViewport(float x, float y, float width, float height, float minDepth, float maxDepth)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setScissorRect(GPUIntegerCoordinate x, GPUIntegerCoordinate y, GPUIntegerCoordinate width, GPUIntegerCoordinate height)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setBlendConstant(GPUColor color)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setStencilReference(GPUStencilValue reference)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `beginOcclusionQuery(GPUSize32 queryIndex)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `endOcclusionQuery()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `executeBundles(sequence<GPURenderBundle> bundles)` | ✅ | 0.9 IDL 运行时（execute_bundles） |
| `end()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |
| `pushDebugGroup(USVString groupLabel)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `popDebugGroup()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `insertDebugMarker(USVString markerLabel)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, sequence<GPUBufferDynamicOffset> dynamicOffsets)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, Uint32Array dynamicOffsetsData, GPUSize64 dynamicOffsetsDataStart, GPUSize32 dynamicOffsetsDataLength)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setImmediates(GPUSize32 rangeOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 dataSize)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setPipeline(GPURenderPipeline pipeline)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setIndexBuffer(GPUBuffer buffer, GPUIndexFormat indexFormat, GPUSize64 offset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setVertexBuffer(GPUIndex32 slot, GPUBuffer? buffer, GPUSize64 offset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `draw(GPUSize32 vertexCount, GPUSize32 instanceCount, GPUSize32 firstVertex, GPUSize32 firstInstance)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `drawIndexed(GPUSize32 indexCount, GPUSize32 instanceCount, GPUSize32 firstIndex, GPUSignedOffset32 baseVertex, GPUSize32 firstInstance)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `drawIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `drawIndexedIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPURenderCommandsMixin

| 成员 | 状态 | 备注 |
|---|---|---|
| `setPipeline(GPURenderPipeline pipeline)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setIndexBuffer(GPUBuffer buffer, GPUIndexFormat indexFormat, GPUSize64 offset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `setVertexBuffer(GPUIndex32 slot, GPUBuffer? buffer, GPUSize64 offset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `draw(GPUSize32 vertexCount, GPUSize32 instanceCount, GPUSize32 firstVertex, GPUSize32 firstInstance)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `drawIndexed(GPUSize32 indexCount, GPUSize32 instanceCount, GPUSize32 firstIndex, GPUSignedOffset32 baseVertex, GPUSize32 firstInstance)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `drawIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `drawIndexedIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPURenderBundle

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPURenderBundleEncoder

| 成员 | 状态 | 备注 |
|---|---|---|
| `finish(GPURenderBundleDescriptor descriptor)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |
| `pushDebugGroup(USVString groupLabel)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `popDebugGroup()` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `insertDebugMarker(USVString markerLabel)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, sequence<GPUBufferDynamicOffset> dynamicOffsets)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `setBindGroup(GPUIndex32 index, GPUBindGroup? bindGroup, Uint32Array dynamicOffsetsData, GPUSize64 dynamicOffsetsDataStart, GPUSize32 dynamicOffsetsDataLength)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `setImmediates(GPUSize32 rangeOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 dataSize)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `setPipeline(GPURenderPipeline pipeline)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `setIndexBuffer(GPUBuffer buffer, GPUIndexFormat indexFormat, GPUSize64 offset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `setVertexBuffer(GPUIndex32 slot, GPUBuffer? buffer, GPUSize64 offset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `draw(GPUSize32 vertexCount, GPUSize32 instanceCount, GPUSize32 firstVertex, GPUSize32 firstInstance)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `drawIndexed(GPUSize32 indexCount, GPUSize32 instanceCount, GPUSize32 firstIndex, GPUSignedOffset32 baseVertex, GPUSize32 firstInstance)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `drawIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |
| `drawIndexedIndirect(GPUBuffer indirectBuffer, GPUSize64 indirectOffset)` | ✅ | 0.9 IDL 运行时（RenderBundle 录制） |

## GPUQueue

| 成员 | 状态 | 备注 |
|---|---|---|
| `submit(sequence<GPUCommandBuffer> commandBuffers)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `onSubmittedWorkDone()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `writeBuffer(GPUBuffer buffer, GPUSize64 bufferOffset, AllowSharedBufferSource data, GPUSize64 dataOffset, GPUSize64 size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `writeTexture(GPUTexelCopyTextureInfo destination, AllowSharedBufferSource data, GPUTexelCopyBufferLayout dataLayout, GPUExtent3D size)` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `copyExternalImageToTexture(GPUCopyExternalImageSourceInfo source, GPUCopyExternalImageDestInfo destination, GPUExtent3D copySize)` | ⚠️ | ⚠️ 外部图像拷贝本机不支持，按标准语义报错 |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUQuerySet

| 成员 | 状态 | 备注 |
|---|---|---|
| `destroy()` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute type: GPUQueryType` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute count: GPUSize32Out` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute label: USVString` | ✅ | GPUObjectBase.label 由 IdlObject 基类提供 |

## GPUCanvasContext

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute canvas: (HTMLCanvasElement or OffscreenCanvas)` | ⚠️ | 宿主 canvas 对象本体为 DOM 绑定细节，不建模；平台入口 GPU.createCanvasContext 绑定原生 surface |
| `configure(GPUCanvasConfiguration configuration)` | ✅ | 0.9 IDL 运行时 + 原生画布（Android Surface / iOS CAMetalLayer / Ohos OHNativeWindow / H5 HTMLCanvasElement） |
| `unconfigure()` | ✅ | 0.9 IDL 运行时 + 原生画布（Android Surface / iOS CAMetalLayer / Ohos OHNativeWindow / H5 HTMLCanvasElement） |
| `getConfiguration()` | ✅ | 0.9 IDL 运行时 + 原生画布（Android Surface / iOS CAMetalLayer / Ohos OHNativeWindow / H5 HTMLCanvasElement） |
| `getCurrentTexture()` | ✅ | 0.9 IDL 运行时 + 原生画布（Android Surface / iOS CAMetalLayer / Ohos OHNativeWindow / H5 HTMLCanvasElement） |

## GPUDeviceLostInfo

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute reason: GPUDeviceLostReason` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |
| `attribute message: DOMString` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

## GPUError

| 成员 | 状态 | 备注 |
|---|---|---|
| `attribute message: DOMString` | ✅ | 0.9 IDL 运行时（Rust wgpu 30 + Kotlin 暴露） |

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
| `attribute error: GPUError` | ✅ | 错误对象暴露（事件构造为宿主细节） |

