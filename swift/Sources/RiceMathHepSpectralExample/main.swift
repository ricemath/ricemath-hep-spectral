import RiceMathHepSpectral

// Smear a narrow peak and print the result with its standard deviation.
do {
    let density: [Double] = [0, 0, 1, 0, 0]
    let deviation: [Double] = [0, 0, 0.1, 0, 0]
    let result = try HepSpectral.smearU(density, stdDev: deviation, step: 1.0, resolution: 1.0)
    print("smear value: \(result.value.count) samples, sum \(result.value.reduce(0, +))")
    let pdf = try HepSpectral.langausPdf(0.0, parameters: [0.0, 1.0, 0.5])
    print("langaus pdf is positive: \(pdf > 0)")
    _ = try HepSpectral.langausPdf(0.0, parameters: [0.0, -1.0, 0.5])
} catch let error as HepSpectralError {
    print("error: kind \(error.kind), argument \(error.name)")
}
