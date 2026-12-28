<?php
declare(strict_types=1);

namespace RiceMath\Dynamics;

/** The result of modes: the rising eigenvalues and the mode shapes (mode-major). */
final readonly class Modes
{
    /**
     * @param list<float> $omega2 the n eigenvalues, smallest first
     * @param list<float> $phi the n by n mode shapes, one mode after the other
     */
    public function __construct(public array $omega2, public array $phi)
    {
    }
}
