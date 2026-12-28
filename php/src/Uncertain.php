<?php
declare(strict_types=1);

namespace RiceMath\Dynamics;

/**
 * One result with its standard deviation and its note.
 * The note is 0 when there is nothing to report. Otherwise it is kind + 256 * (input + 1):
 * kind 1 is near_limit (the result is valid), kind 2 is unavailable (value and stdDev are NaN).
 */
final readonly class Uncertain
{
    /**
     * @param list<float> $gradient the partial derivatives, one for each input (empty for the plain call)
     */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
        public array $gradient = [],
    ) {
    }

    /** Tell if the result can be used: false when the note kind is unavailable. */
    public function isAvailable(): bool
    {
        return ($this->note & 255) !== 2;
    }
}
