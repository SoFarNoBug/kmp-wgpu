package com.jlj.kmp.wgpu.samples

import com.jlj.kmp.wgpu.GPUCanvasContext
import com.jlj.kmp.wgpu.timestampPeriodNs

/** One result line of [SmokeRunner.runAll]; harness prints `WG_SMOKE <name>: <status> <detail>`. */
data class SmokeResult(val name: String, val status: String, val detail: String) {
    fun line(): String = "WG_SMOKE $name: $status $detail"
}

/**
 * Runs all capability samples (nine groups) on the current device and reports PASS/FAIL per group.
 * Used by on-device smoke harnesses and documented in `docs/ai-cookbook.md`.
 */
object SmokeRunner {
    suspend fun runAll(context: GPUCanvasContext? = null): List<SmokeResult> {
        val results = ArrayList<SmokeResult>()
        val device = try {
            createSampleDevice()
        } catch (t: Throwable) {
            results.add(SmokeResult("device", "FAIL", t.message ?: t.toString()))
            return results
        }
        runOne(results, "caps") {
            "${device.describe()};timestampPeriodNs=${device.timestampPeriodNs}"
        }
        runOne(results, "compute") {
            val out = ComputeSample.run(device)
            check(out.contentEquals(floatArrayOf(2f, 4f, 6f, 8f))) { "unexpected ${out.joinToString(",")}" }
            "doubling=${out.joinToString(",")}"
        }
        runOne(results, "clear") {
            val p = ClearSample.run(device)
            check(p.contentEquals(byteArrayOf(255.toByte(), 64, 0, 255.toByte()))) { "unexpected rgba=${p.joinToString(",")}" }
            "rgba=${p.joinToString(",")}"
        }
        runOne(results, "triangle") {
            val p = TriangleSample.run(device)
            check(p.contentEquals(byteArrayOf(0, 255.toByte(), 0, 255.toByte()))) { "unexpected rgba=${p.joinToString(",")}" }
            "rgba=${p.joinToString(",")}"
        }
        runOne(results, "blendMsaaDepth") {
            val p = BlendMsaaDepthSample.run(device)
            check(p.contentEquals(byteArrayOf(0, 255.toByte(), 0, 255.toByte()))) { "unexpected rgba=${p.joinToString(",")}" }
            "rgba=${p.joinToString(",")}"
        }
        runOne(results, "texture") {
            val p = TextureSample.run(device)
            check(p.contentEquals(byteArrayOf(255.toByte(), 255.toByte(), 255.toByte(), 255.toByte()))) {
                "unexpected rgba=${p.joinToString(",")}"
            }
            "rgba=${p.joinToString(",")}"
        }
        runOne(results, "query") {
            val samples = QuerySample.run(device)
            "occlusionSamples=$samples"
        }
        runOne(results, "renderBundle") {
            val p = RenderBundleSample.run(device)
            check(p.contentEquals(byteArrayOf(0, 255.toByte(), 0, 255.toByte()))) { "unexpected rgba=${p.joinToString(",")}" }
            "rgba=${p.joinToString(",")}"
        }
        runOne(results, "errorScope") {
            val err = ErrorScopeSample.run(device)
            check(err != null) { "popErrorScope returned null" }
            "captured=${err!!::class.simpleName}:${err.message.take(80)}"
        }
        if (context != null) {
            runOne(results, "canvasPresent") {
                val ok = CanvasPresentSample.run(device, context)
                check(ok) { "present returned false" }
                "presented ${context.width}x${context.height} after clear"
            }
        } else {
            results.add(SmokeResult("canvasPresent", "SKIP", "no canvas context provided"))
        }
        return results
    }

    private suspend fun runOne(results: MutableList<SmokeResult>, name: String, block: suspend () -> String) {
        results.add(
            try {
                val detail = block()
                SmokeResult(name, "PASS", detail)
            } catch (t: Throwable) {
                SmokeResult(name, "FAIL", "${t::class.simpleName}: ${t.message}")
            },
        )
    }

    /** True when every group is PASS or SKIP (used by harnesses to print a single summary). */
    fun allPassed(results: List<SmokeResult>): Boolean = results.none { it.status == "FAIL" }
}
