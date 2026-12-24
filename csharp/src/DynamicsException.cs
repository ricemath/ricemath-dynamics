namespace RiceMath.Dynamics;

using System.Text;

/// <summary>The error of a call. It never holds a status number of the C library.</summary>
public sealed class DynamicsException : Exception
{
    /// <summary>Makes an error.</summary>
    /// <param name="kind">The error kind.</param>
    /// <param name="field">The name of the input that is wrong, or an empty text.</param>
    /// <param name="position">The zero-based place of the input in the call, or -1.</param>
    /// <param name="reason">A short text.</param>
    public DynamicsException(ErrorKind kind, string field, int position, string reason)
        : base(Describe(kind, field, reason))
    {
        this.Kind = kind;
        this.Field = field;
        this.Position = position;
        this.Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the name of the input that is wrong, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the zero-based place of the input in the call, or -1.</summary>
    public int Position { get; }

    /// <summary>Gets a short text.</summary>
    public string Reason { get; }

    /// <summary>Gets the code of the C argument, or 0.</summary>
    public int ArgumentCode { get; private init; }

    /// <summary>Gets the expected size or count, when the library set it.</summary>
    public ulong? Expected { get; private init; }

    /// <summary>Gets the size or count that was found, when the library set it.</summary>
    public ulong? Found { get; private init; }

    /// <summary>Gets the index of the value that is wrong, when the library set it.</summary>
    public ulong? Index { get; private init; }

    /// <summary>Gets the expected value, when the library set it.</summary>
    public double? ExpectedValue { get; private init; }

    /// <summary>Gets the value that was found, when the library set it.</summary>
    public double? FoundValue { get; private init; }

    internal static DynamicsException FromCode(int code, in ErrorDetail d)
    {
        int rawKind = code & 255;
        int high = code >> 8;
        ErrorKind kind = rawKind is >= 1 and <= 7 ? (ErrorKind)rawKind : ErrorKind.UnknownError;
        return new DynamicsException(kind, Text(d.Field), high - 1, Text(d.Reason))
        {
            ArgumentCode = d.Code,
            Expected = (d.Set & 1) != 0 ? d.Expected : null,
            Found = (d.Set & 2) != 0 ? d.Found : null,
            Index = (d.Set & 4) != 0 ? d.Index : null,
            ExpectedValue = (d.Set & 8) != 0 ? d.ExpectedValue : null,
            FoundValue = (d.Set & 16) != 0 ? d.FoundValue : null,
        };
    }

    internal static DynamicsException FromUncertainCode(int code, in ErrorDetail d)
    {
        int rawKind = code & 255;
        ErrorKind kind = rawKind switch
        {
            8 => ErrorKind.BadStdDev,
            9 => ErrorKind.BadCorrelation,
            10 => ErrorKind.Unavailable,
            _ => (ErrorKind)0,
        };
        return kind == 0 ? FromCode(code, in d) : new DynamicsException(kind, Text(d.Field), (code >> 8) - 1, Text(d.Reason));
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(ErrorKind kind, string field, string reason)
    {
        string text = kind.ToString();
        if (field.Length > 0)
        {
            text += " (" + field + ")";
        }

        return reason.Length > 0 ? text + ": " + reason : text;
    }
}
