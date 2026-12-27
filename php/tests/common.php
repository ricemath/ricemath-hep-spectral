<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. Any PHP notice, warning or deprecation is a failure.

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $no, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

const EPS = 2.220446049250313e-16;
const EPS32 = 1.1920928955078125e-7;

/** The root folder of the repository. */
function root(): string
{
    return dirname(__DIR__, 2);
}

/** Fail with exit code 1 when the condition is false. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

/** Run one named test. */
function run_test(string $name, callable $body): void
{
    try {
        $body();
    } catch (Throwable $e) {
        fwrite(STDERR, "FAIL: $name: " . get_class($e) . ': ' . $e->getMessage() . "\n");
        exit(1);
    }
    echo "ok $name\n";
}

/**
 * Check that two lists of numbers have the same length and differ by at most $limit.
 *
 * @param list<float> $got
 * @param list<float> $want
 */
function close(array $got, array $want, float $limit, string $label): void
{
    check(count($got) === count($want), "$label: length " . count($got) . ' vs ' . count($want));
    foreach ($want as $i => $w) {
        check(abs($got[$i] - $w) <= $limit, "$label [$i]: {$got[$i]} vs $w (limit $limit)");
    }
}

/**
 * Read the numbers of a text list.
 *
 * @return list<float>
 */
function numbers(string $text): array
{
    return array_map('floatval', array_values(array_filter(explode(',', $text), static fn ($s) => $s !== '')));
}

/**
 * Cut a list of numbers in triples.
 *
 * @param list<float> $flat
 * @return list<list<float>>
 */
function triples(array $flat): array
{
    return array_chunk($flat, 3);
}

/**
 * Read the rows of a fixture file: function, args, error, value, scale.
 *
 * @return list<array{0: string, 1: string, 2: string, 3: string, 4: string}>
 */
function fixture_rows(string $file): array
{
    $lines = file(root() . '/tests/fixtures/' . $file, FILE_IGNORE_NEW_LINES);
    check($lines !== false, "cannot read $file");
    $rows = [];
    foreach ($lines as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $c = explode("\t", $line);
        if (count($c) === 5 && $c[0] !== 'function') {
            $rows[] = [$c[0], $c[1], $c[2], $c[3], $c[4]];
        }
    }

    return $rows;
}

/**
 * Rows of one function with no error kind.
 *
 * @return list<array{args: list<string>, value: string, scale: float}>
 */
function rows(string $file, string $name): array
{
    $out = [];
    foreach (fixture_rows($file) as $c) {
        if ($c[0] === $name && $c[2] === '') {
            $out[] = ['args' => explode(';', $c[1]), 'value' => $c[3], 'scale' => (float) $c[4]];
        }
    }
    check($out !== [], "no fixture rows for $name");

    return $out;
}

/** Return the exception that the body throws, or fail. */
function rejected(callable $body): RiceMath\HepSpectral\HepSpectralException
{
    try {
        $body();
    } catch (RiceMath\HepSpectral\HepSpectralException $e) {
        return $e;
    }
    check(false, 'no exception');
    throw new LogicException('unreachable');
}

/**
 * The C function names of the header, with no prefix.
 *
 * @return list<string>
 */
function header_functions(string $header): array
{
    preg_match_all('/int32_t rm_hepspectral_(\w+)\(/', $header, $m);

    return $m[1];
}

/** Return the camel case name of a snake case name. */
function camel(string $snake): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $snake))));
}
