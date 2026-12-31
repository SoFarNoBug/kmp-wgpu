package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.GPUBufferDescriptor
import com.jlj.kmp.wgpu.GPUBufferUsage
import com.jlj.kmp.wgpu.GPUBindGroupDescriptor
import com.jlj.kmp.wgpu.GPUBindGroupEntry
import com.jlj.kmp.wgpu.GPUBindGroupLayoutDescriptor
import com.jlj.kmp.wgpu.GPUBindGroupLayoutEntry
import com.jlj.kmp.wgpu.GPUBufferBinding
import com.jlj.kmp.wgpu.GPUBufferBindingLayout
import com.jlj.kmp.wgpu.GPUBufferBindingType
import com.jlj.kmp.wgpu.GPUCanvasAlphaMode
import com.jlj.kmp.wgpu.GPUCanvasConfiguration
import com.jlj.kmp.wgpu.GPUCanvasContext
import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUColorTargetState
import com.jlj.kmp.wgpu.GPUCommandEncoder
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUFragmentState
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPUPipelineLayout
import com.jlj.kmp.wgpu.GPUPipelineLayoutDescriptor
import com.jlj.kmp.wgpu.GPUPrimitiveState
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPURenderPipeline
import com.jlj.kmp.wgpu.GPURenderPipelineDescriptor
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUShaderStage
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GPUVertexState
import com.jlj.kmp.wgpu.GpuException
import com.jlj.kmp.wgpu.GPUBuffer
import com.jlj.kmp.wgpu.resizeCanvas

/**
 * Fullscreen-pass sugar over the 0.9 IDL runtime. Host pumps [tick]; with no fragment shader
 * set, [tick] only clears the canvas. The fragment shader receives `FrameUniforms`
 * (`u.time`, `u.resolution`) via group(0) binding 0, see [FRAME_UNIFORMS_WGSL].
 */
class FullscreenPass internal constructor(
    private val context: GPUCanvasContext,
    private val device: GPUDevice,
    private val format: GPUTextureFormat,
) {
    private var width: Int = context.width
    private var height: Int = context.height
    private var time: Float = 0f
    private var playing: Boolean = true
    private var destroyed: Boolean = false

    private val uniformBuf: GPUBuffer = device.createBuffer(
        GPUBufferDescriptor(size = 32, usage = GPUBufferUsage.UNIFORM or GPUBufferUsage.COPY_DST),
    )
    private val bindGroupLayout = device.createBindGroupLayout(
        GPUBindGroupLayoutDescriptor(
            entries = listOf(
                GPUBindGroupLayoutEntry(
                    binding = 0,
                    visibility = GPUShaderStage.FRAGMENT,
                    buffer = GPUBufferBindingLayout(type = GPUBufferBindingType.UNIFORM),
                ),
            ),
        ),
    )
    private val pipeLayout: GPUPipelineLayout =
        device.createPipelineLayout(GPUPipelineLayoutDescriptor(bindGroupLayouts = listOf(bindGroupLayout)))
    private val bindGroup = device.createBindGroup(
        GPUBindGroupDescriptor(
            layout = bindGroupLayout,
            entries = listOf(GPUBindGroupEntry(binding = 0, resource = GPUBufferBinding(uniformBuf))),
        ),
    )
    private var pipeCustom: GPURenderPipeline? = null

    private val errors = ArrayList<Pair<String, String>>()
    private var lastCode: String = ""
    private var lastMsg: String = ""

    fun resize(width: Int, height: Int) {
        val w = width.coerceAtLeast(1)
        val h = height.coerceAtLeast(1)
        if (w == this.width && h == this.height && w == context.width && h == context.height) return
        this.width = w
        this.height = h
        try {
            context.resizeCanvas(w, h)
            context.configure(
                GPUCanvasConfiguration(
                    device = device,
                    format = format,
                    usage = GPUTextureUsage.RENDER_ATTACHMENT,
                    alphaMode = GPUCanvasAlphaMode.OPAQUE,
                ),
            )
        } catch (t: Throwable) {
            recordError("E_SURFACE", t.message ?: t.toString())
        }
    }

    /** Sets the WGSL fragment code (`@fragment fn fs_main(@location(0) uv: vec2f) -> @location(0) vec4f`). Empty clears. */
    fun setFragmentShader(wgslFs: String): Boolean {
        val trimmed = wgslFs.trim()
        if (trimmed.isEmpty()) {
            pipeCustom = null
            return true
        }
        return try {
            val module = device.createShaderModule(
                GPUShaderModuleDescriptor(code = FULLSCREEN_VS_WGSL + FRAME_UNIFORMS_WGSL + trimmed),
            )
            pipeCustom = device.createRenderPipeline(
                GPURenderPipelineDescriptor(
                    label = "kmp-fragment",
                    layout = pipeLayout,
                    vertex = GPUVertexState(module = module, entryPoint = "vs_main"),
                    primitive = GPUPrimitiveState(),
                    fragment = GPUFragmentState(
                        module = module,
                        entryPoint = "fs_main",
                        targets = listOf(GPUColorTargetState(format = format)),
                    ),
                ),
            )
            true
        } catch (t: Throwable) {
            pipeCustom = null
            recordError("E_SHADER_CUSTOM", t.message ?: t.toString())
            runCatching { tick(0f) }
            playing = false
            false
        }
    }

    fun setPlaying(playing: Boolean) {
        this.playing = playing
    }

    fun tick(dtSecs: Float): Boolean {
        if (!playing || destroyed) return true
        return try {
            val frameTex = context.getCurrentTexture()
            val view = frameTex.createView()
            val encoder = device.createCommandEncoder()
            val pass = encoder.beginRenderPass(
                GPURenderPassDescriptor(
                    label = "kmp-tick-pass",
                    colorAttachments = listOf(
                        GPURenderPassColorAttachment(
                            view = view,
                            clearValue = CLEAR_COLOR,
                            loadOp = GPULoadOp.CLEAR,
                            storeOp = GPUStoreOp.STORE,
                        ),
                    ),
                ),
            )
            val pipe = pipeCustom
            if (pipe != null) {
                time += dtSecs.coerceAtLeast(0f)
                val u = floatBytes(
                    floatArrayOf(
                        time, 0f, 0f, 0f,
                        width.toFloat(), height.toFloat(), 0f, 0f,
                    ),
                )
                device.queue.writeBuffer(uniformBuf, 0, u)
                pass.setPipeline(pipe)
                pass.setBindGroup(0, bindGroup)
                pass.draw(3)
            }
            pass.end()
            device.queue.submit(encoder.finish())
            context.present()
            true
        } catch (t: Throwable) {
            recordError("E_SURFACE", t.message ?: t.toString())
            false
        }
    }

    fun backendId(): String = device.backendLabel()

    fun lastErrorCode(): String = lastCode

    fun lastErrorMessage(): String = lastMsg

    fun drainErrors(): List<Pair<String, String>> {
        val out = errors.toList()
        errors.clear()
        return out
    }

    fun destroy() {
        if (destroyed) return
        destroyed = true
        runCatching { context.unconfigure() }
        runCatching { device.destroy() }
    }

    private fun recordError(code: String, message: String) {
        lastCode = code
        lastMsg = message
        errors.add(code to message)
    }

    companion object {
        private val CLEAR_COLOR = GPUColor(0.05, 0.06, 0.1, 1.0)
    }
}

/** Vertex shader for the fullscreen triangle (declared here for readability / reuse by tests). */
const val FULLSCREEN_VS_WGSL: String = """
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    var p = array<vec2f, 3>(
        vec2f(-1.0, -1.0),
        vec2f( 3.0, -1.0),
        vec2f(-1.0,  3.0),
    );
    var out: VsOut;
    out.pos = vec4f(p[vi], 0.0, 1.0);
    out.uv = p[vi] * 0.5 + vec2f(0.5, 0.5);
    return out;
}
"""

/** FrameUniforms layout used by [FullscreenPass] custom fragment shaders. */
const val FRAME_UNIFORMS_WGSL: String = """
struct FrameUniforms {
    time: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
    resolution: vec2f,
    _pad3: vec2f,
}

@group(0) @binding(0) var<uniform> u: FrameUniforms;
"""
