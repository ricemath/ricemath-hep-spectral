import Foundation
import XCTest
import RiceMathHepSpectral

private final class Failures: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [String] = []
    func add(_ s: String) { lock.lock(); items.append(s); lock.unlock() }
    var all: [String] { lock.lock(); defer { lock.unlock() }; return items }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResults() throws {
        let density = (0..<64).map { exp(-0.01 * Double($0 - 32) * Double($0 - 32)) }
        let baseline = try HepSpectral.smear(density, step: 0.5, resolution: 1.0)
        let momenta: [[Double]] = [[1, 2, 3], [-3, 1, 2], [0, 5, -1]]
        let fw = try HepSpectral.foxWolfram(momenta, moments: 7)
        let failures = Failures()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<200 {
                do {
                    if try HepSpectral.smear(density, step: 0.5, resolution: 1.0) != baseline { failures.add("smear") }
                    if try HepSpectral.foxWolfram(momenta, moments: 7) != fw { failures.add("fox_wolfram") }
                } catch {
                    failures.add("\(error)")
                }
            }
        }
        XCTAssertEqual(failures.all, [])
    }
}
