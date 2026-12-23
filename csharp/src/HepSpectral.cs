using System.Runtime.ExceptionServices;
using System.Text;

namespace RiceMath.HepSpectral;

/// <summary>Native memory that lives for one call.</summary>
internal sealed unsafe class Arena : IDisposable
{
    private readonly List<nint> blocks = [];

    internal T* Alloc<T>(nuint count)
        where T : unmanaged
    {
        void* p = System.Runtime.InteropServices.NativeMemory.AllocZeroed(Math.Max(count, 1), (nuint)sizeof(T));
        blocks.Add((nint)p);
        return (T*)p;
    }

    public void Dispose()
    {
        foreach (nint p in blocks)
        {
            System.Runtime.InteropServices.NativeMemory.Free((void*)p);
        }

        blocks.Clear();
    }
}

/// <summary>State that a callback shares with the call that made it.</summary>
internal sealed class CallbackState<TIn, TOut>(Func<TIn, TOut> function)
{
    internal Func<TIn, TOut> Function { get; } = function;

    internal ExceptionDispatchInfo? Error { get; set; }

    internal void Rethrow() => Error?.Throw();
}

/// <summary>Calls of the ricemath hep-spectral C library. Each method has a double form and a float form.</summary>
public static unsafe partial class HepSpectral
{
    private const long BufferLimit = 1L << 26;

    private static long Count(string name, long v) =>
        v < 0 ? throw new HepSpectralException(HepSpectralErrorKind.Invalid, name, "must not be negative") : v;

    private static void Check(int code, Detail* d)
    {
        if (code == 0)
        {
            return;
        }

        string name = Encoding.UTF8.GetString(d->Name, (int)Math.Min(d->NameLen, 64));
        string reason = Encoding.UTF8.GetString(d->Reason, (int)Math.Min(d->ReasonLen, 192));
        throw new HepSpectralException(HepSpectralException.KindOf(code), name, reason);
    }

    private static void CheckPair(string name, int length, int expected)
    {
        if (length != expected)
        {
            throw new HepSpectralException(HepSpectralErrorKind.Length, name, "has the wrong length");
        }
    }

    private static nuint Dim(string name, int v) => (nuint)Count(name, v);

    private static (nuint, nuint) ShapeOf(string name, (int Rows, int Columns) s) => (Dim(name, s.Rows), Dim(name, s.Columns));

    /// <summary>The scratch length that <c>SmearKernel</c> needs (the same for double and float).</summary>
    public static long SmearKernelScratchLen(int n, int kernelLen)
    {
        nuint r = 0;
        Detail d = default;
        var args = new SmearKernelScratchLen64 { N = Dim("n", n), KernelLen = Dim("kernel_len", kernelLen), Result = &r };
        Check(Native.SmearKernelScratchLen(args, &d), &d);
        return (long)r;
    }

    /// <summary>The scratch length that <c>CompoundPoisson</c> needs (the same for double and float).</summary>
    public static long CompoundPoissonScratchLen(int n, int singleLen)
    {
        nuint r = 0;
        Detail d = default;
        var args = new CompoundPoissonScratchLen64 { N = Dim("n", n), SingleLen = Dim("single_len", singleLen), Result = &r };
        Check(Native.CompoundPoissonScratchLen(args, &d), &d);
        return (long)r;
    }

    private static (nuint, nuint) ShapeOf(string name, (int Rows, int Columns) s) => (Dim(name, s.Rows), Dim(name, s.Columns));

    /// <summary>The scratch length that <c>SmearKernel</c> needs (the same for double and float).</summary>
    public static long SmearKernelScratchLen(int n, int kernelLen)
    {
        nuint r = 0;
        Detail d = default;
        var args = new SmearKernelScratchLen64 { N = Dim("n", n), KernelLen = Dim("kernel_len", kernelLen), Result = &r };
        Check(Native.SmearKernelScratchLen(args, &d), &d);
        return (long)r;
    }

    /// <summary>The scratch length that <c>CompoundPoisson</c> needs (the same for double and float).</summary>
    public static long CompoundPoissonScratchLen(int n, int singleLen)
    {
        nuint r = 0;
        Detail d = default;
        var args = new CompoundPoissonScratchLen64 { N = Dim("n", n), SingleLen = Dim("single_len", singleLen), Result = &r };
        Check(Native.CompoundPoissonScratchLen(args, &d), &d);
        return (long)r;
    }
}
