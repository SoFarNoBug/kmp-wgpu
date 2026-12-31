package com.jlj.kmp.wgpu.surface

import com.jlj.kmp.wgpu.GPUBindGroupDescriptor
import com.jlj.kmp.wgpu.GPUBindGroupEntry
import com.jlj.kmp.wgpu.GPUBindGroupLayoutDescriptor
import com.jlj.kmp.wgpu.GPUBindGroupLayoutEntry
import com.jlj.kmp.wgpu.GPUBufferBinding
import com.jlj.kmp.wgpu.GPUBufferBindingLayout
import com.jlj.kmp.wgpu.GPUBufferBindingType
import com.jlj.kmp.wgpu.GPUBufferDescriptor
import com.jlj.kmp.wgpu.GPUBufferUsage
import com.jlj.kmp.wgpu.GPUColor
import com.jlj.kmp.wgpu.GPUColorTargetState
import com.jlj.kmp.wgpu.GPUCompareFunction
import com.jlj.kmp.wgpu.GPUCullMode
import com.jlj.kmp.wgpu.GPUDepthStencilState
import com.jlj.kmp.wgpu.GPUFragmentState
import com.jlj.kmp.wgpu.GPUIndexFormat
import com.jlj.kmp.wgpu.GPULoadOp
import com.jlj.kmp.wgpu.GPUPipelineLayoutDescriptor
import com.jlj.kmp.wgpu.GPUPrimitiveState
import com.jlj.kmp.wgpu.GPURenderPassColorAttachment
import com.jlj.kmp.wgpu.GPURenderPassDepthStencilAttachment
import com.jlj.kmp.wgpu.GPURenderPassDescriptor
import com.jlj.kmp.wgpu.GPURenderPipelineDescriptor
import com.jlj.kmp.wgpu.GPUSamplerBindingLayout
import com.jlj.kmp.wgpu.GPUSamplerBindingType
import com.jlj.kmp.wgpu.GPUSamplerDescriptor
import com.jlj.kmp.wgpu.GPUShaderModuleDescriptor
import com.jlj.kmp.wgpu.GPUShaderStage
import com.jlj.kmp.wgpu.GPUStoreOp
import com.jlj.kmp.wgpu.GPUTextureBindingLayout
import com.jlj.kmp.wgpu.GPUTextureDescriptor
import com.jlj.kmp.wgpu.GPUTextureSampleType
import com.jlj.kmp.wgpu.GPUTextureUsage
import com.jlj.kmp.wgpu.GPUTextureView
import com.jlj.kmp.wgpu.GPUTextureViewDimension
import com.jlj.kmp.wgpu.GPUTexelCopyBufferLayout
import com.jlj.kmp.wgpu.GPUTexelCopyTextureInfo
import com.jlj.kmp.wgpu.GPUVertexAttribute
import com.jlj.kmp.wgpu.GPUVertexBufferLayout
import com.jlj.kmp.wgpu.GPUVertexFormat
import com.jlj.kmp.wgpu.GPUVertexState
import com.jlj.kmp.wgpu.GPUExtent3D
import com.jlj.kmp.wgpu.GPUFilterMode
import com.jlj.kmp.wgpu.GPUTextureFormat
import com.jlj.kmp.wgpu.GPUBuffer
import com.jlj.kmp.wgpu.GPUTexture
import com.jlj.kmp.wgpu.GPUDevice
import com.jlj.kmp.wgpu.GPUCanvasContext
import com.jlj.kmp.wgpu.GpuException
import com.jlj.kmp.wgpu.resizeCanvas

/**
 * Mesh-present sugar over the 0.9 IDL runtime (independent from [FullscreenPass]).
 * Platform factories keep the historical names: `ModelPass.create(surface/metalLayer/nativeWindow/canvas, w, h)`.
 */
class ModelPass internal constructor(private val core: ModelPassCore) {
    val handle: Long get() = core.handle
    fun resize(width: Int, height: Int) = core.resize(width, height)
    fun setMeshes(verts: FloatArray, indices: IntArray): Boolean = core.setMeshes(verts, indices)
    fun setFrame(mvp: FloatArray, color: FloatArray, lit: Boolean, lightDir: FloatArray) =
        core.setFrame(mvp, color, lit, lightDir)
    fun setMaterial(metallic: Float, roughness: Float) = core.setMaterial(metallic, roughness)
    fun setEye(eye: FloatArray) = core.setEye(eye)
    fun setLights(dirs: FloatArray, colors: FloatArray, intensities: FloatArray) =
        core.setLights(dirs, colors, intensities)
    fun setBaseColorRgba(rgba: ByteArray, width: Int, height: Int): Boolean =
        core.setBaseColorRgba(rgba, width, height)
    fun clearBaseColor() = core.clearBaseColor()
    fun setPlaying(playing: Boolean) = core.setPlaying(playing)
    fun tick(dtSecs: Float): Boolean = core.tick(dtSecs)
    fun backendId(): String = core.backendId()
    fun lastErrorCode(): String = core.lastErrorCode()
    fun lastErrorMessage(): String = core.lastErrorMessage()
    fun drainErrors(): List<Pair<String, String>> = core.drainErrors()
    fun destroy() = core.destroy()

    companion object
}

private const val UNIFORM_BYTES = 368
private const val MAX_LIGHTS = 8

internal class ModelPassCore(
    private val context: GPUCanvasContext,
    private val device: GPUDevice,
    private val format: GPUTextureFormat,
) {
    val handle: Long get() = context.handle
    private var width: Int = context.width
    private var height: Int = context.height
    private var depthTex: GPUTexture = createDepthTexture(width.coerceAtLeast(1), height.coerceAtLeast(1))
    private var depthView: GPUTextureView = depthTex.createView()

    private val uniformBuf: GPUBuffer = device.createBuffer(
        GPUBufferDescriptor(size = UNIFORM_BYTES.toLong(), usage = GPUBufferUsage.UNIFORM or GPUBufferUsage.COPY_DST),
    )
    private val sampler = device.createSampler(
        GPUSamplerDescriptor(magFilter = GPUFilterMode.LINEAR, minFilter = GPUFilterMode.LINEAR),
    )
    private var whiteTex: GPUTexture = createWhiteTexture()
    private val whiteView: GPUTextureView = whiteTex.createView()
    private var baseTex: GPUTexture? = null
    private var baseView: GPUTextureView = whiteView

    private val bindGroupLayout = device.createBindGroupLayout(
        GPUBindGroupLayoutDescriptor(
            entries = listOf(
                GPUBindGroupLayoutEntry(
                    binding = 0,
                    visibility = GPUShaderStage.VERTEX or GPUShaderStage.FRAGMENT,
                    buffer = GPUBufferBindingLayout(type = GPUBufferBindingType.UNIFORM),
                ),
                GPUBindGroupLayoutEntry(
                    binding = 1,
                    visibility = GPUShaderStage.FRAGMENT,
                    texture = GPUTextureBindingLayout(
                        sampleType = GPUTextureSampleType.FLOAT,
                        viewDimension = GPUTextureViewDimension.D2D,
                        multisampled = false,
                    ),
                ),
                GPUBindGroupLayoutEntry(
                    binding = 2,
                    visibility = GPUShaderStage.FRAGMENT,
                    sampler = GPUSamplerBindingLayout(type = GPUSamplerBindingType.FILTERING),
                ),
            ),
        ),
    )
    private val pipeLayout = device.createPipelineLayout(
        GPUPipelineLayoutDescriptor(bindGroupLayouts = listOf(bindGroupLayout)),
    )
    private var bindGroup = makeBindGroup(baseView)

    private val modelModule = device.createShaderModule(GPUShaderModuleDescriptor(code = MODEL_PASS_WGSL))
    private val pipeline = device.createRenderPipeline(
        GPURenderPipelineDescriptor(
            label = "kmp-model-pipeline",
            layout = pipeLayout,
            vertex = GPUVertexState(
                module = modelModule,
                entryPoint = "vs_main",
                buffers = listOf(
                    GPUVertexBufferLayout(
                        arrayStride = 32,
                        attributes = listOf(
                            GPUVertexAttribute(format = GPUVertexFormat.FLOAT32X3, offset = 0, shaderLocation = 0),
                            GPUVertexAttribute(format = GPUVertexFormat.FLOAT32X3, offset = 12, shaderLocation = 1),
                            GPUVertexAttribute(format = GPUVertexFormat.FLOAT32X2, offset = 24, shaderLocation = 2),
                        ),
                    ),
                ),
            ),
            primitive = GPUPrimitiveState(cullMode = GPUCullMode.BACK),
            depthStencil = GPUDepthStencilState(
                format = GPUTextureFormat.DEPTH24PLUS,
                depthWriteEnabled = true,
                depthCompare = GPUCompareFunction.LESS_EQUAL,
            ),
            multisample = com.jlj.kmp.wgpu.GPUMultisampleState(),
            fragment = GPUFragmentState(
                module = modelModule,
                entryPoint = "fs_main",
                targets = listOf(GPUColorTargetState(format = format)),
            ),
        ),
    )

    private var vertexBuf: GPUBuffer? = null
    private var indexBuf: GPUBuffer? = null
    private var indexCount: Int = 0

    private val mvp = FloatArray(16).also { it[0] = 1f; it[5] = 1f; it[10] = 1f; it[15] = 1f }
    private val color = floatArrayOf(0.85f, 0.55f, 0.25f, 1.0f)
    private val eyePos = floatArrayOf(0.0f, 0.0f, 3.0f, 0.0f)
    private val mrLitCount = floatArrayOf(0.0f, 1.0f, 0.0f, 0.0f)
    private val lightDirs = FloatArray(MAX_LIGHTS * 4)
    private val lightCols = FloatArray(MAX_LIGHTS * 4) { 1.0f }

    private var playing = true
    private var destroyed = false
    private val errors = ArrayList<Pair<String, String>>()
    private var lastCode = ""
    private var lastMsg = ""

    private fun createDepthTexture(w: Int, h: Int): GPUTexture = device.createTexture(
        GPUTextureDescriptor(
            label = "kmp-model-depth",
            size = GPUExtent3D(w, h, 1),
            format = GPUTextureFormat.DEPTH24PLUS,
            usage = GPUTextureUsage.RENDER_ATTACHMENT,
        ),
    )

    private fun createWhiteTexture(): GPUTexture {
        val tex = device.createTexture(
            GPUTextureDescriptor(
                label = "kmp-model-white",
                size = GPUExtent3D(1, 1, 1),
                format = GPUTextureFormat.RGBA8UNORM,
                usage = GPUTextureUsage.TEXTURE_BINDING or GPUTextureUsage.COPY_DST,
            ),
        )
        device.queue.writeTexture(
            GPUTexelCopyTextureInfo(texture = tex),
            byteArrayOf(255.toByte(), 255.toByte(), 255.toByte(), 255.toByte()),
            GPUTexelCopyBufferLayout(offset = 0, bytesPerRow = 4, rowsPerImage = 1),
            GPUExtent3D(1, 1, 1),
        )
        return tex
    }

    private fun makeBindGroup(view: GPUTextureView) = device.createBindGroup(
        GPUBindGroupDescriptor(
            label = "kmp-model-bg",
            layout = bindGroupLayout,
            entries = listOf(
                GPUBindGroupEntry(binding = 0, resource = GPUBufferBinding(uniformBuf)),
                GPUBindGroupEntry(binding = 1, resource = view),
                GPUBindGroupEntry(binding = 2, resource = sampler),
            ),
        ),
    )

    fun resize(width: Int, height: Int) {
        val w = width.coerceAtLeast(1)
        val h = height.coerceAtLeast(1)
        if (w == this.width && h == this.height) return
        this.width = w
        this.height = h
        try {
            context.resizeCanvas(w, h)
            context.configure(
                GPUCanvasConfigurationLite.config(device, format),
            )
            depthTex.destroy()
            depthTex = createDepthTexture(w, h)
            depthView = depthTex.createView()
        } catch (t: Throwable) {
            recordError("E_SURFACE", t.message ?: t.toString())
        }
    }

    fun setMeshes(verts: FloatArray, indices: IntArray): Boolean {
        if (verts.isEmpty() || indices.isEmpty()) {
            runCatching { vertexBuf?.destroy() }
            runCatching { indexBuf?.destroy() }
            vertexBuf = null
            indexBuf = null
            indexCount = 0
            return true
        }
        if (verts.size % 8 != 0) {
            recordError("E_MESH", "setMeshes: verts 必须是 pos3+nrm3+uv2 交错（数量为 8 的倍数）")
            return false
        }
        return try {
            val vb = device.createBuffer(
                GPUBufferDescriptor(size = verts.size.toLong() * 4, usage = GPUBufferUsage.VERTEX or GPUBufferUsage.COPY_DST),
            )
            device.queue.writeBuffer(vb, 0, floatBytes(verts))
            val ib = device.createBuffer(
                GPUBufferDescriptor(size = indices.size.toLong() * 4, usage = GPUBufferUsage.INDEX or GPUBufferUsage.COPY_DST),
            )
            device.queue.writeBuffer(ib, 0, intBytes(indices))
            runCatching { vertexBuf?.destroy() }
            runCatching { indexBuf?.destroy() }
            vertexBuf = vb
            indexBuf = ib
            indexCount = indices.size
            true
        } catch (t: Throwable) {
            recordError("E_MESH", t.message ?: t.toString())
            false
        }
    }

    fun setFrame(mvp: FloatArray, color: FloatArray, lit: Boolean, lightDir: FloatArray) {
        if (mvp.size >= 16) for (i in 0 until 16) this.mvp[i] = mvp[i]
        if (color.size >= 4) for (i in 0 until 4) this.color[i] = color[i]
        mrLitCount[2] = if (lit) 1f else 0f
        mrLitCount[3] = if (lit) 1f else 0f
        if (lightDir.size >= 3) {
            lightDirs[0] = lightDir[0]; lightDirs[1] = lightDir[1]; lightDirs[2] = lightDir[2]
        }
        lightDirs[3] = 0f
        lightCols[0] = 1f; lightCols[1] = 1f; lightCols[2] = 1f; lightCols[3] = 1f
    }

    fun setMaterial(metallic: Float, roughness: Float) {
        mrLitCount[0] = metallic.coerceIn(0f, 1f)
        mrLitCount[1] = roughness.coerceIn(0f, 1f)
    }

    fun setEye(eye: FloatArray) {
        if (eye.size >= 3) {
            eyePos[0] = eye[0]; eyePos[1] = eye[1]; eyePos[2] = eye[2]
        }
    }

    fun setLights(dirs: FloatArray, colors: FloatArray, intensities: FloatArray) {
        val n = minOf(dirs.size / 3, colors.size / 3, intensities.size, MAX_LIGHTS)
        mrLitCount[2] = if (n > 0) 1f else 0f
        mrLitCount[3] = n.toFloat()
        for (i in 0 until MAX_LIGHTS) {
            if (i < n) {
                lightDirs[i * 4] = dirs[i * 3]
                lightDirs[i * 4 + 1] = dirs[i * 3 + 1]
                lightDirs[i * 4 + 2] = dirs[i * 3 + 2]
                lightDirs[i * 4 + 3] = 0f
                lightCols[i * 4] = colors[i * 3]
                lightCols[i * 4 + 1] = colors[i * 3 + 1]
                lightCols[i * 4 + 2] = colors[i * 3 + 2]
                lightCols[i * 4 + 3] = intensities[i].coerceAtLeast(0f)
            } else {
                for (k in 0 until 4) {
                    lightDirs[i * 4 + k] = 0f
                    lightCols[i * 4 + k] = if (k == 3) 0f else 1f
                }
            }
        }
    }

    fun setBaseColorRgba(rgba: ByteArray, width: Int, height: Int): Boolean {
        if (width <= 0 || height <= 0) {
            recordError("E_TEXTURE", "setBaseColorRgba: 宽高必须 > 0")
            return false
        }
        val expected = width * height * 4
        if (rgba.size < expected) {
            recordError("E_TEXTURE", "setBaseColorRgba: rgba 长度不足（需要 $expected，实际 ${rgba.size}）")
            return false
        }
        return try {
            val tex = device.createTexture(
                GPUTextureDescriptor(
                    label = "kmp-model-base",
                    size = GPUExtent3D(width, height, 1),
                    format = GPUTextureFormat.RGBA8UNORM,
                    usage = GPUTextureUsage.TEXTURE_BINDING or GPUTextureUsage.COPY_DST,
                ),
            )
            device.queue.writeTexture(
                GPUTexelCopyTextureInfo(texture = tex),
                rgba.copyOfRange(0, expected),
                GPUTexelCopyBufferLayout(offset = 0, bytesPerRow = width * 4, rowsPerImage = height),
                GPUExtent3D(width, height, 1),
            )
            val view = tex.createView()
            runCatching { baseTex?.destroy() }
            baseTex = tex
            baseView = view
            bindGroup = makeBindGroup(view)
            eyePos[3] = 1f
            true
        } catch (t: Throwable) {
            recordError("E_TEXTURE", t.message ?: t.toString())
            false
        }
    }

    fun clearBaseColor() {
        baseView = whiteView
        bindGroup = makeBindGroup(baseView)
        runCatching { baseTex?.destroy() }
        baseTex = null
        eyePos[3] = 0f
    }

    fun setPlaying(playing: Boolean) {
        this.playing = playing
    }

    fun backendId(): String = device.backendLabel()

    fun lastErrorCode(): String = lastCode

    fun lastErrorMessage(): String = lastMsg

    fun drainErrors(): List<Pair<String, String>> {
        val out = errors.toList()
        errors.clear()
        return out
    }

    fun tick(dtSecs: Float): Boolean {
        if (!playing || destroyed) return true
        return try {
            device.queue.writeBuffer(uniformBuf, 0, packFrame())
            val frameTex = context.getCurrentTexture()
            val view = frameTex.createView()
            val encoder = device.createCommandEncoder()
            val pass = encoder.beginRenderPass(
                GPURenderPassDescriptor(
                    label = "kmp-model-pass",
                    colorAttachments = listOf(
                        GPURenderPassColorAttachment(
                            view = view,
                            clearValue = GPUColor(0.02, 0.08, 0.18, 1.0),
                            loadOp = GPULoadOp.CLEAR,
                            storeOp = GPUStoreOp.STORE,
                        ),
                    ),
                    depthStencilAttachment = GPURenderPassDepthStencilAttachment(
                        view = depthView,
                        depthClearValue = 1.0f,
                        depthLoadOp = GPULoadOp.CLEAR,
                        depthStoreOp = GPUStoreOp.STORE,
                    ),
                ),
            )
            val vb = vertexBuf
            val ib = indexBuf
            if (vb != null && ib != null && indexCount > 0) {
                pass.setPipeline(pipeline)
                pass.setBindGroup(0, bindGroup)
                pass.setVertexBuffer(0, vb)
                pass.setIndexBuffer(ib, GPUIndexFormat.UINT32)
                pass.drawIndexed(indexCount)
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

    fun destroy() {
        if (destroyed) return
        destroyed = true
        runCatching { vertexBuf?.destroy() }
        runCatching { indexBuf?.destroy() }
        runCatching { depthTex.destroy() }
        runCatching { whiteTex.destroy() }
        runCatching { baseTex?.destroy() }
        runCatching { context.unconfigure() }
        runCatching { device.destroy() }
    }

    private fun packFrame(): ByteArray {
        val out = FloatArray(92)
        mvp.copyInto(out, 0)
        color.copyInto(out, 16)
        eyePos.copyInto(out, 20)
        mrLitCount.copyInto(out, 24)
        lightDirs.copyInto(out, 28)
        lightCols.copyInto(out, 60)
        return floatBytes(out)
    }

    private fun recordError(code: String, message: String) {
        lastCode = code
        lastMsg = message
        errors.add(code to message)
    }
}

private object GPUCanvasConfigurationLite {
    fun config(device: GPUDevice, format: GPUTextureFormat) = com.jlj.kmp.wgpu.GPUCanvasConfiguration(
        device = device,
        format = format,
        usage = GPUTextureUsage.RENDER_ATTACHMENT,
        alphaMode = com.jlj.kmp.wgpu.GPUCanvasAlphaMode.OPAQUE,
    )
}

/** WGSL for [ModelPass]: interleaved pos/normal/uv + frame uniforms + baseColor texture + GGX lighting. */
internal const val MODEL_PASS_WGSL: String = """
struct Uniforms {
  mvp: mat4x4<f32>,
  color: vec4<f32>,
  eye_pos: vec4<f32>,
  mr_lit_count: vec4<f32>,
  light_dirs: array<vec4<f32>, 8>,
  light_cols: array<vec4<f32>, 8>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var base_tex: texture_2d<f32>;
@group(0) @binding(2) var base_samp: sampler;

struct VsIn {
  @location(0) pos: vec3<f32>,
  @location(1) nrm: vec3<f32>,
  @location(2) uv: vec2<f32>,
};
struct VsOut {
  @builtin(position) clip: vec4<f32>,
  @location(0) nrm: vec3<f32>,
  @location(1) pos: vec3<f32>,
  @location(2) uv: vec2<f32>,
};

@vertex
fn vs_main(v: VsIn) -> VsOut {
  var o: VsOut;
  o.clip = u.mvp * vec4<f32>(v.pos, 1.0);
  o.nrm = v.nrm;
  o.pos = v.pos;
  o.uv = v.uv;
  return o;
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
  return f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - cos_theta, 5.0);
}
fn distribution_ggx(n: vec3<f32>, h: vec3<f32>, roughness: f32) -> f32 {
  let a = roughness * roughness;
  let a2 = a * a;
  let nh = max(dot(n, h), 0.0);
  let nh2 = nh * nh;
  let denom = (nh2 * (a2 - 1.0) + 1.0);
  return a2 / (3.14159265 * denom * denom);
}
fn geometry_schlick_ggx(nv: f32, roughness: f32) -> f32 {
  let r = roughness + 1.0;
  let k = (r * r) / 8.0;
  return nv / (nv * (1.0 - k) + k);
}
fn geometry_smith(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, roughness: f32) -> f32 {
  let ndotv = max(dot(n, v), 0.0);
  let ndotl = max(dot(n, l), 0.0);
  return geometry_schlick_ggx(ndotv, roughness) * geometry_schlick_ggx(ndotl, roughness);
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  var base = u.color;
  if (u.eye_pos.w > 0.5) {
    base = textureSample(base_tex, base_samp, i.uv) * u.color;
  }
  if (u.mr_lit_count.z < 0.5) {
    return base;
  }
  let n = normalize(i.nrm);
  let v = normalize(u.eye_pos.xyz - i.pos);
  let metallic = clamp(u.mr_lit_count.x, 0.0, 1.0);
  let roughness = clamp(u.mr_lit_count.y, 0.04, 1.0);
  let f0 = mix(vec3<f32>(0.04), base.rgb, metallic);
  var accum = vec3<f32>(0.0);
  let count = i32(u.mr_lit_count.w);
  for (var idx = 0; idx < 8; idx++) {
    if (idx >= count) { break; }
    let l = normalize(-u.light_dirs[idx].xyz);
    let h = normalize(v + l);
    let ndotl = max(dot(n, l), 0.0);
    let radiance = u.light_cols[idx].xyz * u.light_cols[idx].w;
    let ndf = distribution_ggx(n, h, roughness);
    let g = geometry_smith(n, v, l, roughness);
    let f = fresnel_schlick(max(dot(h, v), 0.0), f0);
    let specular = (ndf * g * f) / max(4.0 * max(dot(n, v), 0.0) * ndotl, 0.001);
    let kd = (vec3<f32>(1.0) - f) * (1.0 - metallic);
    accum += (kd * base.rgb / 3.14159265 + specular) * radiance * ndotl;
  }
  accum += base.rgb * 0.03;
  return vec4<f32>(accum, base.a);
}
"""
