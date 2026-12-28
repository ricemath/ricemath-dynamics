<?php
declare(strict_types=1);

namespace RiceMath\Dynamics;

use FFI\CData;

/** The error of this package. It has the fields of the error detail of the C library. */
final class DynamicsException extends \RuntimeException
{
    private const SET_EXPECTED = 1;
    private const SET_FOUND = 2;
    private const SET_INDEX = 4;
    private const SET_EXPECTED_VALUE = 8;
    private const SET_FOUND_VALUE = 16;

    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly string $field = '',
        public readonly int $position = -1,
        public readonly string $reason = '',
        public readonly int $argumentCode = 0,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
        int $status = 0,
    ) {
        parent::__construct($message, $status);
    }

    /** Make the error of a failed call from its status code and its error detail. */
    public static function fromStatus(int $status, CData $detail): self
    {
        $kind = ErrorKind::fromStatus($status);
        $position = ($status >> 8) - 1;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $set = $detail->set;
        $text = $kind->name . ($field !== '' ? ' (' . $field . ')' : '')
            . ($reason !== '' ? ': ' . $reason : '');
        return new self(
            $kind,
            $text,
            $field,
            $position,
            $reason,
            $detail->code,
            ($set & self::SET_EXPECTED) !== 0 ? $detail->expected : null,
            ($set & self::SET_FOUND) !== 0 ? $detail->found : null,
            ($set & self::SET_INDEX) !== 0 ? $detail->index : null,
            ($set & self::SET_EXPECTED_VALUE) !== 0 ? $detail->expected_value : null,
            ($set & self::SET_FOUND_VALUE) !== 0 ? $detail->found_value : null,
            $status,
        );
    }

    /** Make the error of a list with the wrong length. */
    public static function invalidArgument(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidArgument, "InvalidArgument ({$field}): {$reason}", $field, -1, $reason);
    }

    /** Make the error of a library that cannot be loaded. */
    public static function libraryUnavailable(string $reason): self
    {
        return new self(ErrorKind::LibraryUnavailable, 'LibraryUnavailable: ' . $reason, '', -1, $reason);
    }
}
