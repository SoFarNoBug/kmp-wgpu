package com.jlj.kmp.wgpu

class GPUBindGroupLayout internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "bind_group_layout")

class GPUBindGroup internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "bind_group")

class GPUPipelineLayout internal constructor(
    internal val device: GPUDevice,
    h: Long,
) : IdlObject(h, "pipeline_layout")
