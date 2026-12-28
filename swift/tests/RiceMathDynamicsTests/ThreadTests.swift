import RiceMathDynamics
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsGetTheSameResult() async throws {
        let sys = try sdofFromPeriod(0.5, zeta: 0.05)
        let expected = try freeResponse(sys, u0: 1.0, v0: 0.0, t: 0.25)
        let results = await withTaskGroup(of: [Double].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var last: [Double] = []
                    for _ in 0..<2000 {
                        last = (try? freeResponse(sys, u0: 1.0, v0: 0.0, t: 0.25)) ?? []
                    }
                    return last
                }
            }
            var all: [[Double]] = []
            for await r in group { all.append(r) }
            return all
        }
        XCTAssertEqual(results.count, 4)
        for r in results { XCTAssertEqual(r, expected) }
    }
}
