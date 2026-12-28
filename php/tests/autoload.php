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
