<?php

declare(strict_types=1);

namespace RiceMath\HepSpectral;

/** Builds the argument struct of one C call, runs the call, and reads the results. */
final class Call
{
    private \FFI $ffi;
    private object $args;
    private string $type;
    private string $symbol;
    /** @var array<string, \FFI\CData> */
    private array $buffers = [];
    /** @var list<mixed> */
    private array $keep = [];
    private ?\Throwable $failure = null;

    private function __construct(private string $name, string $struct, private bool $single)
    {
        $this->ffi = Library::ffi();
        $this->type = $single ? 'float' : 'double';
        $this->symbol = 'rm_hepspectral_' . $name . ($single ? '_f32' : '');
        $this->args = $this->ffi->new($struct . ($single ? '32' : '64'));
    }

    /** Start a call: the C function name without prefix, and the struct name without the width. */
    public static function to(string $name, string $struct, bool $single): self
    {
        return new self($name, $struct, $single);
    }

    /** Check that a count is not negative and return it. */
    public static function count(string $argument, int $value): int
    {
        if ($value < 0) {
            throw new HepSpectralException(Kind::Invalid, $argument, 'must not be negative');
        }

        return $value;
    }

    /** Set a number field. */
    public function real(string $field, float $value): self
    {
        $this->args->{$field} = $value;

        return $this;
    }

    /** Set a size field. */
    public function size(string $field, int $value): self
    {
        $this->args->{$field} = self::count($field, $value);

        return $this;
    }

    /** @param list<float|int> $values */
    private function array(array $values, string $shape = ''): \FFI\CData
    {
        $n = max(count($values), 1);
        $buffer = $this->ffi->new($this->type . '[' . $n . ']' . $shape);

        return $buffer;
    }

    /**
     * Set an input vector field.
     *
     * @param list<float|int> $values
     */
    public function vec(string $field, array $values): self
    {
        $buffer = $this->array($values);
        $i = 0;
        foreach ($values as $v) {
            $buffer[$i++] = (float) $v;
        }
        $this->keep[] = $buffer;
        $this->args->{$field}->data = $this->ffi->cast('const ' . $this->type . ' *', $buffer);
        $this->args->{$field}->len = count($values);

        return $this;
    }

    /**
     * Set a list of triples (three components for each particle).
     *
     * @param list<list<float|int>> $values
     */
    public function tri(string $field, array $values): self
    {
        $n = max(count($values), 1);
        $buffer = $this->ffi->new($this->type . '[' . $n . '][3]');
        $i = 0;
        foreach ($values as $row) {
            if (count($row) !== 3) {
                throw new HepSpectralException(Kind::Length, $field, 'each item needs three components');
            }
            for ($j = 0; $j < 3; $j++) {
                $buffer[$i][$j] = (float) $row[$j];
            }
            $i++;
        }
        $this->keep[] = $buffer;
        $this->args->{$field}->data = $this->ffi->cast('const ' . $this->type . ' (*)[3]', $buffer);
        $this->args->{$field}->len = count($values);

        return $this;
    }

    /** Set an output field with a buffer of $length values and a staging buffer. */
    public function out(string $field, int $length): self
    {
        $length = self::count($field, $length);
        $buffer = $this->ffi->new($this->type . '[' . max($length, 1) . ']');
        $staging = $this->ffi->new($this->type . '[' . max($length, 1) . ']');
        $this->buffers[$field] = $buffer;
        $this->keep[] = $staging;
        $this->args->{$field}->data = $this->ffi->cast($this->type . ' *', $buffer);
        $this->args->{$field}->staging = $this->ffi->cast($this->type . ' *', $staging);
        $this->args->{$field}->len = $length;

        return $this;
    }

    /** Set a pointer field (a result slot or a work space) with $length values. */
    public function slot(string $field, int $length): self
    {
        $buffer = $this->ffi->new($this->type . '[' . max($length, 1) . ']');
        $this->buffers[$field] = $buffer;
        $this->args->{$field} = $this->ffi->cast($this->type . ' *', $buffer);

        return $this;
    }

    /** Set a result field that holds one size_t. */
    public function sizeResult(): self
    {
        $buffer = $this->ffi->new('size_t[1]');
        $this->buffers['result'] = $buffer;
        $this->args->result = $this->ffi->cast('size_t *', $buffer);

        return $this;
    }

    /**
     * Set the three parameters of a Langaus field.
     *
     * @param list<float|int> $values location, width and sigma
     */
    public function langaus(string $field, array $values): self
    {
        if (count($values) !== 3) {
            throw new HepSpectralException(Kind::Length, $field, 'needs three values: location, width, sigma');
        }
        [$this->args->{$field}->location, $this->args->{$field}->width, $this->args->{$field}->sigma]
            = [(float) $values[0], (float) $values[1], (float) $values[2]];

        return $this;
    }

    /**
     * Set a shape field with two sizes.
     *
     * @param list<int> $shape
     */
    public function shape(string $field, array $shape): self
    {
        if (count($shape) !== 2) {
            throw new HepSpectralException(Kind::Length, $field, 'needs two values');
        }
        $this->args->{$field}[0] = self::count($field, $shape[0]);
        $this->args->{$field}[1] = self::count($field, $shape[1]);

        return $this;
    }

    /** Set the limits field. */
    public function limits(Limits $limits): self
    {
        $this->args->limits->tolerance = $limits->tolerance;
        $this->args->limits->t_max = $limits->tMax;
        $this->args->limits->max_panels = self::count('limits', $limits->maxPanels);

        return $this;
    }

    /** Set a callback field. A PHP exception in the callback stops the solve and is thrown again. */
    public function callback(string $field, callable $fn, bool $complex): self
    {
        $nan = NAN;
        $ffi = $this->ffi;
        $pair = $this->single ? 'Pair32' : 'Pair64';
        $this->args->{$field} = function (float $x, mixed $context) use ($fn, $complex, $nan, $ffi, $pair) {
            $value = $nan;
            $imag = $nan;
            if ($this->failure === null) {
                try {
                    $got = $fn($x);
                    $value = $complex ? $got->re : (float) $got;
                    $imag = $complex ? $got->im : $nan;
                } catch (\Throwable $e) {
                    $this->failure = $e;
                }
            }
            if (!$complex) {
                return $value;
            }
            $r = $ffi->new($pair);
            $r->first = $value;
            $r->second = $imag;

            return $r;
        };
        $this->args->context = null;

        return $this;
    }

    /** Run the call. Throw the exception of the callback, or the error of the library. */
    public function run(): self
    {
        $detail = $this->ffi->new('Detail');
        $symbol = $this->symbol;
        $code = $this->ffi->{$symbol}($this->args, \FFI::addr($detail));
        if ($code !== 0) {
            if ($this->failure !== null) {
                throw $this->failure;
            }
            $argument = \FFI::string($detail->name, min($detail->name_len, 64));
            $reason = \FFI::string($detail->reason, min($detail->reason_len, 192));
            throw new HepSpectralException(Kind::fromCode($code), $argument, $reason);
        }
        if ($this->failure !== null) {
            throw $this->failure;
        }

        return $this;
    }

    /**
     * Read the first values of a buffer.
     *
     * @return list<float>
     */
    public function read(string $field, ?int $length = null): array
    {
        $length ??= (int) $this->args->{$field}->len;
        $list = [];
        for ($i = 0; $i < $length; $i++) {
            $list[] = (float) $this->buffers[$field][$i];
        }

        return $list;
    }

    /** Read one size from the result of a size call. */
    public function readSize(): int
    {
        return (int) $this->buffers['result'][0];
    }

    /** The name of the C function without its prefix. */
    public function name(): string
    {
        return $this->name;
    }
}
