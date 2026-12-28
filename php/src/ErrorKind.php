<?php
declare(strict_types=1);

namespace RiceMath\Dynamics;

/** The kind of an error. The numbers 1 to 10 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case Unstable = 2;
    case NotPositiveDefinite = 3;
    case NotConverged = 4;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;
    case BadStdDev = 8;
    case BadCorrelation = 9;
    case Unavailable = 10;
    /** A list has the wrong length, so the library was not called. */
    case InvalidArgument = 100;
    /** The C library could not be loaded. */
    case LibraryUnavailable = 101;

    /** Return the kind of a status code of the C library. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status & 255) ?? self::UnknownError;
    }
}
