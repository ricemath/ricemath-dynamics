package com.ricemath.dynamics.kotlin

import java.nio.file.Files
import java.nio.file.Path
import java.util.Locale
import kotlin.math.abs
import kotlin.math.ulp
import kotlin.system.exitProcess

/** Fails with an exception when the condition is false. */
private fun check(ok: Boolean, message: () -> String) {
    if (!ok) throw AssertionError(message())
}

private fun camelOf(snake: String): String {
    val p = snake.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase(Locale.ROOT) } }
}

private fun repoPath(property: String, default: String): Path = Path.of(System.getProperty(property, default))

// ---------------------------------------------------------------- coverage

private fun headerNames(): List<String> {
    val pattern = Regex("(?m)^[a-z0-9_ *]*?\\b(rm_dynamics_[a-z0-9_]+)\\(.*\\);$")
    val dir = repoPath("ricemath.include", "capi/include")
    val names = Files.list(dir).use { files ->
        files.filter { it.fileName.toString().startsWith("ricemath_dynamics") && it.toString().endsWith(".h") }
            .sorted().toList()
    }.flatMap { file -> pattern.findAll(Files.readString(file)).map { it.groupValues[1] }.toList() }
    return names.distinct()
}

private fun notInPackage(): Map<String, String> {
    val file = repoPath("ricemath.notinpackage", "kotlin/not-in-this-package.tsv")
    return Files.readAllLines(file).filter { it.isNotBlank() && !it.startsWith("#") }
        .associate { line ->
            val cells = line.split("\t")
            check(cells.size == 2 && cells[1].isNotBlank()) { "not-in-this-package.tsv: a line needs a function and a reason: $line" }
            cells[0] to cells[1]
        }
}

private fun wrapperClass(): Class<*> = Class.forName("com.ricemath.dynamics.kotlin.DynamicsKt")

private fun isNarrow(m: java.lang.reflect.Method): Boolean =
    m.parameterTypes.any { it == Float::class.javaPrimitiveType || it == FloatArray::class.java || it == SdofF32::class.java }

private fun hasWrapper(name: String): Boolean {
    val body = name.removePrefix("rm_dynamics_")
    val f32 = body.contains("_f32")
    val uncertain = body.endsWith("_u") && !f32
    val kotlinName = camelOf(body.removeSuffix("_u").removeSuffix("_f32"))
    return wrapperClass().declaredMethods.any { m ->
        m.name == kotlinName && java.lang.reflect.Modifier.isPublic(m.modifiers) && !f32 &&
            m.parameterTypes.any { it == Measured::class.java || it == MeasuredSdof::class.java } == uncertain
    } || (f32 && !body.endsWith("_u") && !body.endsWith("_propagate") && wrapperClass().declaredMethods.any {
        it.name == kotlinName && java.lang.reflect.Modifier.isPublic(it.modifiers) && isNarrow(it)
    })
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty()) { "no function found in the C headers" }
    val reasons = notInPackage()
    val missing = names.filter { !hasWrapper(it) && it !in reasons }
    check(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv for: " + missing.joinToString(", ") }
    val listed = reasons.keys.filter { it !in names }
    check(listed.isEmpty()) { "not-in-this-package.tsv names a function that the headers do not have: $listed" }
    println("coverage ok: ${names.size - reasons.size} functions have a Kotlin call, ${reasons.size} have a named reason")
}

// ---------------------------------------------------------------- replay

private fun parse(s: String): Double = when (s) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun num(s: String): Double = if (s == "-") Double.NaN else parse(s)

private fun nums(s: String): DoubleArray =
    if (s == "-" || s.isEmpty()) DoubleArray(0) else s.split(",").map { parse(it) }.toDoubleArray()

private fun DoubleArray.f(): FloatArray = FloatArray(size) { this[it].toFloat() }

private fun FloatArray.d(): DoubleArray = DoubleArray(size) { this[it].toDouble() }

private fun DoubleArray.slice(from: Int, len: Int): DoubleArray = copyOfRange(from, from + len)

private fun pair(s: Sdof) = doubleArrayOf(s.omega(), s.zeta(), sdofPeriod(s), sdofDampedOmega(s))

private fun pair(s: SdofF32) =
    doubleArrayOf(s.omega().toDouble(), s.zeta().toDouble(), sdofPeriod(s).toDouble(), sdofDampedOmega(s).toDouble())

private val used = HashSet<String>()

/** Calls the Kotlin function that the row names; the arguments follow the order of the table columns. */
@Suppress("LongMethod", "CyclomaticComplexMethod")
private fun call(fn: String, method: String, a: DoubleArray, rec: DoubleArray, wide: Boolean): DoubleArray {
    used += camelOf(fn)
    val sys = if (a.size > 1) Sdof(a[0], a[1]) else null
    val sysF = if (a.size > 1) SdofF32(a[0].toFloat(), a[1].toFloat()) else null
    return when (fn) {
        "sdof" -> {
            used += if (method == "mks") "sdofFromMassStiffness" else "sdofFromPeriod"
            if (method == "mks") {
                if (wide) pair(sdofFromMassStiffness(m = a[0], k = a[1], c = a[2]))
                else pair(sdofFromMassStiffness(m = a[0].toFloat(), k = a[1].toFloat(), c = a[2].toFloat()))
            } else {
                if (wide) pair(sdofFromPeriod(period = a[0], zeta = a[1]))
                else pair(sdofFromPeriod(period = a[0].toFloat(), zeta = a[1].toFloat()))
            }
        }
        "free_response" ->
            if (wide) freeResponse(sys!!, a[2], a[3], a[4])
            else freeResponse(sysF!!, a[2].toFloat(), a[3].toFloat(), a[4].toFloat()).d()
        "harmonic_response" ->
            if (wide) harmonicResponse(a[0], a[1]) else harmonicResponse(a[0].toFloat(), a[1].toFloat()).d()
        "resonance_peak" -> if (wide) resonancePeak(a[0]) else resonancePeak(a[0].toFloat()).d()
        "step_response" ->
            if (wide) stepResponse(sys!!, a[2]) else stepResponse(sysF!!, a[2].toFloat()).d()
        "rectangular_pulse_response" ->
            if (wide) rectangularPulseResponse(sys!!, a[2], a[3])
            else rectangularPulseResponse(sysF!!, a[2].toFloat(), a[3].toFloat()).d()
        "ramp_step_response" ->
            if (wide) rampStepResponse(sys!!, a[2], a[3])
            else rampStepResponse(sysF!!, a[2].toFloat(), a[3].toFloat()).d()
        "newmark" -> {
            val p = rec.copyOf(a[7].toInt())
            if (wide) newmark(sys!!, a[2], a[3], a[4], p, doubleArrayOf(a[5], a[6]))
            else newmark(sysF!!, a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), p.f(), floatArrayOf(a[5].toFloat(), a[6].toFloat())).d()
        }
        "central_difference", "piecewise_exact" -> {
            val p = rec.copyOf(a[5].toInt())
            val init = doubleArrayOf(a[3], a[4])
            val central = fn == "central_difference"
            if (wide) {
                if (central) centralDifference(sys!!, a[2], p, init) else piecewiseExact(sys!!, a[2], p, init)
            } else if (central) {
                centralDifference(sysF!!, a[2].toFloat(), p.f(), init.f()).d()
            } else {
                piecewiseExact(sysF!!, a[2].toFloat(), p.f(), init.f()).d()
            }
        }
        "piecewise_peak" -> {
            val p = rec.copyOf(a[3].toInt())
            doubleArrayOf(
                if (wide) piecewisePeak(sys!!, a[2], p) else piecewisePeak(sysF!!, a[2].toFloat(), p.f()).toDouble(),
            )
        }
        "response_spectrum" -> {
            val ag = rec.copyOf(a[2].toInt())
            if (wide) responseSpectrum(ag, a[0], a[1], doubleArrayOf(a[3]))
            else responseSpectrum(ag.f(), a[0].toFloat(), a[1].toFloat(), floatArrayOf(a[3].toFloat())).d()
        }
        "rayleigh_coefficients" ->
            if (wide) rayleighCoefficients(a[0], a[1], a[2], a[3])
            else rayleighCoefficients(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()).d()
        "rayleigh_ratio" -> doubleArrayOf(
            if (wide) rayleighRatio(a[0], a[1], a[2]) else rayleighRatio(a[0].toFloat(), a[1].toFloat(), a[2].toFloat()).toDouble(),
        )
        "zeta_from_decay" -> doubleArrayOf(
            if (wide) zetaFromDecay(a[0], a[1], a[2].toInt())
            else zetaFromDecay(a[0].toFloat(), a[1].toFloat(), a[2].toInt()).toDouble(),
        )
        "zeta_from_half_power" -> doubleArrayOf(
            if (wide) zetaFromHalfPower(a[0], a[1]) else zetaFromHalfPower(a[0].toFloat(), a[1].toFloat()).toDouble(),
        )
        "modes" -> {
            val n = a[0].toInt()
            val k = a.slice(1, n * n)
            val m = a.slice(1 + n * n, n * n)
            if (wide) {
                val r = modes(k, m, n)
                r.omega2() + r.phi()
            } else {
                val r = modes(k.f(), m.f(), n)
                r.omega2().d() + r.phi().d()
            }
        }
        "participation" -> {
            val n = a[0].toInt()
            val m = a.slice(1, n * n)
            val phi = a.slice(1 + n * n, n)
            val iota = a.slice(1 + n * n + n, n)
            if (wide) participation(m, n, phi, iota) else participation(m.f(), n, phi.f(), iota.f()).d()
        }
        "srss" -> doubleArrayOf(if (wide) srss(a) else srss(a.f()).toDouble())
        "cqc_correlation" -> doubleArrayOf(
            if (wide) cqcCorrelation(a[0], a[1]) else cqcCorrelation(a[0].toFloat(), a[1].toFloat()).toDouble(),
        )
        "cqc" -> {
            val nr = a[1].toInt()
            val r = a.slice(2, nr)
            val w = a.slice(2 + nr, a.size - 2 - nr)
            doubleArrayOf(if (wide) cqc(r, w, a[0]) else cqc(r.f(), w.f(), a[0].toFloat()).toDouble())
        }
        else -> throw IllegalStateException("no Kotlin call for $fn")
    }
}

private fun errorKindOf(name: String): ErrorKind? = when (name) {
    "InvalidInput" -> ErrorKind.INVALID_INPUT
    "Unstable" -> ErrorKind.UNSTABLE
    "NotPositiveDefinite" -> ErrorKind.NOT_POSITIVE_DEFINITE
    "NotConverged" -> ErrorKind.NOT_CONVERGED
    else -> null
}

private fun replayTable(dir: Path, file: String, wide: Boolean, records: Map<String, DoubleArray>): Int {
    val eps = if (wide) 1.0.ulp else 1.0f.ulp.toDouble()
    var rows = 0
    var errors = 0
    var skipped = 0
    val failures = StringBuilder()
    for (line in Files.readAllLines(dir.resolve(file))) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        val c = line.split("\t")
        val at = "${c[0]} ${c[1]} ${c[2]} index=${c[5]}"
        if (c[2].startsWith("short_")) {
            skipped++ // the Kotlin package sizes its own output buffers, so a short buffer cannot happen
            continue
        }
        val rec = if (c[4] == "-") DoubleArray(0) else records.getValue(c[4])
        val a = nums(c[3])
        rows++
        var y: DoubleArray? = null
        var caught: DynamicsException? = null
        try {
            y = call(c[0], c[1], a, rec, wide)
        } catch (e: DynamicsException) {
            caught = e
        }
        if (c[6] != "-") {
            errors++
            val want = c[6].split(":")
            val ok = caught != null && caught.kind() == errorKindOf(want[0]) && (want.size < 2 || caught.field() == want[1])
            if (!ok) failures.append("$at: want ${c[6]} got $caught\n")
            continue
        }
        val index = c[5].toInt()
        if (caught != null || y == null || index >= y.size) {
            failures.append("$at: $caught\n")
            continue
        }
        val o = num(c[7])
        val bound = num(c[9]) * eps * num(c[8])
        if (!(abs(y[index] - o) <= bound)) {
            failures.append("$at: got ${y[index]} oracle $o\n")
        } else if (c[10] != "-") {
            val x = num(c[10])
            if (!(abs(y[index] - x) <= bound + abs(x - o))) failures.append("$at: got ${y[index]} x $x\n")
        }
    }
    check(failures.isEmpty()) { "$file failed rows:\n$failures" }
    check(rows > 1000 && errors > 20) { "$file: too few rows $rows" }
    println("$file: $rows rows replayed ($errors error rows, $skipped short-buffer rows skipped)")
    return rows
}

private fun replay() {
    val dir = repoPath("ricemath.fixtures", "tests/fixtures")
    val records = HashMap<String, DoubleArray>()
    for (line in Files.readAllLines(dir.resolve("records.tsv"))) {
        val c = line.split("\t")
        if (!line.startsWith("#") && c.size == 2 && c[0] != "record") records[c[0]] = nums(c[1])
    }
    replayTable(dir, "cases.tsv", true, records)
    replayTable(dir, "cases_f32.tsv", false, records)
    val names = wrapperClass().declaredMethods.filter { java.lang.reflect.Modifier.isPublic(it.modifiers) }
        .map { it.name }.filter { !it.contains("$") }.toSortedSet()
    for (name in names.filter { it !in used }) {
        println("no replay data: $name (the reference tables have no row for this function or form)")
    }
    println("replay ok")
}

// ---------------------------------------------------------------- errors

private fun expectError(kind: ErrorKind, field: String?, what: String, block: () -> Unit) {
    try {
        block()
    } catch (e: DynamicsException) {
        check(e.kind() == kind) { "$what: kind ${e.kind()}, want $kind" }
        check(field == null || e.field() == field) { "$what: field ${e.field()}, want $field" }
        return
    }
    throw AssertionError("$what: no error")
}

private fun errors() {
    expectError(ErrorKind.INVALID_INPUT, "period", "negative period") { sdofFromPeriod(period = -1.0, zeta = 0.05) }
    expectError(ErrorKind.INVALID_INPUT, "period", "negative period, float") { sdofFromPeriod(period = -1f, zeta = 0.05f) }
    expectError(ErrorKind.INVALID_INPUT, "zeta", "negative damping") { sdofNew(omega = 1.0, zeta = -0.5) }
    expectError(ErrorKind.BAD_STD_DEV, "std_dev", "negative standard deviation") { measured(1.0, -1.0) }
    expectError(ErrorKind.INVALID_ARGUMENT, null, "wrong matrix length") {
        modes(k = DoubleArray(3), m = DoubleArray(3), n = 2)
    }
    val sys = sdofFromPeriod(period = 0.5, zeta = 0.05)
    val state = freeResponse(sys = sys, u0 = 1.0, v0 = 0.0, t = 0.0).toState()
    check(abs(state.u - 1.0) < 1e-12 && abs(state.v) < 1e-12) { "free response at t = 0 is $state" }
    val m = measured(2.0, 0.1)
    check(m.value() == 2.0 && m.stdDev() == 0.1) { "measured: $m" }
    check(measured(3.0).stdDev() == 0.0) { "measured has default standard deviation 0" }
    val u = zetaFromHalfPower(f1 = measured(0.95, 0.01), f2 = measured(1.05, 0.01))
    check(u.isAvailable && u.stdDev() > 0.0) { "uncertain result: $u" }
    println("errors ok")
}

// ---------------------------------------------------------------- page

private fun page() {
    val text = Files.readString(repoPath("ricemath.page", "kotlin/README.md"))
    check(!text.contains("<!-- package: in preparation -->")) { "the page still says that the package is in preparation" }
    val begin = text.indexOf("<!-- begin generated: function table")
    val end = text.indexOf("<!-- end generated: function table")
    check(begin in 0 until end) { "the function table markers are missing" }
    val block = text.substring(begin, end)
    val source = Files.readString(repoPath("ricemath.wrapper", "kotlin/src/main/kotlin/com/ricemath/dynamics/kotlin/Dynamics.kt"))
    val functions = Regex("(?m)^public fun (\\w+)\\(").findAll(source).map { it.groupValues[1] }.toSortedSet()
    check(functions.isNotEmpty()) { "no function found in the wrapper" }
    val missing = functions.filter { !block.contains("| `$it` |") }
    check(missing.isEmpty()) { "no line in the function table for: $missing" }
    val reasons = notInPackage().keys.filter { !text.contains(it) }
    check(reasons.isEmpty()) { "the page does not name: $reasons" }
    val example = Files.readString(repoPath("ricemath.example", "kotlin/src/test/kotlin/ReadmeExample.kt")).trimEnd()
    check(text.contains("```kotlin\n$example\n```")) { "the example of the page differs from ReadmeExample.kt" }
    check(Regex("(?m)^## Release notes\\s*$").containsMatchIn(text)) { "no Release notes section" }
    for (word in listOf("Maven Central", "Packagist", "NuGet")) {
        check(!text.contains(word)) { "the page names $word" }
    }
    println("page ok: ${functions.size} functions in the table")
}

fun main(args: Array<String>) {
    val name = args.firstOrNull() ?: ""
    when (name) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> {
            System.err.println("usage: TestMain coverage|replay|errors|page")
            exitProcess(2)
        }
    }
}
