import CRiceMathHepSpectral

/// A real number type that the package accepts: `Double` or `Float`.
public protocol HepScalar: BinaryFloatingPoint, Sendable {}
extension Double: HepScalar {}
extension Float: HepScalar {}

/// The kind of an error that the C library reports.
public enum HepSpectralErrorKind: Int32, Sendable {
    case invalid = 1
    case length = 2
    case overflow = 3
    case null = 4
    case internalFault = 5
}

/// An error of the library: its kind, the name of the argument and the reason.
public struct HepSpectralError: Error, Sendable, Equatable {
    public let kind: HepSpectralErrorKind
    public let name: String
    public let reason: String

    public init(kind: HepSpectralErrorKind, name: String, reason: String) {
        self.kind = kind
        self.name = name
        self.reason = reason
    }

    init(code: Int32, detail: Detail) {
        let nameLength = min(detail.name_len, 64)
        let reasonLength = min(detail.reason_len, 192)
        self.kind = HepSpectralErrorKind(rawValue: code) ?? .internalFault
        self.name = withUnsafeBytes(of: detail.name) { String(decoding: $0.prefix(nameLength), as: UTF8.self) }
        self.reason = withUnsafeBytes(of: detail.reason) { String(decoding: $0.prefix(reasonLength), as: UTF8.self) }
    }
}

/// The precision of a call that has no real argument.
public enum Precision: Sendable {
    case double
    case float
}

public struct Pair<T: HepScalar>: Sendable, Equatable {
    public let first: T
    public let second: T
    public init(first: T, second: T) {
        self.first = first
        self.second = second
    }
}

public struct Quad<T: HepScalar>: Sendable, Equatable {
    public let value: Pair<T>
    public let stdDev: Pair<T>
    public init(value: Pair<T>, stdDev: Pair<T>) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// Values with their standard deviations.
public struct Uncertain<T: HepScalar>: Sendable, Equatable {
    public let value: [T]
    public let stdDev: [T]
    public init(value: [T], stdDev: [T]) {
        self.value = value
        self.stdDev = stdDev
    }
}

public struct Inverted<T: HepScalar>: Sendable, Equatable {
    public let value: T
    public let error: T
    public init(value: T, error: T) {
        self.value = value
        self.error = error
    }
}

public struct Complex<T: HepScalar>: Sendable, Equatable {
    public let re: T
    public let im: T
    public init(re: T, im: T) {
        self.re = re
        self.im = im
    }
}

public struct Limits<T: HepScalar>: Sendable, Equatable {
    public let tolerance: T
    public let tMax: T
    public let maxPanels: Int
    public init(tolerance: T, tMax: T, maxPanels: Int) {
        self.tolerance = tolerance
        self.tMax = tMax
        self.maxPanels = maxPanels
    }
}

extension Limits where T == Double {
    public static var standard: Limits<Double> { Limits(tolerance: 1e-8, tMax: 1e8, maxPanels: 200_000) }
}

extension Limits where T == Float {
    public static var standard: Limits<Float> { Limits(tolerance: 1e-4, tMax: 1e4, maxPanels: 20_000) }
}

public struct OptimalFilterResult<T: HepScalar>: Sendable, Equatable {
    public let amplitudeWeights: [T]
    public let timeWeights: [T]
    public let amplitudeVariance: T
    public let timeVariance: T
}

public struct ThrustResult<T: HepScalar>: Sendable, Equatable {
    public let thrust: T
    public let axis: [T]
    public let major: T
    public let majorAxis: [T]
    public let minor: T
    public let minorAxis: [T]
}

public struct SphericityResult<T: HepScalar>: Sendable, Equatable {
    public let sphericity: T
    public let aplanarity: T
    public let eigenvalues: [T]
}

public struct LinearTensorResult<T: HepScalar>: Sendable, Equatable {
    public let c: T
    public let d: T
    public let eigenvalues: [T]
}

public struct ThrustU<T: HepScalar>: Sendable, Equatable {
    public let value: ThrustResult<T>
    public let stdDev: T
}

public struct SphericityU<T: HepScalar>: Sendable, Equatable {
    public let value: SphericityResult<T>
    public let stdDev: Pair<T>
}

public struct LinearTensorU<T: HepScalar>: Sendable, Equatable {
    public let value: LinearTensorResult<T>
    public let stdDev: Pair<T>
}

/// The functions of the library are static members of this type.
public enum HepSpectral {}

/// Memory that one call owns. It is freed when the call ends.
final class Arena {
    private var blocks: [UnsafeMutableRawPointer] = []

    func alloc<E>(_ type: E.Type, _ n: Int) -> UnsafeMutablePointer<E> {
        let count = max(n, 1)
        let bytes = count * MemoryLayout<E>.stride
        let raw = UnsafeMutableRawPointer.allocate(byteCount: bytes, alignment: MemoryLayout<E>.alignment)
        raw.initializeMemory(as: UInt8.self, repeating: 0, count: bytes)
        blocks.append(raw)
        return raw.bindMemory(to: E.self, capacity: count)
    }

    deinit {
        for block in blocks {
            block.deallocate()
        }
    }
}

func nonNegative(_ value: Int, _ name: String) throws -> Int {
    if value < 0 {
        throw HepSpectralError(kind: .invalid, name: name, reason: "must not be negative")
    }
    return value
}

func check(_ code: Int32, _ detail: Detail) throws {
    if code != 0 {
        throw HepSpectralError(code: code, detail: detail)
    }
}

func langausLength(_ v: [some HepScalar], _ name: String) throws {
    if v.count != 3 {
        throw HepSpectralError(kind: .length, name: name, reason: "needs 3 numbers: location, width and sigma")
    }
}

func part<T: HepScalar>(_ v: [T], _ from: Int) -> [T] {
    Array(v[from..<(from + 3)])
}

extension HepSpectral {
    /// Length of the scratch buffer of `compoundPoisson` for `n` terms and a single-event list of `singleLength`.
    public static func compoundPoissonScratchLen(_ n: Int, _ singleLength: Int, precision: Precision = .double) throws -> Int {
        let a = Arena()
        let r = a.alloc(Int.self, 1)
        var d = Detail()
        let size = try nonNegative(n, "n")
        let single = try nonNegative(singleLength, "length")
        switch precision {
        case .double:
            try check(rm_hepspectral_compound_poisson_scratch_len(CompoundPoissonScratchLen64(n: size, single_len: single, result: r), &d), d)
        case .float:
            try check(rm_hepspectral_compound_poisson_scratch_len_f32(CompoundPoissonScratchLen32(n: size, single_len: single, result: r), &d), d)
        }
        return r[0]
    }

    /// Length of the scratch buffer of `smearKernel` for `n` samples and a kernel of `kernelLength`.
    public static func smearKernelScratchLen(_ n: Int, _ kernelLength: Int, precision: Precision = .double) throws -> Int {
        let a = Arena()
        let r = a.alloc(Int.self, 1)
        var d = Detail()
        let size = try nonNegative(n, "n")
        let kernel = try nonNegative(kernelLength, "length")
        switch precision {
        case .double:
            try check(rm_hepspectral_smear_kernel_scratch_len(SmearKernelScratchLen64(n: size, kernel_len: kernel, result: r), &d), d)
        case .float:
            try check(rm_hepspectral_smear_kernel_scratch_len_f32(SmearKernelScratchLen32(n: size, kernel_len: kernel, result: r), &d), d)
        }
        return r[0]
    }

    /// Length of the work buffer of `eventIsotropy` for a number of particles.
    public static func eventIsotropyWorkLen(_ particles: Int, precision: Precision = .double) throws -> Int {
        let a = Arena()
        let r = a.alloc(Int.self, 1)
        var d = Detail()
        let size = try nonNegative(particles, "particles")
        switch precision {
        case .double:
            try check(rm_hepspectral_event_isotropy_work_len(IsoLen64(particles: size, result: r), &d), d)
        case .float:
            try check(rm_hepspectral_event_isotropy_work_len_f32(IsoLen32(particles: size, result: r), &d), d)
        }
        return r[0]
    }
}
