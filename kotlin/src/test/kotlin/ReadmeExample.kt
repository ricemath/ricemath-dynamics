package com.ricemath.dynamics.kotlin.example

import com.ricemath.dynamics.kotlin.DynamicsException
import com.ricemath.dynamics.kotlin.freeResponse
import com.ricemath.dynamics.kotlin.measured
import com.ricemath.dynamics.kotlin.sdofFromPeriod
import com.ricemath.dynamics.kotlin.toState
import com.ricemath.dynamics.kotlin.zetaFromHalfPower
import java.util.Locale

fun main() {
    val tank = sdofFromPeriod(period = 0.5, zeta = 0.05)
    val state = freeResponse(sys = tank, u0 = 1.0, v0 = 0.0, t = 0.25).toState()
    println(String.format(Locale.ROOT, "omega = %.4f", tank.omega()))
    println(String.format(Locale.ROOT, "u = %.4f, v = %.4f, a = %.4f", state.u, state.v, state.a))
    val damping = zetaFromHalfPower(f1 = measured(0.95, 0.01), f2 = measured(1.05, 0.01))
    println(String.format(Locale.ROOT, "zeta = %.4f, stdDev = %.4f, warnings = %s", damping.value(), damping.stdDev(), damping.warnings()))
    try {
        sdofFromPeriod(period = -1.0, zeta = 0.05)
    } catch (e: DynamicsException) {
        println("kind = ${e.kind()}, field = ${e.field()}")
    }
}
