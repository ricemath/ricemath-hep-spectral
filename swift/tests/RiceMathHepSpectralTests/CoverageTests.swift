import XCTest

final class CoverageTests: XCTestCase {
    private func camel(_ snake: String) -> String {
        var out = ""
        var up = false
        for c in snake {
            if c == "_" {
                up = true
            } else {
                out += up ? c.uppercased() : String(c)
                up = false
            }
        }
        return out
    }

    /// Each function of the C headers has a call in the wrapper or a line in the list of reasons.
    func testEveryFunctionOfTheHeaderHasACallOrAReason() throws {
        let header = try readText("capi/include/ricemath_hep_spectral.h")
        let regex = try NSRegularExpression(pattern: "int32_t rm_hepspectral_(\\w+)\\(")
        let range = NSRange(header.startIndex..., in: header)
        let symbols = regex.matches(in: header, range: range).map { String(header[Range($0.range(at: 1), in: header)!]) }
        XCTAssertFalse(symbols.isEmpty, "no function found in the headers")

        let sources = repoRoot.appendingPathComponent("swift/Sources/RiceMathHepSpectral")
        var wrapper = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: sources.path) where file.hasSuffix(".swift") {
            wrapper += try readText("swift/Sources/RiceMathHepSpectral/\(file)")
        }
        let reasons = try readText("swift/not-in-this-package.tsv")
        var excused: Set<String> = []
        for line in reasons.split(separator: "\n") {
            let c = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(c.count, 2, "a line of not-in-this-package.tsv needs a function, a tab and a reason")
            XCTAssertFalse(c.count == 2 && c[1].isEmpty, "a reason is empty")
            if let first = c.first { excused.insert(String(first)) }
        }
        let page = try readText("swift/README.md")
        var missing: [String] = []
        for symbol in symbols {
            let hasCall = wrapper.contains("rm_hepspectral_\(symbol)(")
            if !hasCall && !excused.contains(symbol) {
                missing.append(symbol)
            }
            let base = symbol.hasSuffix("_f32") ? String(symbol.dropLast(4)) : symbol
            if !excused.contains(symbol) {
                XCTAssertTrue(page.contains("`\(camel(base))`"), "swift/README.md does not name \(camel(base))")
            }
        }
        XCTAssertEqual(missing, [], "no Swift call and no reason for \(missing)")
    }
}
