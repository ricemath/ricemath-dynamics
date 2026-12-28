import RiceMathDynamics
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try sdofFromPeriod(-1.0, zeta: 0.05)) { error in
            let e = error as? DynamicsError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "period")
            XCTAssertEqual(e?.position, 0)
            XCTAssertFalse(e?.reason.isEmpty ?? true)
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try sdofFromPeriod(Float(-1.0), zeta: Float(0.05))) { error in
            XCTAssertEqual((error as? DynamicsError)?.kind, .invalidInput)
        }
    }

    func testEmptyLoadIsInvalid() throws {
        let sys = try sdofNew(10.0, zeta: 0.05)
        XCTAssertThrowsError(try piecewiseExact(sys, dt: 0.01, p: [], initial: [0, 0])) { error in
            XCTAssertEqual((error as? DynamicsError)?.kind, .invalidInput)
        }
    }

    func testCentralDifferenceWithALargeStepIsUnstable() throws {
        let sys = try sdofNew(100.0, zeta: 0.05)
        XCTAssertThrowsError(try centralDifference(sys, dt: 0.1, p: [1, 1, 1], initial: [0, 0])) { error in
            XCTAssertEqual((error as? DynamicsError)?.kind, .unstable)
        }
    }

    func testErrorKindHasAName() {
        XCTAssertEqual(ErrorKind.invalidInput.name, "invalid_input")
        XCTAssertEqual(ErrorKind.unstable.name, "unstable")
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(version().isEmpty)
    }
}
