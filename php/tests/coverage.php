<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper, or a line in php/not-in-this-package.tsv.

require __DIR__ . '/common.php';

use RiceMath\HepSpectral\HepSpectral;

/**
 * Return the functions that have no wrapper call and no line in the list.
 *
 * @param array<string, string> $excluded function name => reason
 * @return list<string>
 */
function missing_functions(string $header, string $source, array $excluded): array
{
    $class = new ReflectionClass(HepSpectral::class);
    $missing = [];
    foreach (header_functions($header) as $symbol) {
        $single = str_ends_with($symbol, '_f32');
        $base = $single ? substr($symbol, 0, -4) : $symbol;
        if (isset($excluded[$symbol]) || isset($excluded[$base])) {
            continue;
        }
        $name = camel($base);
        $ok = $class->hasMethod($name) && str_contains($source, "'$base'");
        if ($ok && $single) {
            $ok = false;
            foreach ($class->getMethod($name)->getParameters() as $p) {
                $ok = $ok || $p->getName() === 'single';
            }
        }
        if (!$ok) {
            $missing[] = $symbol;
        }
    }

    return $missing;
}

/**
 * Read the list of functions that the package leaves out.
 *
 * @return array<string, string>
 */
function excluded_functions(): array
{
    $lines = file(root() . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES);
    check($lines !== false, 'php/not-in-this-package.tsv is missing');
    $list = [];
    foreach ($lines as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $c = explode("\t", $line, 2);
        check(count($c) === 2 && trim($c[1]) !== '', "a line of not-in-this-package.tsv has no reason: $line");
        $list[$c[0]] = $c[1];
    }

    return $list;
}

$header = file_get_contents(root() . '/capi/include/ricemath_hep_spectral.h');
$source = file_get_contents(root() . '/php/src/HepSpectral.php');
$page = file_get_contents(root() . '/php/README.md');
check($header !== false && $source !== false && $page !== false, 'a file cannot be read');

run_test('the header names functions', static function () use ($header): void {
    check(header_functions($header) !== [], 'no function found in the C header');
});

run_test('every function of the header has a call or a reason', static function () use ($header, $source): void {
    $excluded = excluded_functions();
    $names = header_functions($header);
    foreach (array_keys($excluded) as $name) {
        $base = str_ends_with($name, '_f32') ? substr($name, 0, -4) : $name;
        check(in_array($name, $names, true) || in_array($base, $names, true), "not-in-this-package.tsv names an unknown function: $name");
    }
    $missing = missing_functions($header, $source, $excluded);
    check($missing === [], 'no PHP call and no reason for: ' . implode(', ', $missing));
});

run_test('a function with no call and no reason is found and named', static function () use ($header, $source): void {
    $extra = $header . "int32_t rm_hepspectral_fake_bulk_sum(Fake args, Detail *detail);\n"
        . "int32_t rm_hepspectral_fake_batch_sum_f32(Fake args, Detail *detail);\n"
        . "int32_t rm_hepspectral_fake_bulk_sum_ratio(Fake args, Detail *detail);\n";
    $excluded = excluded_functions();
    $missing = missing_functions($extra, $source, $excluded);
    check(in_array('fake_bulk_sum', $missing, true), 'the fake bulk function was not found');
    check(in_array('fake_batch_sum_f32', $missing, true), 'the fake batch function was not found');
    check(in_array('fake_bulk_sum_ratio', $missing, true), 'the unlisted ratio form was not found');
    $listed = missing_functions($extra, $source, $excluded + [
        'fake_bulk_sum' => 'test',
        'fake_batch_sum' => 'test',
        'fake_bulk_sum_ratio' => 'test',
    ]);
    check($listed === [], 'a listed function is still reported: ' . implode(',', $listed));
});

run_test('the page names each function', static function () use ($header, $page, $source): void {
    $excluded = excluded_functions();
    foreach (header_functions($header) as $symbol) {
        $base = str_ends_with($symbol, '_f32') ? substr($symbol, 0, -4) : $symbol;
        if (isset($excluded[$base]) || isset($excluded[$symbol])) {
            continue;
        }
        check(str_contains($page, '`' . camel($base) . '`'), 'php/README.md does not name ' . camel($base));
    }
});
