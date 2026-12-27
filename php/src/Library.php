<?php

declare(strict_types=1);

namespace RiceMath\HepSpectral;

/** Loads the C library and keeps the FFI object. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** The name of the C library file on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_hep_spectral_capi.dylib',
            'Windows' => 'ricemath_hep_spectral_capi.dll',
            default => 'libricemath_hep_spectral_capi.so',
        };
    }

    /**
     * The places to try, in order: the variable RICEMATH_HEP_SPECTRAL_LIB, the folder php/lib/,
     * then the system search by file name.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_HEP_SPECTRAL_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();

        return $list;
    }

    /**
     * Open the first library of the list that loads.
     *
     * @param list<string> $candidates
     */
    public static function open(array $candidates): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new HepSpectralException(Kind::Library, 'ffi', 'the PHP extension ffi is not loaded');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new HepSpectralException(Kind::Library, 'declarations.h', 'the file cannot be read');
        }
        $tried = [];
        foreach ($candidates as $path) {
            if (str_contains($path, DIRECTORY_SEPARATOR) && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        $reason = 'the C library did not load. Tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_HEP_SPECTRAL_LIB to the path of the library file, '
            . 'and set ffi.enable=1 in php.ini or with php -d ffi.enable=1.';
        throw new HepSpectralException(Kind::Library, 'library', $reason);
    }

    /** Return the FFI object of the library. It loads the library at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::open(self::candidates());
    }
}
