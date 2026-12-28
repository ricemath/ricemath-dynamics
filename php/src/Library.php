<?php
declare(strict_types=1);

namespace RiceMath\Dynamics;

use FFI;

/** Finds and loads the C library, once for each process. */
final class Library
{
    private static ?FFI $ffi = null;

    private function __construct()
    {
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_dynamics_capi.dylib',
            'Windows' => 'ricemath_dynamics_capi.dll',
            default => 'libricemath_dynamics_capi.so',
        };
    }

    /**
     * Return the places that the loader tries, in order.
     *
     * @return list<array{string, string}> a label and a path for each place
     */
    public static function candidates(): array
    {
        $out = [];
        $env = getenv('RICEMATH_DYNAMICS_LIB');
        if (is_string($env) && $env !== '') {
            $out[] = ['RICEMATH_DYNAMICS_LIB', $env];
        }
        $out[] = ['php/lib folder', dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName()];
        $out[] = ['system search', self::fileName()];
        return $out;
    }

    /** Return the FFI object of the C library. */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::load();
    }

    private static function load(): FFI
    {
        if (!extension_loaded('ffi')) {
            throw DynamicsException::libraryUnavailable('the FFI extension of PHP is not loaded (ext-ffi)');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as [$label, $path]) {
            $isSystem = $label === 'system search';
            if (!$isSystem && !is_file($path)) {
                $tried[] = "{$label}: {$path} (no such file)";
                continue;
            }
            try {
                return FFI::cdef($declarations, $path);
            } catch (\Throwable $e) {
                $tried[] = "{$label}: {$path} ({$e->getMessage()})";
            }
        }
        throw DynamicsException::libraryUnavailable(
            'the C library ' . self::fileName() . ' was not loaded. Tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_DYNAMICS_LIB, put the file in the php/lib folder, or install it in the system library path.'
            . ' Check that ffi.enable is 1 (or preload for the command line).'
        );
    }
}
