<?php
declare(strict_types=1);

// Loads the classes of php/src and makes every message of PHP an error.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new \ErrorException($text, 0, $no, $file, $line);
});
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Dynamics\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop the test with exit code 1 when the condition is false. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: {$what}\n");
        exit(1);
    }
}

/** Return the repository root. */
function root(): string
{
    return dirname(__DIR__, 2);
}

set_exception_handler(static function (\Throwable $e): never {
    fwrite(STDERR, 'FAIL: uncaught ' . $e::class . ': ' . $e->getMessage() . "\n");
    exit(1);
});

/**
 * Return the names of the C functions of the two headers, read now.
 *
 * @return list<string>
 */
function headerFunctions(): array
{
    $names = [];
    foreach (['ricemath_dynamics.h', 'ricemath_dynamics_uncertain.h'] as $file) {
        $text = (string) file_get_contents(root() . '/capi/include/' . $file);
        preg_match_all('/^(?:int32_t|size_t|const char \*)\s?(rm_\w+)\(/m', $text, $m);
        array_push($names, ...$m[1]);
    }
    return $names;
}

/**
 * Return the function names of php/not-in-this-package.tsv with their reasons.
 *
 * @return array<string, string>
 */
function notInThisPackage(): array
{
    $out = [];
    foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $line) {
        [$name, $reason] = explode("\t", $line, 2) + [1 => ''];
        $out[$name] = $reason;
    }
    return $out;
}

/** Return the text of all the source files of the package. */
function packageSource(): string
{
    $text = '';
    foreach (glob(__DIR__ . '/../src/*.php') as $file) {
        $text .= file_get_contents($file);
    }
    return $text;
}
