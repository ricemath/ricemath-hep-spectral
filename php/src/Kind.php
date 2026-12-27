<?php

declare(strict_types=1);

namespace RiceMath\HepSpectral;

/** The kind of an error. The first five values are the codes of the C library. */
enum Kind: int
{
    /** An input value breaks a rule. */
    case Invalid = 1;
    /** An input has a wrong length or shape. */
    case Length = 2;
    /** A result does not fit. */
    case Overflow = 3;
    /** A pointer is null. */
    case NullPointer = 4;
    /** The library has an internal fault. */
    case Internal = 5;
    /** The C library file did not load. */
    case Library = 6;

    /** Return the kind for a code of the C library. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code) ?? self::Internal;
    }
}
