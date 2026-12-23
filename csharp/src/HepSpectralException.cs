namespace RiceMath.HepSpectral;

/// <summary>The kind of an error of the C library.</summary>
public enum HepSpectralErrorKind
{
    /// <summary>A value is not valid.</summary>
    Invalid,

    /// <summary>A length does not fit.</summary>
    Length,

    /// <summary>A result is too large.</summary>
    Overflow,

    /// <summary>A pointer is null.</summary>
    Null,

    /// <summary>An internal error.</summary>
    Internal,
}

/// <summary>Thrown when the C library rejects an input.</summary>
public sealed class HepSpectralException : Exception
{
    public HepSpectralException(HepSpectralErrorKind kind, string name, string reason)
        : base($"{kind}: {name}: {reason}")
    {
        Kind = kind;
        Name = name;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public HepSpectralErrorKind Kind { get; }

    /// <summary>The name of the argument that the library rejected.</summary>
    public string Name { get; }

    /// <summary>The reason, in plain words.</summary>
    public string Reason { get; }

    internal static HepSpectralErrorKind KindOf(int code) => code switch
    {
        1 => HepSpectralErrorKind.Invalid,
        2 => HepSpectralErrorKind.Length,
        3 => HepSpectralErrorKind.Overflow,
        4 => HepSpectralErrorKind.Null,
        _ => HepSpectralErrorKind.Internal,
    };
}
