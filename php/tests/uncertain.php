<?php
declare(strict_types=1);

// The uncertain form has the bits of the plain result; the propagate form agrees with it.
require __DIR__ . '/autoload.php';

use RiceMath\Dynamics\Dynamics;
use RiceMath\Dynamics\Measured;
use RiceMath\Dynamics\MeasuredSdof;
use RiceMath\Dynamics\Sdof;

$plain = Dynamics::harmonicResponse(0.05, 0.5);
$u = Dynamics::harmonicResponseUncertain(new Measured(0.05, 0.005), new Measured(0.5, 0.01));
$p = Dynamics::harmonicResponsePropagate([0.05, 0.5], [0.005, 0.01]);
foreach ($plain as $i => $value) {
    check($u[$i]->value === $value && $p[$i]->value === $value, "value {$i} has the bits of the plain result");
    check($u[$i]->stdDev > 0.0 && abs($u[$i]->stdDev - $p[$i]->stdDev) <= 1e-12 * $u[$i]->stdDev, "std dev {$i}");
    check(count($p[$i]->gradient) === 2 && $u[$i]->isAvailable(), "gradient {$i}");
}
$sys = new MeasuredSdof(new Measured(12.5, 0.1), new Measured(0.05, 0.005));
$r = Dynamics::freeResponseUncertain($sys, Measured::exact(1.0), Measured::exact(0.0), new Measured(0.25, 0.01));
$q = Dynamics::freeResponse(new Sdof(12.5, 0.05), 1.0, 0.0, 0.25);
check(count($r) === 3 && $r[0]->value === $q[0] && $r[2]->value === $q[2], 'free response, uncertain');
$s = Dynamics::freeResponsePropagate([12.5, 0.05, 1.0, 0.0, 0.25], [0.1, 0.005, 0.0, 0.0, 0.01]);
check(abs($s[0]->stdDev - $r[0]->stdDev) <= 1e-12 * $r[0]->stdDev, 'free response, propagate');
$z = Dynamics::zetaFromDecayPropagate([1.0, 0.5], [0.01, 0.01], 2);
check($z[0]->value === Dynamics::zetaFromDecay(1.0, 0.5, 2), 'extra argument cycles');
$f = Dynamics::harmonicResponseF32Uncertain(new Measured(0.05, 0.005), new Measured(0.5, 0.01));
check(abs($f[0]->value - $plain[0]) < 1e-5, 'float form');
$near = Dynamics::sdofFromPeriodUncertain(new Measured(0.5, 0.4), new Measured(0.05, 0.001));
check($near[0]->note !== 0 && $near[0]->noteText !== '', 'a note with a text');
echo "uncertain ok\n";
