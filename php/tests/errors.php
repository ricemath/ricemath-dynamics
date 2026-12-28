<?php
declare(strict_types=1);

// Errors: kind, field, position and reason; the fields of the C error detail; no PHP message.
require __DIR__ . '/autoload.php';

use RiceMath\Dynamics\Dynamics;
use RiceMath\Dynamics\DynamicsException;
use RiceMath\Dynamics\ErrorKind;
use RiceMath\Dynamics\Measured;
use RiceMath\Dynamics\Sdof;

/** Return the error of a call that must fail. */
function failure(callable $call): DynamicsException
{
    try {
        $call();
    } catch (DynamicsException $e) {
        return $e;
    }
    check(false, 'the call did not fail');
}

$e = failure(static fn () => Dynamics::sdofFromPeriod(-1.0, 0.05));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'period' && $e->position === 0, 'invalid period');
check($e->reason !== '' && $e->getCode() > 0 && $e->argumentCode >= 0, 'reason and code');

$e = failure(static fn () => Dynamics::sdofFromPeriodF32(NAN, 0.05));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'period', 'float form, not finite');

$e = failure(static fn () => Dynamics::newmark(new Sdof(1.0, 0.0), 0.5, 0.25, 0.1, [], [0.0, 0.0]));
check($e->kind === ErrorKind::InvalidInput && $e->field === 'p', 'empty load list: ' . $e->getMessage());

$e = failure(static fn () => Dynamics::participation([1.0], 2, [1.0, 1.0], [1.0, 1.0]));
check($e->kind === ErrorKind::InvalidArgument && $e->field === 'm', 'wrong list length');

$e = failure(static fn () => Dynamics::modes([1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, -1.0], 2));
check($e->kind === ErrorKind::NotPositiveDefinite, 'mass matrix: ' . $e->kind->name);

$e = failure(static fn () => Dynamics::harmonicResponseUncertain(new Measured(0.05, -1.0), new Measured(0.5, 0.01)));
check($e->kind === ErrorKind::BadStdDev, 'bad std dev: ' . $e->kind->name);

$e = failure(static fn () => Dynamics::harmonicResponsePropagate([0.05, 0.5], [0.005, 0.01], [[1.0, 2.0], [2.0, 1.0]]));
check($e->kind === ErrorKind::BadCorrelation, 'bad correlation: ' . $e->kind->name);

$e = failure(static fn () => Dynamics::harmonicResponsePropagate([0.05], [0.005]));
check($e->kind === ErrorKind::InvalidArgument && $e->field === 'value', 'propagate length');

// A call after an error works: no error state is kept.
check(abs(Dynamics::sdofFromPeriod(0.5, 0.05)->omega - 4 * M_PI) < 1e-12, 'call after an error');
check(ErrorKind::fromStatus(1 + 256 * 3) === ErrorKind::InvalidInput && ErrorKind::fromStatus(99) === ErrorKind::UnknownError, 'status codes');

echo "errors ok\n";
