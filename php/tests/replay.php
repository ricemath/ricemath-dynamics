<?php
declare(strict_types=1);

// Replays the reference tables of the repository (cases.tsv and cases_f32.tsv), as the Java test does.
require __DIR__ . '/autoload.php';

use RiceMath\Dynamics\Dynamics;
use RiceMath\Dynamics\DynamicsException;
use RiceMath\Dynamics\ErrorKind;
use RiceMath\Dynamics\Sdof;

/** Read one number of a table; "-" is not a number. */
function parse(string $s): float
{
    return match ($s) {
        'nan', '-' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $s,
    };
}

/**
 * Read a comma list of numbers.
 *
 * @return list<float>
 */
function nums(string $s): array
{
    return $s === '-' || $s === '' ? [] : array_map(parse(...), explode(',', $s));
}

/**
 * Call the method that the row names, in the double form or in the float form.
 *
 * @param list<float> $a
 * @param list<float> $rec
 * @return list<float>
 */
function call(string $fn, string $method, array $a, array $rec, bool $wide): array
{
    $m = static fn (string $name): callable => [Dynamics::class, $name . ($wide ? '' : 'F32')];
    $sys = count($a) > 1 ? new Sdof($a[0], $a[1]) : null;
    $pair = static fn (Sdof $s): array => [$s->omega, $s->zeta, $m('sdofPeriod')($s), $m('sdofDampedOmega')($s)];
    return match ($fn) {
        'sdof' => $method === 'mks'
            ? $pair($m('sdofFromMassStiffness')($a[0], $a[1], $a[2]))
            : $pair($m('sdofFromPeriod')($a[0], $a[1])),
        'free_response' => $m('freeResponse')($sys, $a[2], $a[3], $a[4]),
        'harmonic_response' => $m('harmonicResponse')($a[0], $a[1]),
        'resonance_peak' => $m('resonancePeak')($a[0]),
        'step_response' => $m('stepResponse')($sys, $a[2]),
        'rectangular_pulse_response' => $m('rectangularPulseResponse')($sys, $a[2], $a[3]),
        'ramp_step_response' => $m('rampStepResponse')($sys, $a[2], $a[3]),
        'newmark' => $m('newmark')($sys, $a[2], $a[3], $a[4], array_slice($rec, 0, (int) $a[7]), [$a[5], $a[6]]),
        'central_difference' => $m('centralDifference')($sys, $a[2], array_slice($rec, 0, (int) $a[5]), [$a[3], $a[4]]),
        'piecewise_exact' => $m('piecewiseExact')($sys, $a[2], array_slice($rec, 0, (int) $a[5]), [$a[3], $a[4]]),
        'piecewise_peak' => [$m('piecewisePeak')($sys, $a[2], array_slice($rec, 0, (int) $a[3]))],
        'response_spectrum' => $m('responseSpectrum')(array_slice($rec, 0, (int) $a[2]), $a[0], $a[1], [$a[3]]),
        'rayleigh_coefficients' => $m('rayleighCoefficients')($a[0], $a[1], $a[2], $a[3]),
        'rayleigh_ratio' => [$m('rayleighRatio')($a[0], $a[1], $a[2])],
        'zeta_from_decay' => [$m('zetaFromDecay')($a[0], $a[1], (int) $a[2])],
        'zeta_from_half_power' => [$m('zetaFromHalfPower')($a[0], $a[1])],
        'modes' => modesRow($m, $a),
        'participation' => participationRow($m, $a),
        'srss' => [$m('srss')($a)],
        'cqc_correlation' => [$m('cqcCorrelation')($a[0], $a[1])],
        'cqc' => [$m('cqc')(array_slice($a, 2, (int) $a[1]), array_slice($a, 2 + (int) $a[1]), $a[0])],
        default => throw new \LogicException("no PHP call for {$fn}"),
    };
}

/**
 * Call modes with the matrices of a row.
 *
 * @param list<float> $a
 * @return list<float>
 */
function modesRow(callable $m, array $a): array
{
    $n = (int) $a[0];
    $r = $m('modes')(array_slice($a, 1, $n * $n), array_slice($a, 1 + $n * $n, $n * $n), $n);
    return [...$r->omega2, ...$r->phi];
}

/**
 * Call participation with the data of a row.
 *
 * @param list<float> $a
 * @return list<float>
 */
function participationRow(callable $m, array $a): array
{
    $n = (int) $a[0];
    return $m('participation')(
        array_slice($a, 1, $n * $n),
        $n,
        array_slice($a, 1 + $n * $n, $n),
        array_slice($a, 1 + $n * $n + $n, $n),
    );
}

/**
 * Replay one table; return the number of rows.
 *
 * @param array<string, list<float>> $records
 */
function run(string $dir, string $file, bool $wide, array $records): int
{
    $eps = $wide ? 2.220446049250313e-16 : 1.1920928955078125e-07;
    $rows = 0;
    $errors = 0;
    $skipped = 0;
    $failures = [];
    foreach (file($dir . '/' . $file, FILE_IGNORE_NEW_LINES) as $line) {
        if (str_starts_with($line, '#') || str_starts_with($line, "function\t")) {
            continue;
        }
        $c = explode("\t", $line);
        $at = "{$c[0]} {$c[1]} {$c[2]} index={$c[5]}";
        if (str_starts_with($c[2], 'short_')) {
            $skipped++; // PHP sizes its own output lists, so a short list cannot happen
            continue;
        }
        $rec = $c[4] === '-' ? [] : $records[$c[4]];
        $rows++;
        $y = null;
        $caught = null;
        try {
            $y = call($c[0], $c[1], nums($c[3]), $rec, $wide);
        } catch (DynamicsException $e) {
            $caught = $e;
        }
        if ($c[6] !== '-') {
            $errors++;
            $want = explode(':', $c[6]);
            $kind = constant(ErrorKind::class . '::' . $want[0]);
            $ok = $caught !== null && $caught->kind === $kind && (count($want) < 2 || $caught->field === $want[1]);
            if (!$ok) {
                $failures[] = "{$at}: want {$c[6]} got " . ($caught?->getMessage() ?? 'no error');
            }
            continue;
        }
        $index = (int) $c[5];
        if ($caught !== null || $index >= count($y)) {
            $failures[] = "{$at}: " . ($caught?->getMessage() ?? 'short result');
            continue;
        }
        $o = parse($c[7]);
        $bound = parse($c[9]) * $eps * parse($c[8]);
        if (!(abs($y[$index] - $o) <= $bound)) {
            $failures[] = "{$at}: got {$y[$index]} oracle {$o}";
        } elseif ($c[10] !== '-') {
            $x = parse($c[10]);
            if (!(abs($y[$index] - $x) <= $bound + abs($x - $o))) {
                $failures[] = "{$at}: got {$y[$index]} x {$x}";
            }
        }
    }
    check($failures === [], "{$file} failed rows:\n" . implode("\n", array_slice($failures, 0, 20)));
    check($rows > 1000 && $errors > 20, "{$file}: too few rows {$rows}");
    echo "{$file}: {$rows} rows replayed ({$errors} error rows, {$skipped} short-buffer rows skipped)\n";
    return $rows;
}

$dir = root() . '/tests/fixtures';
$records = [];
foreach (file($dir . '/records.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    $c = explode("\t", $line);
    if (!str_starts_with($line, '#') && count($c) === 2 && $c[0] !== 'record') {
        $records[$c[0]] = nums($c[1]);
    }
}
run($dir, 'cases.tsv', true, $records);
run($dir, 'cases_f32.tsv', false, $records);

// A function with no rows in the tables is named here with the reason. It is not a failure.
$replayed = [];
foreach (file($dir . '/cases.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    $replayed[explode("\t", $line)[0]] = true;
}
$replayed += ['sdof_from_period' => true, 'sdof_from_mass_stiffness' => true, 'sdof_period' => true, 'sdof_damped_omega' => true];
$stems = [];
foreach (headerFunctions() as $name) {
    if (preg_match('/^rm_dynamics_(.+?)(_f32)?(_u|_propagate)?$/', $name, $m)) {
        $stems[$m[1]] = true;
    }
}
foreach (array_keys($stems) as $stem) {
    if (!isset($replayed[$stem])) {
        echo "no replay data: {$stem} (the reference tables have no rows for it)\n";
    }
}
echo "replay ok\n";
