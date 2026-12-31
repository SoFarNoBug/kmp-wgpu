// Hand-written support for generated IDL types (TLV codec + union helper types).
// Staged with the generated file; moved into kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu/ at Phase C.

package com.jlj.kmp.wgpu.idl

/**
 * TLV binary container used between Kotlin and the native runtime.
 *
 * Tags: 0 null, 1 bool, 2 i64, 3 f64, 4 string, 5 list, 6 dict, 7 handle, 8 bytes.
 * Dict is (u32 count, then count x (rawString key, value)); list is (u32 count, values).
 * Raw strings are u32 byte-length + UTF-8 bytes (keys are raw, values carry tag 4).
 */
object IdlBinary {
    const val TAG_NULL = 0
    const val TAG_BOOL = 1
    const val TAG_INT = 2
    const val TAG_FLOAT = 3
    const val TAG_STR = 4
    const val TAG_LIST = 5
    const val TAG_DICT = 6
    const val TAG_HANDLE = 7
    const val TAG_BYTES = 8

    class Writer {
        private var buf = ByteArray(256)
        private var len = 0

        private fun ensure(extra: Int) {
            if (len + extra <= buf.size) return
            var n = buf.size * 2
            while (n < len + extra) n *= 2
            buf = buf.copyOf(n)
        }

        private fun putU8(v: Int) {
            ensure(1)
            buf[len++] = (v and 0xFF).toByte()
        }

        private fun putU32(v: Int) {
            ensure(4)
            buf[len++] = (v and 0xFF).toByte()
            buf[len++] = ((v ushr 8) and 0xFF).toByte()
            buf[len++] = ((v ushr 16) and 0xFF).toByte()
            buf[len++] = ((v ushr 24) and 0xFF).toByte()
        }

        private fun putI64(v: Long) {
            ensure(8)
            for (i in 0 until 8) {
                buf[len++] = ((v ushr (i * 8)) and 0xFF).toByte()
            }
        }

        private fun rawString(s: String) {
            val bytes = s.encodeToByteArray()
            putU32(bytes.size)
            ensure(bytes.size)
            bytes.copyInto(buf, len)
            len += bytes.size
        }

        /** dict key (raw string, no tag) */
        fun field(name: String) = rawString(name)

        fun strValue(v: String) {
            putU8(TAG_STR)
            rawString(v)
        }

        fun enumValue(idlName: String) = strValue(idlName)

        fun boolValue(v: Boolean) {
            putU8(TAG_BOOL)
            putU8(if (v) 1 else 0)
        }

        fun i64Value(v: Long) {
            putU8(TAG_INT)
            putI64(v)
        }

        fun f64Value(v: Double) {
            putU8(TAG_FLOAT)
            putI64(v.toBits())
        }

        fun handleValue(v: Long) {
            putU8(TAG_HANDLE)
            putI64(v)
        }

        fun nullValue() = putU8(TAG_NULL)

        fun bytesValue(v: ByteArray) {
            putU8(TAG_BYTES)
            putU32(v.size)
            ensure(v.size)
            v.copyInto(buf, len)
            len += v.size
        }

        fun beginDict(size: Int) {
            putU8(TAG_DICT)
            putU32(size)
        }

        fun beginList(size: Int) {
            putU8(TAG_LIST)
            putU32(size)
        }

        fun toByteArray(): ByteArray = buf.copyOf(len)
    }

    class Reader(private val data: ByteArray) {
        var pos = 0
            private set

        private fun need(n: Int) {
            if (pos + n > data.size) throw IllegalArgumentException("truncated IDL blob")
        }

        fun u8(): Int {
            need(1)
            return data[pos++].toInt() and 0xFF
        }

        fun u32(): Int {
            need(4)
            var v = 0
            for (i in 0 until 4) v = v or ((data[pos++].toInt() and 0xFF) shl (i * 8))
            return v
        }

        fun i64(): Long {
            need(8)
            var v = 0L
            for (i in 0 until 8) v = v or ((data[pos++].toLong() and 0xFF) shl (i * 8))
            return v
        }

        fun rawString(): String {
            val n = u32()
            need(n)
            val s = data.decodeToString(pos, pos + n)
            pos += n
            return s
        }

        fun bytesValue(): ByteArray {
            val n = u32()
            need(n)
            val b = data.copyOfRange(pos, pos + n)
            pos += n
            return b
        }
    }
}

/** Marker for native GPU objects that can appear in IDL dictionaries. */
interface IdlNativeHandle {
    val handle: Long
    val idlKind: String
}

/** WebGPU `(GPUTexture or GPUTextureView)` union. */
interface GPUTextureOrView : IdlNativeHandle

/** WebGPU `GPUBindingResource` union (implemented by GPUBuffer/Texture/TextureView/Sampler/ExternalTexture/GPUBufferBinding). */
interface GPUBindingResource

/** WebGPU external image source (HTMLVideoElement/VideoFrame or platform wrapper). */
interface ExternalImageSource {
    val idlToken: String
}

/** WebGPU `(sequence<double> or GPUColorDict)` union — dict form. */
class GPUColor(
    val r: Double,
    val g: Double,
    val b: Double,
    val a: Double = 1.0,
)

/** WebGPU `(sequence<GPUIntegerCoordinate> or GPUOrigin2DDict)` union — dict form. */
class GPUOrigin2D(
    val x: Int = 0,
    val y: Int = 0,
)

/** WebGPU `(sequence<GPUIntegerCoordinate> or GPUOrigin3DDict)` union — dict form. */
class GPUOrigin3D(
    val x: Int = 0,
    val y: Int = 0,
    val z: Int = 0,
)

/** WebGPU `(sequence<GPUIntegerCoordinate> or GPUExtent3DDict)` union — dict form. */
class GPUExtent3D(
    val width: Int,
    val height: Int = 1,
    val depthOrArrayLayers: Int = 1,
)

/** Host binding for the CSS HDR canvas tone mapping dictionary (opaque in core IDL). */
class CanvasToneMapping(
    val mode: String = "standard",
)

fun writeGPUColor(w: IdlBinary.Writer, v: GPUColor) {
    w.beginDict(4)
    w.field("r"); w.f64Value(v.r)
    w.field("g"); w.f64Value(v.g)
    w.field("b"); w.f64Value(v.b)
    w.field("a"); w.f64Value(v.a)
}

fun writeGPUOrigin2D(w: IdlBinary.Writer, v: GPUOrigin2D) {
    w.beginDict(2)
    w.field("x"); w.i64Value(v.x.toLong())
    w.field("y"); w.i64Value(v.y.toLong())
}

fun writeGPUOrigin3D(w: IdlBinary.Writer, v: GPUOrigin3D) {
    w.beginDict(3)
    w.field("x"); w.i64Value(v.x.toLong())
    w.field("y"); w.i64Value(v.y.toLong())
    w.field("z"); w.i64Value(v.z.toLong())
}

fun writeGPUExtent3D(w: IdlBinary.Writer, v: GPUExtent3D) {
    w.beginDict(3)
    w.field("width"); w.i64Value(v.width.toLong())
    w.field("height"); w.i64Value(v.height.toLong())
    w.field("depthOrArrayLayers"); w.i64Value(v.depthOrArrayLayers.toLong())
}

fun writeCanvasToneMapping(w: IdlBinary.Writer, v: CanvasToneMapping) {
    w.beginDict(1)
    w.field("mode"); w.strValue(v.mode)
}

fun writeExternalImageSource(w: IdlBinary.Writer, v: ExternalImageSource) {
    w.beginDict(1)
    w.field("token"); w.strValue(v.idlToken)
}

fun writeGPUTextureOrView(w: IdlBinary.Writer, v: GPUTextureOrView) {
    w.beginDict(2)
    w.field("kind"); w.strValue(v.idlKind)
    w.field("handle"); w.handleValue(v.handle)
}

fun writeGPUBindingResource(w: IdlBinary.Writer, v: GPUBindingResource) {
    when (v) {
        is GPUBufferBinding -> w.writeGPUBufferBinding(v)
        is IdlNativeHandle -> {
            w.beginDict(2)
            w.field("kind"); w.strValue(v.idlKind)
            w.field("handle"); w.handleValue(v.handle)
        }
        else -> error("unsupported GPUBindingResource ${v::class.simpleName}")
    }
}
