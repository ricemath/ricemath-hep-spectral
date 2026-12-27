<?php

declare(strict_types=1);

namespace RiceMath\HepSpectral;

/** The one exception of the package. It has the fields of the C error detail. */
final class HepSpectralException extends \RuntimeException
{
    public function __construct(
        public readonly Kind $kind,
        public readonly string $argument,
        public readonly string $reason,
    ) {
        parent::__construct($argument . ': ' . $reason, $kind->value);
    }
}
