using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.HepSpectral;

internal static class NativeLoader
{
    internal const string LibraryName = "ricemath_hep_spectral_capi";
    internal const string Variable = "RICEMATH_HEP_SPECTRAL_LIB";

#pragma warning disable CA2255
    [ModuleInitializer]
    internal static void Register() => NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
#pragma warning restore CA2255

    internal static string FileName() =>
        OperatingSystem.IsWindows() ? LibraryName + ".dll"
        : OperatingSystem.IsMacOS() ? "lib" + LibraryName + ".dylib"
        : "lib" + LibraryName + ".so";

    internal static string Platform()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.OSArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X64 => "x64",
            var other => other.ToString().ToLowerInvariant(),
        };
        return os + "-" + arch;
    }

    internal static string MissingMessage(string file) =>
        $"cannot load the native library {file}: set the environment variable {Variable} to the path of {file}, "
        + $"or put it in runtimes/{Platform()}/native/ next to the assembly, or in the system library path";

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != LibraryName)
        {
            return 0;
        }

        string file = FileName();
        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out nint handle))
        {
            return handle;
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", Platform(), "native", file);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out handle))
        {
            return handle;
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(MissingMessage(file));
    }
}
