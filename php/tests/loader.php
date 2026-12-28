<?php
declare(strict_types=1);

// The loader order: RICEMATH_DYNAMICS_LIB, then php/lib, then the system search.
require __DIR__ . '/autoload.php';

use RiceMath\Dynamics\Library;

/**
 * Run loader_child.php with an environment; return the exit code and the output.
 *
 * @param array<string, string> $env
 * @return array{int, string}
 */
function child(array $env): array
{
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', __DIR__ . '/loader_child.php'];
    $proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env + ['PATH' => (string) getenv('PATH')]);
    $out = (string) stream_get_contents($pipes[1]) . (string) stream_get_contents($pipes[2]);
    return [proc_close($proc), $out];
}

$lib = (string) getenv('RICEMATH_DYNAMICS_LIB');
check($lib !== '' && is_file($lib), 'RICEMATH_DYNAMICS_LIB must name the built library');

putenv('RICEMATH_DYNAMICS_LIB=/nonexistent/libx.so');
$order = array_column(Library::candidates(), 0);
check($order === ['RICEMATH_DYNAMICS_LIB', 'php/lib folder', 'system search'], 'order: ' . implode(',', $order));
putenv('RICEMATH_DYNAMICS_LIB');
check(array_column(Library::candidates(), 0) === ['php/lib folder', 'system search'], 'order without the variable');

[$code, $out] = child(['RICEMATH_DYNAMICS_LIB' => $lib]);
check($code === 0 && str_starts_with($out, 'version '), "good library: {$out}");

[$code, $out] = child(['RICEMATH_DYNAMICS_LIB' => '/nonexistent/libx.so', 'LD_LIBRARY_PATH' => '']);
check($code === 3 && str_starts_with($out, 'LibraryUnavailable'), "bad library: {$out}");
foreach (['/nonexistent/libx.so', 'RICEMATH_DYNAMICS_LIB', 'php/lib folder', 'system search', Library::fileName()] as $part) {
    check(str_contains($out, $part), "the error does not name {$part}: {$out}");
}

echo "loader ok\n";
