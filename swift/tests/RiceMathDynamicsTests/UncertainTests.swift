import RiceMathDynamics
import XCTest

final class UncertainTests: XCTestCase {
    func testValueMatchesThePlainResultAndHasAStandardDeviation() throws {
        let plain = try zetaFromHalfPower(9.0, f2: 11.0)
        let r = try zetaFromHalfPowerUncertain(
            Measured(value: 9.0, stdDev: 0.1), f2: Measured(value: 11.0, stdDev: 0.1))
        XCTAssertEqual(r.value, plain)
        XCTAssertGreaterThan(r.stdDev, 0)
        XCTAssertNil(r.warning)
    }

    func testZeroStandardDeviationGivesZero() throws {
        let r = try zetaFromHalfPowerUncertain(
            Measured(value: 9.0, stdDev: 0), f2: Measured(value: 11.0, stdDev: 0))
        XCTAssertEqual(r.stdDev, 0)
    }

    func testBadStandardDeviationThrows() {
        XCTAssertThrowsError(try zetaFromHalfPowerUncertain(
            Measured(value: 9.0, stdDev: -1), f2: Measured(value: 11.0, stdDev: 0.1))) { error in
            XCTAssertEqual((error as? DynamicsError)?.kind, .badStdDev)
        }
    }

    func testSystemFormGivesResults() throws {
        let sys = try sdofNewUncertain(Measured(value: 20.0, stdDev: 0.2), zeta: Measured(value: 0.05, stdDev: 0.005))
        let p = try sdofPeriodUncertain(UncertainSdof(
            omega: Measured(value: sys.omega.value, stdDev: sys.omega.stdDev),
            zeta: Measured(value: sys.zeta.value, stdDev: sys.zeta.stdDev)))
        XCTAssertEqual(p.value, 2 * Double.pi / 20.0, accuracy: 1e-12)
    }
}
