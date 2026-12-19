package com.jlj.kmp.wgpu

actual fun wgpuHandleBits(handle: WgpuHandle): Long {
    return js("(function(h){ return Number(h); })").unsafeCast<(Any) -> Double>()(handle).toLong()
}

actual fun createDevice(requiredFeatures: Set<Feature>): Device? = null

actual fun createDeviceAsync(
    requiredFeatures: Set<Feature>,
    onDone: (Result<Device>) -> Unit,
) {
    if (!WgpuRuntime.isAvailable()) {
        onDone(Result.failure(IllegalStateException(WgpuRuntime.blockedMessage())))
        return
    }
    val mask = featureBits(requiredFeatures)
    val done: (Any?, String?) -> Unit = { session, err ->
        if (err != null || session == null) {
            onDone(Result.failure(IllegalStateException(err ?: "createDevice failed")))
        } else {
            onDone(
                Result.success(
                    wrapOffscreenDevice(session, JsWgpuPlatform),
                ),
            )
        }
    }
    try {
        js(
            """
            (function(mask, done){
              var rt = window.__kmpWgpu;
              var create = rt && (rt.createDevice || rt.createOffscreenDevice);
              if (!create) {
                done(null, 'createDevice missing on __kmpWgpu (wire OffscreenDeviceSession.create(mask))');
                return;
              }
              Promise.resolve(create.call(rt, mask))
                .then(function(s){ done(s, null); })
                .catch(function(e){
                  done(null, (e && e.message) ? e.message : String(e));
                });
            })
            """,
        ).unsafeCast<(Int, (Any?, String?) -> Unit) -> Unit>()(mask, done)
    } catch (t: Throwable) {
        onDone(Result.failure(t))
    }
}
