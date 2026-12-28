<?php
declare(strict_types=1);

namespace RiceMath\Dynamics;

/** A system with one mass whose frequency and damping ratio have a standard deviation. */
final readonly class MeasuredSdof
{
    public function __construct(public Measured $omega, public Measured $zeta)
    {
    }
}
