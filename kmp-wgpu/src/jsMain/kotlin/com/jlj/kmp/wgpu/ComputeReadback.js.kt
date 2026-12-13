package com.jlj.kmp.wgpu

/**
 * @CreateDate: 2026/11/16
 * @Author: jlj
 * @Description: H5 ComputeReadback 糖 → __kmpWgpu.createDevice / runF32（异步）。
 */

actual fun createComputeReadback(): ComputeReadback? = null

actual fun createComputeReadbackAsync(onDone: (Result<ComputeReadback>) -> Unit) {
    if (!WgpuRuntime.isAvailable()) {
        onDone(Result.failure(IllegalStateException(WgpuRuntime.blockedMessage())))
        return
    }
    val done: (Any?, String?) -> Unit = { session, err ->
        if (err != null || session == null) {
            onDone(Result.failure(IllegalStateException(err ?: "createComputeReadback failed")))
        } else {
            onDone(
                Result.success(
                    ComputeReadback(session) { h ->
                        JsWgpuPlatform.destroyOffscreenDevice(h)
                    },
                ),
            )
        }
    }
    try {
        js(
            """
            (function(done){
              var rt = window.__kmpWgpu;
              var create = rt && (rt.createDevice || rt.createOffscreenDevice || rt.createComputeReadback);
              if (!create) {
                done(null, 'createDevice missing on __kmpWgpu');
                return;
              }
              Promise.resolve(create.call(rt))
                .then(function(s){ done(s, null); })
                .catch(function(e){
                  done(null, (e && e.message) ? e.message : String(e));
                });
            })
            """,
        ).unsafeCast<((Any?, String?) -> Unit) -> Unit>()(done)
    } catch (t: Throwable) {
        onDone(Result.failure(t))
    }
}

actual fun ComputeReadback.computeReadback(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
): Result<FloatArray> {
    return Result.failure(
        UnsupportedOperationException("H5 computeReadback is async; use computeReadbackAsync"),
    )
}

actual fun ComputeReadback.computeReadbackAsync(
    shaderWgsl: String,
    input: FloatArray,
    workgroupCountX: Int,
    onDone: (Result<FloatArray>) -> Unit,
) {
    if (!isAlive) {
        onDone(Result.failure(IllegalStateException("ComputeReadback destroyed")))
        return
    }
    if (input.isEmpty()) {
        onDone(Result.failure(IllegalArgumentException("empty input")))
        return
    }
    val session = this.handle
    val wg = workgroupCountX.coerceAtLeast(1)
    val done: (Any?, String?) -> Unit = { out, err ->
        if (err != null || out == null) {
            onDone(Result.failure(IllegalStateException(err ?: "runF32 failed")))
        } else {
            try {
                onDone(Result.success(float32ToKotlin(out)))
            } catch (t: Throwable) {
                onDone(Result.failure(t))
            }
        }
    }
    try {
        js(
            """
            (function(session, wgsl, input, wg, done){
              if (!session || typeof session.runF32 !== 'function') {
                done(null, 'runF32 missing on offscreen session');
                return;
              }
              var arr = new Float32Array(input.length);
              for (var i = 0; i < input.length; i++) arr[i] = input[i];
              Promise.resolve(session.runF32(wgsl, arr, wg))
                .then(function(out){ done(out, null); })
                .catch(function(e){
                  done(null, (e && e.message) ? e.message : String(e));
                });
            })
            """,
        ).unsafeCast<(Any?, String, FloatArray, Int, (Any?, String?) -> Unit) -> Unit>()(
            session,
            shaderWgsl,
            input,
            wg,
            done,
        )
    } catch (t: Throwable) {
        onDone(Result.failure(t))
    }
}

private fun float32ToKotlin(arr: Any): FloatArray {
    val len = js("(function(a){ return a.length|0; })").unsafeCast<(Any) -> Int>()(arr)
    val out = FloatArray(len)
    for (i in 0 until len) {
        out[i] = js("(function(a,i){ return +a[i]; })").unsafeCast<(Any, Int) -> Double>()(arr, i).toFloat()
    }
    return out
}
