import RiceMathDynamics

do {
    let tank = try sdofFromPeriod(0.5, zeta: 0.05)
    let state = try freeResponse(tank, u0: 1.0, v0: 0.0, t: 0.25)
    print("omega = \(format(tank.omega))")
    print("u = \(format(state[0])), v = \(format(state[1])), a = \(format(state[2]))")
} catch {
    print("unexpected error: \(error)")
}

do {
    _ = try sdofFromPeriod(-1.0, zeta: 0.05)
} catch let error as DynamicsError {
    print("kind = \(error.kind), field = \(error.field)")
}

func format(_ x: Double) -> String {
    let scaled = Double(Int(x * 10000 + (x < 0 ? -0.5 : 0.5)))
    let sign = scaled < 0 ? "-" : ""
    let digits = Int(abs(scaled))
    let fraction = String(digits % 10000)
    return sign + String(digits / 10000) + "." + String(repeating: "0", count: 4 - fraction.count) + fraction
}
