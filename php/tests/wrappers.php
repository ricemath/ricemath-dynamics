<?php
declare(strict_types=1);

// The functions with no rows in the reference tables: each runs in both forms and gives a result of the right size.
require __DIR__ . '/autoload.php';

use RiceMath\Dynamics\Dynamics;
use RiceMath\Dynamics\Sdof;

$sys = new Sdof(6.0, 0.05);
$ag = array_map(static fn (int $i): float => sin(0.3 * $i) * (1.0 + 0.01 * $i), range(0, 63));
$periods = [0.3, 0.6, 1.2];
$k = [2.0, -1.0, -1.0, 2.0];
$m = [1.0, 0.0, 0.0, 1.0];
$c = [0.1, 0.0, 0.0, 0.1];
$modes = Dynamics::modes($k, $m, 2);
$gamma = [1.0, 0.5];

/** @var array<string, array{callable, int}> $cases the call and the size of its result */
$cases = [
    'sdofNew' => [static fn (string $s): mixed => [Dynamics::{'sdofNew' . $s}(6.0, 0.05)->omega], 1],
    'rayleighDampingMatrix' => [static fn (string $s): array => Dynamics::{'rayleighDampingMatrix' . $s}(0.1, 0.01, $m, $k, 2), 4],
    'modalDampingMatrix' => [static fn (string $s): array => Dynamics::{'modalDampingMatrix' . $s}($m, $modes->phi, $modes->omega2, [0.02, 0.03], 2), 4],
    'modalDampingRatios' => [static fn (string $s): array => Dynamics::{'modalDampingRatios' . $s}($c, $modes->phi, $modes->omega2, 2), 2],
    'newmarkBilinear' => [static fn (string $s): array => Dynamics::{'newmarkBilinear' . $s}($sys, 2.0, 0.1, 0.05, $ag), 4 * 64],
    'newmarkMdof' => [static fn (string $s): array => Dynamics::{'newmarkMdof' . $s}($m, $c, $k, 2, 0.05, array_slice($ag, 0, 8), [0.0, 0.0], [0.0, 0.0]), 3 * 8],
    'energyHistory' => [static fn (string $s): array => Dynamics::{'energyHistory' . $s}($sys, 0.05, $ag), 4 * 64],
    'inputEnergySpectrum' => [static fn (string $s): array => Dynamics::{'inputEnergySpectrum' . $s}($ag, 0.05, 0.05, $periods), 2 * 3],
    'modalTimeHistory' => [static fn (string $s): array => Dynamics::{'modalTimeHistory' . $s}($modes->omega2, $modes->phi, 2, $gamma, 0.05, $ag, 0.05, 1), 64],
    'modalForceFrf' => [static fn (string $s): array => Dynamics::{'modalForceFrf' . $s}($modes->omega2, $modes->phi, 2, 0.05, $gamma, 1.5), 4],
    'modalGroundFrf' => [static fn (string $s): array => Dynamics::{'modalGroundFrf' . $s}($modes->omega2, $modes->phi, 2, $gamma, 0.05, 1.5), 4],
    'responseSpectrumTotal' => [static fn (string $s): array => Dynamics::{'responseSpectrumTotal' . $s}($ag, 0.05, 0.05, $periods), 2 * 3],
    'ductilityDemand' => [static fn (string $s): array => [Dynamics::{'ductilityDemand' . $s}($sys, 0.5, 0.05, 0.05, $ag)], 1],
    'yieldStrengthForDuctility' => [static fn (string $s): array => [Dynamics::{'yieldStrengthForDuctility' . $s}($sys, 2.0, 0.05, 0.05, $ag)], 1],
    'constantDuctilitySpectrum' => [static fn (string $s): array => Dynamics::{'constantDuctilitySpectrum' . $s}($ag, 0.05, 0.05, 2.0, 0.05, $periods), 3 * 3],
    'halfSinePulseResponse' => [static fn (string $s): array => Dynamics::{'halfSinePulseResponse' . $s}($sys, 0.5, 0.7), 2],
    'triangularPulseResponse' => [static fn (string $s): array => Dynamics::{'triangularPulseResponse' . $s}($sys, 0.5, 0.7), 2],
];
$ran = 0;
foreach ($cases as $name => [$call, $size]) {
    foreach (['', 'F32'] as $form) {
        try {
            $out = $call($form);
        } catch (\Throwable $e) {
            check(false, "{$name}{$form}: " . $e->getMessage());
        }
        check(count($out) === $size, "{$name}{$form}: size " . count($out) . ", expected {$size}");
        foreach ($out as $v) {
            check(is_finite($v), "{$name}{$form}: not finite");
        }
        $ran++;
    }
}
$w = Dynamics::modesWorkLen(2);
check($w === 12 && Dynamics::newmarkMdofWorkLen(2) > 0, 'work lengths');
check(preg_match('/^\d+\.\d+\.\d+/', Dynamics::version()) === 1, 'version');
echo "wrappers ok: {$ran} calls\n";
