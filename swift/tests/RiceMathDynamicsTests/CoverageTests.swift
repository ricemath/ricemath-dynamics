import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    func testEveryFunctionOfTheHeadersHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty, "no function name was found in the headers")
        let skipped = try notInThisPackage()
        var source = ""
        let folder = repoRoot().appendingPathComponent("swift/Sources/RiceMathDynamics")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        XCTAssertFalse(files.filter { $0.hasSuffix(".swift") }.isEmpty, "no wrapper file was found")
        for file in files where file.hasSuffix(".swift") {
            source += try String(contentsOf: folder.appendingPathComponent(file), encoding: .utf8)
        }
        for name in names {
            let called = source.contains(name + "(")
            let reason = skipped[name]
            XCTAssertTrue(called || reason != nil, "\(name) has no Swift call and no line in swift/not-in-this-package.tsv")
            XCTAssertFalse(called && reason != nil, "\(name) has a Swift call and a line in swift/not-in-this-package.tsv")
        }
        for name in skipped.keys {
            XCTAssertTrue(names.contains(name), "swift/not-in-this-package.tsv names \(name), which is not in the headers")
        }
    }
}
