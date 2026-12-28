<?php
declare(strict_types=1);

namespace RiceMath\Dynamics;

/** A system with one mass: the natural angular frequency and the damping ratio. */
final readonly class Sdof
{
    public function __construct(public float $omega, public float $zeta)
    {
    }
}
