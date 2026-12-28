import Foundation
import RiceMathDynamics
import XCTest

private func parse(_ s: String) -> Double {
    Double(s) ?? .nan
}

private func num(_ s: String) -> Double {
    s == "-" ? .nan : parse(s)
}

private func nums(_ s: String) -> [Double] {
    s == "-" || s.isEmpty ? [] : s.split(separator: ",").map { parse(String($0)) }
}

private func slice(_ a: [Double], _ from: Int, _ len: Int) -> [Double] {
    Array(a[from..<(from + len)])
}

private func fl(_ a: [Double]) -> [Float] { a.map { Float($0) } }
private func db(_ a: [Float]) -> [Double] { a.map { Double($0) } }

private func pair(_ s: Sdof) throws -> [Double] {
    [s.omega, s.zeta, try sdofPeriod(s), try sdofDampedOmega(s)]
}

private func pair(_ s: SdofFloat) throws -> [Double] {
    [Double(s.omega), Double(s.zeta), Double(try sdofPeriod(s)), Double(try sdofDampedOmega(s))]
}

/// Calls the Swift function that the row names; the arguments follow the columns of the table.
private func callWide(_ fn: String, _ method: String, _ a: [Double], _ rec: [Double]) throws -> [Double] {
    let sys = a.count > 1 ? Sdof(omega: a[0], zeta: a[1]) : Sdof(omega: 1, zeta: 0)
    switch fn {
    case "sdof":
        return method == "mks" ? try pair(sdofFromMassStiffness(a[0], k: a[1], c: a[2]))
            : try pair(sdofFromPeriod(a[0], zeta: a[1]))
    case "free_response": return try freeResponse(sys, u0: a[2], v0: a[3], t: a[4])
    case "harmonic_response": return try harmonicResponse(a[0], r: a[1])
    case "resonance_peak": return try resonancePeak(a[0])
    case "step_response": return try stepResponse(sys, t: a[2])
    case "rectangular_pulse_response": return try rectangularPulseResponse(sys, td: a[2], t: a[3])
    case "ramp_step_response": return try rampStepResponse(sys, tr: a[2], t: a[3])
    case "newmark":
        return try newmark(sys, gamma: a[2], beta: a[3], dt: a[4], p: Array(rec[0..<Int(a[7])]), initial: [a[5], a[6]])
    case "central_difference":
        return try centralDifference(sys, dt: a[2], p: Array(rec[0..<Int(a[5])]), initial: [a[3], a[4]])
    case "piecewise_exact":
        return try piecewiseExact(sys, dt: a[2], p: Array(rec[0..<Int(a[5])]), initial: [a[3], a[4]])
    case "piecewise_peak": return [try piecewisePeak(sys, dt: a[2], p: Array(rec[0..<Int(a[3])]))]
    case "response_spectrum":
        return try responseSpectrum(Array(rec[0..<Int(a[2])]), dt: a[0], zeta: a[1], periods: [a[3]])
    case "rayleigh_coefficients": return try rayleighCoefficients(a[0], omegaJ: a[1], zetaI: a[2], zetaJ: a[3])
    case "rayleigh_ratio": return [try rayleighRatio(a[0], a1: a[1], omega: a[2])]
    case "zeta_from_decay": return [try zetaFromDecay(a[0], uLast: a[1], cycles: UInt32(a[2]))]
    case "zeta_from_half_power": return [try zetaFromHalfPower(a[0], f2: a[1])]
    case "modes":
        let n = Int(a[0])
        let r = try modes(slice(a, 1, n * n), m: slice(a, 1 + n * n, n * n), n: n)
        return r.omega2 + r.phi
    case "participation":
        let n = Int(a[0])
        return try participation(slice(a, 1, n * n), n: n, phi: slice(a, 1 + n * n, n), iota: slice(a, 1 + n * n + n, n))
    case "srss": return [try srss(a)]
    case "cqc_correlation": return [try cqcCorrelation(a[0], zeta: a[1])]
    case "cqc":
        let nr = Int(a[1])
        return [try cqc(slice(a, 2, nr), omega: slice(a, 2 + nr, a.count - 2 - nr), zeta: a[0])]
    default: throw NSError(domain: "replay", code: 1, userInfo: [NSLocalizedDescriptionKey: "no Swift call for \(fn)"])
    }
}

private func callNarrow(_ fn: String, _ method: String, _ a: [Double], _ rec: [Double]) throws -> [Double] {
    let sys = a.count > 1 ? SdofFloat(omega: Float(a[0]), zeta: Float(a[1])) : SdofFloat(omega: 1, zeta: 0)
    let f = { (i: Int) in Float(a[i]) }
    switch fn {
    case "sdof":
        return method == "mks" ? try pair(sdofFromMassStiffness(f(0), k: f(1), c: f(2)))
            : try pair(sdofFromPeriod(f(0), zeta: f(1)))
    case "free_response": return db(try freeResponse(sys, u0: f(2), v0: f(3), t: f(4)))
    case "harmonic_response": return db(try harmonicResponse(f(0), r: f(1)))
    case "resonance_peak": return db(try resonancePeak(f(0)))
    case "step_response": return db(try stepResponse(sys, t: f(2)))
    case "rectangular_pulse_response": return db(try rectangularPulseResponse(sys, td: f(2), t: f(3)))
    case "ramp_step_response": return db(try rampStepResponse(sys, tr: f(2), t: f(3)))
    case "newmark":
        return db(try newmark(sys, gamma: f(2), beta: f(3), dt: f(4), p: fl(Array(rec[0..<Int(a[7])])), initial: [f(5), f(6)]))
    case "central_difference":
        return db(try centralDifference(sys, dt: f(2), p: fl(Array(rec[0..<Int(a[5])])), initial: [f(3), f(4)]))
    case "piecewise_exact":
        return db(try piecewiseExact(sys, dt: f(2), p: fl(Array(rec[0..<Int(a[5])])), initial: [f(3), f(4)]))
    case "piecewise_peak": return [Double(try piecewisePeak(sys, dt: f(2), p: fl(Array(rec[0..<Int(a[3])]))))]
    case "response_spectrum":
        return db(try responseSpectrum(fl(Array(rec[0..<Int(a[2])])), dt: f(0), zeta: f(1), periods: [f(3)]))
    case "rayleigh_coefficients": return db(try rayleighCoefficients(f(0), omegaJ: f(1), zetaI: f(2), zetaJ: f(3)))
    case "rayleigh_ratio": return [Double(try rayleighRatio(f(0), a1: f(1), omega: f(2)))]
    case "zeta_from_decay": return [Double(try zetaFromDecay(f(0), uLast: f(1), cycles: UInt32(a[2])))]
    case "zeta_from_half_power": return [Double(try zetaFromHalfPower(f(0), f2: f(1)))]
    case "modes":
        let n = Int(a[0])
        let r = try modes(fl(slice(a, 1, n * n)), m: fl(slice(a, 1 + n * n, n * n)), n: n)
        return db(r.omega2) + db(r.phi)
    case "participation":
        let n = Int(a[0])
        return db(try participation(fl(slice(a, 1, n * n)), n: n, phi: fl(slice(a, 1 + n * n, n)),
                                    iota: fl(slice(a, 1 + n * n + n, n))))
    case "srss": return [Double(try srss(fl(a)))]
    case "cqc_correlation": return [Double(try cqcCorrelation(f(0), zeta: f(1)))]
    case "cqc":
        let nr = Int(a[1])
        return [Double(try cqc(fl(slice(a, 2, nr)), omega: fl(slice(a, 2 + nr, a.count - 2 - nr)), zeta: f(0)))]
    default: throw NSError(domain: "replay", code: 1, userInfo: [NSLocalizedDescriptionKey: "no Swift call for \(fn)"])
    }
}

private func kindOf(_ name: String) -> ErrorKind? {
    switch name {
    case "InvalidInput": return .invalidInput
    case "Unstable": return .unstable
    case "NotPositiveDefinite": return .notPositiveDefinite
    case "NotConverged": return .notConverged
    default: return nil
    }
}

final class ReplayTests: XCTestCase {
    private func records() throws -> [String: [Double]] {
        var out: [String: [Double]] = [:]
        for line in try readText("tests/fixtures/records.tsv").split(separator: "\n") where !line.hasPrefix("#") {
            let c = line.split(separator: "\t", omittingEmptySubsequences: false)
            if c.count == 2 && c[0] != "record" { out[String(c[0])] = nums(String(c[1])) }
        }
        return out
    }

    /// Replays one table; returns the names of the functions that the table has.
    private func run(_ file: String, wide: Bool) throws -> Set<String> {
        let recs = try records()
        let eps = wide ? Double.ulpOfOne : Double(Float.ulpOfOne)
        var rows = 0, errors = 0, skipped = 0
        var failures: [String] = []
        var functions = Set<String>()
        for line in try readText("tests/fixtures/" + file).split(separator: "\n", omittingEmptySubsequences: true) {
            if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            let at = "\(c[0]) \(c[1]) \(c[2]) index=\(c[5])"
            functions.insert(c[0])
            if c[2].hasPrefix("short_") {
                skipped += 1  // Swift makes its own buffers, so a short buffer cannot happen
                continue
            }
            let rec = c[4] == "-" ? [] : try XCTUnwrap(recs[c[4]], "record \(c[4]) is missing")
            let a = nums(c[3])
            rows += 1
            var y: [Double] = []
            var caught: DynamicsError?
            do {
                y = wide ? try callWide(c[0], c[1], a, rec) : try callNarrow(c[0], c[1], a, rec)
            } catch let e as DynamicsError {
                caught = e
            }
            if c[6] != "-" {
                errors += 1
                let want = c[6].split(separator: ":").map(String.init)
                let ok = caught != nil && caught?.kind == kindOf(want[0]) && (want.count < 2 || caught?.field == want[1])
                if !ok { failures.append("\(at): want \(c[6]) got \(String(describing: caught))") }
                continue
            }
            let index = Int(c[5]) ?? -1
            if caught != nil || index >= y.count {
                failures.append("\(at): \(String(describing: caught))")
                continue
            }
            let o = num(c[7])
            let bound = num(c[9]) * eps * num(c[8])
            if !(abs(y[index] - o) <= bound) {
                failures.append("\(at): got \(y[index]) oracle \(o)")
            } else if c[10] != "-" {
                let x = num(c[10])
                if !(abs(y[index] - x) <= bound + abs(x - o)) { failures.append("\(at): got \(y[index]) x \(x)") }
            }
        }
        XCTAssertTrue(failures.isEmpty, "\(file) failed rows:\n" + failures.prefix(20).joined(separator: "\n"))
        XCTAssertTrue(rows > 1000 && errors > 20, "\(file): too few rows \(rows)")
        print("\(file): \(rows) rows replayed (\(errors) error rows, \(skipped) short-buffer rows skipped)")
        return functions
    }

    func testReplayDouble() throws {
        _ = try run("cases.tsv", wide: true)
    }

    func testReplayFloat() throws {
        _ = try run("cases_f32.tsv", wide: false)
    }

    func testFunctionsWithNoReplayDataAreNamed() throws {
        let known = try run("cases.tsv", wide: true)
        let skipped = try notInThisPackage()
        for name in try headerFunctions() where skipped[name] == nil && !name.hasSuffix("_f32") && !name.hasSuffix("_u") {
            let short = String(name.dropFirst("rm_dynamics_".count))
            if known.contains(short) || (short.hasPrefix("sdof_") && known.contains("sdof")) { continue }
            print("NO REPLAY DATA: \(name): the reference table has no row for it; other tests call it")
        }
    }
}
