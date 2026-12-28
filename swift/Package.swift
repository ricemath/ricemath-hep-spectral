// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathHepSpectral",
    products: [
        .library(name: "RiceMathHepSpectral", targets: ["RiceMathHepSpectral"]),
        .executable(name: "RiceMathHepSpectralExample", targets: ["RiceMathHepSpectralExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathHepSpectral", path: "Sources/CRiceMathHepSpectral"),
        .target(name: "RiceMathHepSpectral", dependencies: ["CRiceMathHepSpectral"]),
        .executableTarget(
            name: "RiceMathHepSpectralExample",
            dependencies: ["RiceMathHepSpectral"]),
        .testTarget(
            name: "RiceMathHepSpectralTests",
            dependencies: ["RiceMathHepSpectral"],
            path: "tests/RiceMathHepSpectralTests"),
    ],
    swiftLanguageModes: [.v6]
)
