<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\HepSpectral\HepSpectralException;
use RiceMath\HepSpectral\Kind;
use RiceMath\HepSpectral\Library;

$original = getenv('RICEMATH_HEP_SPECTRAL_LIB');

run_test('the loader order is the variable, php/lib, then the system search', static function (): void {
    putenv('RICEMATH_HEP_SPECTRAL_LIB=/nonexistent/first.so');
    $c = Library::candidates();
    check(count($c) === 3, 'three places: ' . count($c));
    check($c[0] === '/nonexistent/first.so', 'the variable is first');
    check(str_ends_with($c[1], DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . Library::fileName()), 'php/lib is second');
    check($c[2] === Library::fileName(), 'the system search is last');
    putenv('RICEMATH_HEP_SPECTRAL_LIB');
    check(count(Library::candidates()) === 2, 'no variable gives two places');
    putenv('RICEMATH_HEP_SPECTRAL_LIB=' . ($GLOBALS['original'] === false ? '' : $GLOBALS['original']));
});

run_test('the exception names what was tried', static function (): void {
    $e = null;
    try {
        Library::open(['/nonexistent/first.so', '/nonexistent/second.so', 'libricemath_no_such_library.so']);
    } catch (HepSpectralException $caught) {
        $e = $caught;
    }
    check($e !== null, 'no exception');
    check($e->kind === Kind::Library, 'kind');
    foreach (['/nonexistent/first.so', '/nonexistent/second.so', 'libricemath_no_such_library.so', 'RICEMATH_HEP_SPECTRAL_LIB'] as $part) {
        check(str_contains($e->getMessage(), $part), "the message does not name $part: " . $e->getMessage());
    }
});

run_test('a place that does not load is skipped for the next one', static function (): void {
    $lib = getenv('RICEMATH_HEP_SPECTRAL_LIB');
    check(is_string($lib) && $lib !== '', 'RICEMATH_HEP_SPECTRAL_LIB must name the built library');
    $ffi = Library::open(['/nonexistent/first.so', $lib]);
    check($ffi instanceof FFI, 'the second place loads');
});

run_test('the package loads the library of the variable', static function (): void {
    check(RiceMath\HepSpectral\HepSpectral::langausMode([0, 1, 0.5]) > -2.0, 'mode');
});
