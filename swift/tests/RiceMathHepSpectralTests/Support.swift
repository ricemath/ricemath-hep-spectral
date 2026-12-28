import Foundation
import RiceMathHepSpectral
import XCTest

let eps = Double.ulpOfOne
let epsF = Double(Float.ulpOfOne)

/// The root of the repository, found from the place of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

func readText(_ relative: String) throws -> String {
    try String(contentsOf: repoRoot.appendingPathComponent(relative), encoding: .utf8)
}

struct Row {
    let args: [String]
    let value: String
    let scale: Double
}

/// The rows of a fixture file with the given name that have no error kind.
func rows(_ file: String, _ name: String, errors: Bool = false) throws -> [[String]] {
    var out: [[String]] = []
    for line in try readText("tests/fixtures/\(file)").split(separator: "\n", omittingEmptySubsequences: true) {
        let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        if c[0] == name && (c[2].isEmpty != errors) {
            out.append(c)
        }
    }
    return out
}

func valueRows(_ name: String) throws -> [Row] {
    let found = try rows("values.tsv", name).map {
        Row(args: $0[1].split(separator: ";", omittingEmptySubsequences: false).map(String.init),
            value: $0[3], scale: Double($0[4]) ?? 1)
    }
    XCTAssertFalse(found.isEmpty, "no fixture rows for \(name)")
    return found
}

func list(_ s: String) -> [Double] {
    s.split(separator: ",").filter { !$0.isEmpty }.map { Double($0)! }
}

func triples(_ flat: [Double]) -> [[Double]] {
    stride(from: 0, to: flat.count - 2, by: 3).map { Array(flat[$0..<$0 + 3]) }
}

func narrow(_ v: [[Double]]) -> [[Float]] {
    v.map { $0.map { Float($0) } }
}

func close(_ got: [Double], _ want: [Double], _ limit: Double, _ label: String, file: StaticString = #filePath, line: UInt = #line) {
    XCTAssertEqual(got.count, want.count, "\(label): length", file: file, line: line)
    for (i, w) in want.enumerated() where i < got.count {
        XCTAssertLessThanOrEqual(abs(got[i] - w), limit, "\(label)[\(i)]: \(got[i]) vs \(w)", file: file, line: line)
    }
}

func rejected<T>(_ body: () throws -> T, file: StaticString = #filePath, line: UInt = #line) -> HepSpectralError {
    do {
        _ = try body()
    } catch let e as HepSpectralError {
        return e
    } catch {
        XCTFail("other error \(error)", file: file, line: line)
    }
    XCTFail("no error", file: file, line: line)
    return HepSpectralError(kind: .internalFault, name: "", reason: "")
}

func law(_ name: String, _ t: Double) -> Complex<Double> {
    switch name {
    case "normal": return Complex(re: exp(-0.5 * t * t), im: 0)
    case "cauchy": return Complex(re: exp(-t), im: 0)
    case "laplace": return Complex(re: 1 / (1 + t * t), im: 0)
    default:
        let d = pow(1 + t * t, 3)
        return Complex(re: (1 - 3 * t * t) / d, im: (3 * t - t * t * t) / d)
    }
}
