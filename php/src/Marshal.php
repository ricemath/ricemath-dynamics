<?php
declare(strict_types=1);

namespace RiceMath\Dynamics;

use FFI;
use FFI\CData;

/** Helpers that move numbers between PHP lists and C memory. */
final class Marshal
{
    private const CODES = ['double' => ['d', 8], 'float' => ['f', 4], 'int32_t' => ['l', 4]];

    private function __construct()
    {
    }

    /**
     * Copy a list to new C memory. A list of length 0 still gets one place, so the pointer is not null.
     *
     * @param list<float> $values
     */
    public static function in(FFI $ffi, string $type, array $values, string $name, ?int $expected = null): CData
    {
        $n = count($values);
        if ($expected !== null && $n !== $expected) {
            throw DynamicsException::invalidArgument($name, "expected {$expected} values, found {$n}");
        }
        $buf = self::buf($ffi, $type, $n);
        if ($n > 0) {
            $bytes = pack(self::CODES[$type][0] . '*', ...array_values($values));
            FFI::memcpy($buf, $bytes, strlen($bytes));
        }
        return $buf;
    }

    /** Make C memory for n numbers (at least one place). */
    public static function buf(FFI $ffi, string $type, int $n): CData
    {
        return $ffi->new($type . '[' . max($n, 1) . ']');
    }

    /**
     * Read n numbers of C memory into a list.
     *
     * @return list<float>
     */
    public static function read(string $type, CData $buf, int $n): array
    {
        if ($n <= 0) {
            return [];
        }
        [$code, $size] = self::CODES[$type];
        return array_values(unpack($code . '*', FFI::string($buf, $n * $size)));
    }

    /** Throw the error of a status code that is not 0. */
    public static function check(FFI $ffi, int $status, CData $detail): void
    {
        if ($status !== 0) {
            throw DynamicsException::fromStatus($status, $detail);
        }
    }

    /** Make the C system of a PHP system. */
    public static function sdof(FFI $ffi, Sdof $sys, string $type): CData
    {
        $c = $ffi->new($type);
        $c->omega = $sys->omega;
        $c->zeta = $sys->zeta;
        return $c;
    }

    /** Make a C number with a standard deviation. */
    public static function measured(FFI $ffi, string $type, Measured $m): CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /** Make the C system of a measured system. */
    public static function measuredSdof(FFI $ffi, string $type, MeasuredSdof $sys): CData
    {
        $c = $ffi->new($type);
        $c->omega->value = $sys->omega->value;
        $c->omega->std_dev = $sys->omega->stdDev;
        $c->zeta->value = $sys->zeta->value;
        $c->zeta->std_dev = $sys->zeta->stdDev;
        return $c;
    }

    /**
     * Read one C result with a standard deviation and a note.
     *
     * @param list<float> $gradient
     */
    public static function uncertain(FFI $ffi, CData $out, array $gradient = []): Uncertain
    {
        $note = (int) $out->note;
        $text = $note === 0 ? '' : (string) $ffi->rm_dynamics_note_text($note);
        return new Uncertain((float) $out->value, (float) $out->std_dev, $note, $text, $gradient);
    }

    /**
     * Make the C memory of a correlation matrix, or null for independent inputs.
     *
     * @param list<list<float>>|null $corr
     */
    public static function corr(FFI $ffi, string $type, ?array $corr, int $n): ?CData
    {
        if ($corr === null) {
            return null;
        }
        if (count($corr) !== $n) {
            throw DynamicsException::invalidArgument('corr', "expected {$n} rows, found " . count($corr));
        }
        $flat = [];
        foreach ($corr as $row) {
            if (count($row) !== $n) {
                throw DynamicsException::invalidArgument('corr', "each row needs {$n} values");
            }
            array_push($flat, ...array_values($row));
        }
        return self::in($ffi, $type, $flat, 'corr', $n * $n);
    }

    /**
     * Read the output of a propagate call.
     *
     * @param array{CData, CData, CData, CData} $bufs the values, the standard deviations, the notes and the gradient
     * @return list<Uncertain>
     */
    public static function propagated(FFI $ffi, string $type, array $bufs, int $nin, int $nout): array
    {
        $values = self::read($type, $bufs[0], $nout);
        $devs = self::read($type, $bufs[1], $nout);
        $notes = self::read('int32_t', $bufs[2], $nout);
        $grad = self::read($type, $bufs[3], $nin * $nout);
        $out = [];
        for ($k = 0; $k < $nout; $k++) {
            $note = (int) $notes[$k];
            $text = $note === 0 ? '' : (string) $ffi->rm_dynamics_note_text($note);
            $out[] = new Uncertain($values[$k], $devs[$k], $note, $text, array_slice($grad, $k * $nin, $nin));
        }
        return $out;
    }
}
