<?php

declare(strict_types=1);

// The page php/README.md: no "in preparation" line, and the example gives the output of the page.

require __DIR__ . '/common.php';

$page = file_get_contents(root() . '/php/README.md');
check($page !== false, 'php/README.md cannot be read');

run_test('the page is not in preparation', static function () use ($page): void {
    check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still has the line in preparation');
    foreach (['## Install', '## Example', '## Functions', '## Release notes', '## How to read an error'] as $heading) {
        check(str_contains($page, "\n$heading"), "the page has no heading $heading");
    }
});

run_test('the page does not name a package index that holds the package', static function () use ($page): void {
    check(!str_contains($page, 'composer require ricemath/'), 'composer require');
    check(preg_match('/(is|are) on (Maven Central|Packagist|NuGet)/i', $page) !== 1, 'a claim of a package index');
});

run_test('the example of the page runs and gives the output of the page', static function () use ($page): void {
    check(preg_match('/## Example.*?```php\n(.*?)\n```.*?Output:\n\n```text\n(.*?)\n```/s', $page, $m) === 1, 'no example and output on the page');
    $autoload = var_export(root() . '/php/src/autoload.php', true);
    $code = str_replace("__DIR__ . '/vendor/autoload.php'", $autoload, $m[1]);
    check($code !== $m[1], 'the example does not load the package with vendor/autoload.php');
    $dir = root() . '/target/php';
    check(is_dir($dir) || mkdir($dir, 0777, true), 'cannot make target/php');
    $file = $dir . '/page_example.php';
    check(file_put_contents($file, $code) !== false, 'cannot write the example');
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1';
    exec($command, $lines, $status);
    check($status === 0, 'the example exits with ' . $status . ': ' . implode("\n", $lines));
    check(implode("\n", $lines) === $m[2], "the output differs.\nGot:\n" . implode("\n", $lines) . "\nPage:\n" . $m[2]);
});
