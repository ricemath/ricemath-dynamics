<?php
declare(strict_types=1);

// The page php/README.md: no preparation marker, a table line for each method, no false claim.
require __DIR__ . '/autoload.php';

$page = (string) file_get_contents(__DIR__ . '/../README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
foreach (['## Install', '## Quick start', '## Errors', '## Numbers with an uncertainty', '## Functions', '## Release notes'] as $h) {
    check(preg_match('/^' . preg_quote($h, '/') . '\s*$/m', $page) === 1, "the page has no section {$h}");
}
foreach (['Maven Central', 'NuGet', 'composer require ricemath/'] as $bad) {
    check(!str_contains($page, $bad), "the page must not say: {$bad}");
}
check(str_contains($page, 'ffi.enable') && str_contains($page, 'opcache.preload'), 'the page must explain ffi.enable and preloading');

$begin = strpos($page, '<!-- functions-table:begin -->');
$end = strpos($page, '<!-- functions-table:end -->');
check($begin !== false && $end !== false && $begin < $end, 'the page has no function table');
$table = substr($page, $begin, $end - $begin);

// Every public method of the package has its line in the table, also bulk and batch calls.
preg_match_all('/public static function (\w+)\(/', (string) file_get_contents(__DIR__ . '/../src/Dynamics.php'), $m);
check(count($m[1]) > 0, 'no method found in Dynamics.php');
foreach ($m[1] as $method) {
    check(str_contains($table, '`' . $method . '`'), "the table has no line for {$method}");
}
// A function that is not in the package is named, with its reason, on the page.
foreach (array_keys(notInThisPackage()) as $name) {
    check(str_contains($page, '`' . $name . '`'), "the page does not name {$name}");
}
// Each generated file says that it is generated, in its first 3 lines.
foreach (['src/Dynamics.php', 'src/declarations.h'] as $file) {
    $head = implode("\n", array_slice(file(__DIR__ . '/../' . $file, FILE_IGNORE_NEW_LINES), 0, 3));
    check(str_contains($head, 'DO NOT EDIT'), "{$file}: no DO NOT EDIT in the first 3 lines");
}
check(!str_contains((string) file_get_contents(__DIR__ . '/../src/declarations.h'), "\n#"), 'declarations.h has a preprocessor line');
echo 'page ok: ' . count($m[1]) . " methods in the table\n";
