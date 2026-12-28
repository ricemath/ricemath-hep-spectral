import Foundation
import RiceMathHepSpectral

func rounded(_ x: Double) -> Double {
    (x * 10_000).rounded() / 10_000
}

do {
    // Smear a narrow peak. The result has a standard deviation for each sample.
    let density: [Double] = [0, 0, 1, 0, 0]
    let deviation: [Double] = [0, 0, 0.1, 0, 0]
    let smeared = try HepSpectral.smearU(density, stdDev: deviation, step: 1.0, resolution: 1.0)
    print("value: \(smeared.value.map(rounded))")
    print("std dev: \(smeared.stdDev.map(rounded))")

    // One value of the Landau-Gauss density.
    let pdf = try HepSpectral.langausPdf(0.0, parameters: [0.0, 1.0, 0.5])
    print("langaus pdf: \(rounded(pdf))")

    // A width below zero is an error: it names the kind and the argument.
    _ = try HepSpectral.langausPdf(0.0, parameters: [0.0, -1.0, 0.5])
} catch let error as HepSpectralError {
    print("error: kind \(error.kind), argument \(error.name)")
}
