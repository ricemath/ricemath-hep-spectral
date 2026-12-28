import XCTest
import RiceMathHepSpectral

final class ErrorTests: XCTestCase {
    func testErrorsNameKindArgumentAndReason() {
        let e = rejected { try HepSpectral.smear([1, 2, 3] as [Double], step: 0, resolution: 1) }
        XCTAssertEqual(e.kind, .invalid)
        XCTAssertEqual(e.name, "step")
        XCTAssertFalse(e.reason.isEmpty)
        XCTAssertEqual(rejected { try HepSpectral.langausPdf(0.0, parameters: [0, -1, 1]) }.name, "width")
        XCTAssertEqual(rejected { try HepSpectral.beamTune(turns: [1.0, 2.0]) }.name, "turns")
        XCTAssertEqual(rejected { try HepSpectral.foxWolfram([[Double]](), moments: 7) }.name, "momenta")
        XCTAssertEqual(rejected { try HepSpectral.langausPdf(0.0, parameters: [0, 1]) }.kind, .length)
        XCTAssertEqual(rejected { try HepSpectral.foxWolfram([[1.0, 2.0]], moments: 2) }.kind, .length)
        XCTAssertEqual(rejected { try HepSpectral.compoundPoissonScratchLen(-1, 2) }.kind, .invalid)
        let limits = Limits<Double>(tolerance: -1, tMax: 1, maxPanels: 10)
        XCTAssertEqual(rejected { try HepSpectral.densityAt({ _ in Complex(re: 1.0, im: 0.0) }, at: 0.0, limits: limits) }.name, "limits")
    }

    func testEventShapeInvalidInput() {
        XCTAssertEqual(rejected { try HepSpectral.eventIsotropy([[1.0, 0, 0]], ringPoints: 0) }.name, "ring_points")
        XCTAssertEqual(rejected { try HepSpectral.thrust([[1.0, 2.0]]) }.kind, .length)
        XCTAssertEqual(rejected { try HepSpectral.eventIsotropy([[Float(1), 0, 0]], ringPoints: 70000) }.name, "ring_points")
    }

    private struct Boom: Error, Equatable {}

    func testCallbackErrorStopsSolveAndIsThrownAgain() {
        do {
            _ = try HepSpectral.densityAt({ _ in throw Boom() }, at: 0.0)
            XCTFail("no error")
        } catch {
            XCTAssertEqual(error as? Boom, Boom())
        }
        do {
            _ = try HepSpectral.transverseMomentum({ _ in throw Boom() }, q: 1.0, step: 0.01, terms: 64)
            XCTFail("no error")
        } catch {
            XCTAssertEqual(error as? Boom, Boom())
        }
    }
}
