import Foundation

/// The root of the repository, found from the place of this file.
func repoRoot() -> URL {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}

func readText(_ relative: String) throws -> String {
    try String(contentsOf: repoRoot().appendingPathComponent(relative), encoding: .utf8)
}

/// The names of the C functions that the two headers declare, read when the test runs.
func headerFunctions() throws -> [String] {
    var names: [String] = []
    for header in ["ricemath_dynamics.h", "ricemath_dynamics_uncertain.h"] {
        let text = try readText("capi/include/" + header)
        for line in text.split(separator: "\n") where line.hasPrefix("int32_t ") || line.hasPrefix("size_t ")
            || line.hasPrefix("const char *") {
            guard let start = line.range(of: "rm_dynamics_"), let end = line.firstIndex(of: "(") else { continue }
            names.append(String(line[start.lowerBound..<end]))
        }
    }
    return names
}

/// The functions of the file swift/not-in-this-package.tsv with their reasons.
func notInThisPackage() throws -> [String: String] {
    var out: [String: String] = [:]
    for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n") {
        let parts = line.split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false)
        if parts.count == 2 { out[String(parts[0])] = String(parts[1]) }
    }
    return out
}
