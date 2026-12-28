import CRiceMathDynamics

/// The kind of an error of the C library.
public enum ErrorKind: Sendable, Equatable {
    case invalidInput
    case unstable
    case notPositiveDefinite
    case notConverged
    case nullPointer
    case panic
    case unknownError
    case badStdDev
    case badCorrelation
    case unavailable

    init(code: Int32) {
        switch rm_dynamics_error_kind(code) {
        case 1: self = .invalidInput
        case 2: self = .unstable
        case 3: self = .notPositiveDefinite
        case 4: self = .notConverged
        case 5: self = .nullPointer
        case 6: self = .panic
        case 8: self = .badStdDev
        case 9: self = .badCorrelation
        case 10: self = .unavailable
        default: self = .unknownError
        }
    }

    /// The name that the C library gives to the error kind.
    public var name: String {
        switch self {
        case .invalidInput: return text(1)
        case .unstable: return text(2)
        case .notPositiveDefinite: return text(3)
        case .notConverged: return text(4)
        case .nullPointer: return text(5)
        case .panic: return text(6)
        case .unknownError: return text(7)
        case .badStdDev: return text(8)
        case .badCorrelation: return text(9)
        case .unavailable: return text(10)
        }
    }

    private func text(_ code: Int32) -> String {
        guard let p = rm_dynamics_error_kind_name(code) else { return "unknown_error" }
        return String(cString: p)
    }
}

/// The error that a function throws when the C library rejects an input.
public struct DynamicsError: Error, Sendable, Equatable {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The name of the input that is wrong, for example `period`.
    public let field: String
    /// A short text.
    public let reason: String
    /// The zero-based place of the input in the call, or nil.
    public let position: Int?

    init(code: Int32, detail: rm_dynamics_error_detail) {
        kind = ErrorKind(code: code)
        field = cText(detail.field)
        reason = cText(detail.reason)
        let place = Int(code) / 256
        position = place > 0 ? place - 1 : nil
    }
}

private func cText<T>(_ chars: T) -> String {
    withUnsafeBytes(of: chars) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: rm_dynamics_error_detail) throws {
    if code != 0 { throw DynamicsError(code: code, detail: detail) }
}

/// A one-mass system, with `Double` values.
public struct Sdof: Sendable, Equatable {
    public var omega: Double
    public var zeta: Double
    public init(omega: Double, zeta: Double) {
        self.omega = omega
        self.zeta = zeta
    }
}

/// A one-mass system, with `Float` values.
public struct SdofFloat: Sendable, Equatable {
    public var omega: Float
    public var zeta: Float
    public init(omega: Float, zeta: Float) {
        self.omega = omega
        self.zeta = zeta
    }
}

/// A number with its standard deviation.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and its note.
///
/// A note that is not 0 does not mean an error. Read `warning`: it is nil when the note is 0.
public struct MeasuredOut: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Int32

    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }

    /// The text of the note, or nil when there is nothing to report.
    public var warning: String? {
        if note == 0 { return nil }
        guard let p = rm_dynamics_note_text(note) else { return nil }
        return String(cString: p)
    }
}

/// A one-mass system with uncertain values.
public struct UncertainSdof: Sendable, Equatable {
    public var omega: Measured
    public var zeta: Measured
    public init(omega: Measured, zeta: Measured) {
        self.omega = omega
        self.zeta = zeta
    }
}

/// The version text of the C library.
public func version() -> String {
    String(cString: rm_dynamics_version())
}
