<?php

declare(strict_types=1);

require __DIR__ . '/common.php';

use RiceMath\HepSpectral\Complex;
use RiceMath\HepSpectral\HepSpectral as H;
use RiceMath\HepSpectral\HepSpectralException;
use RiceMath\HepSpectral\Kind;
use RiceMath\HepSpectral\Limits;

run_test('an error has the kind, the argument and the reason', static function (): void {
    $e = rejected(static fn () => H::smear([1, 2, 3], 0.0, 1.0));
    check($e->kind === Kind::Invalid, 'kind ' . $e->kind->name);
    check($e->argument === 'step', 'argument ' . $e->argument);
    check($e->reason !== '', 'reason');
    check($e->getMessage() === $e->argument . ': ' . $e->reason, 'message');
    check($e->getCode() === 1, 'code');
});

run_test('the errors of the C library keep their names', static function (): void {
    check(rejected(static fn () => H::langausPdf(0.0, [0, -1, 1]))->argument === 'width', 'width');
    check(rejected(static fn () => H::beamTune([1, 2]))->argument === 'turns', 'turns');
    check(rejected(static fn () => H::foxWolfram([], 7))->argument === 'momenta', 'momenta');
    check(rejected(static fn () => H::eventIsotropy([[1, 0, 0]], 0))->argument === 'ring_points', 'ring_points');
    check(rejected(static fn () => H::eventIsotropy([[1, 0, 0]], 70000, true))->argument === 'ring_points', 'f32 ring_points');
    check(rejected(static fn () => H::thrust([[1, 2]]))->kind === Kind::Length, 'thrust length');
    check(rejected(static fn () => H::densityAt(static fn (float $t) => new Complex(1.0), 0.0, new Limits(-1.0, 1.0, 10)))->argument === 'limits', 'limits');
});

run_test('a wrong length is a length error', static function (): void {
    check(rejected(static fn () => H::langausPdf(0.0, [0, 1]))->kind === Kind::Length, 'parameters');
    check(rejected(static fn () => H::foxWolfram([[1, 2]], 2))->kind === Kind::Length, 'triple');
    check(rejected(static fn () => H::jetImageFilter([1.0], [1], [1.0], [1, 1, 1]))->kind === Kind::Length, 'shape');
});

run_test('a negative count is an invalid input', static function (): void {
    check(rejected(static fn () => H::compoundPoissonScratchLen(-1, 2))->kind === Kind::Invalid, 'negative');
    check(rejected(static fn () => H::foxWolfram([[1, 0, 0]], -1))->kind === Kind::Invalid, 'moments');
});

run_test('the codes map to kinds', static function (): void {
    check(Kind::fromCode(2) === Kind::Length, 'length');
    check(Kind::fromCode(3) === Kind::Overflow, 'overflow');
    check(Kind::fromCode(4) === Kind::NullPointer, 'null');
    check(Kind::fromCode(5) === Kind::Internal, 'internal');
    check(Kind::fromCode(99) === Kind::Internal, 'unknown code');
});

run_test('an exception of a callback stops the solve and is thrown again', static function (): void {
    $boom = new RuntimeException('boom');
    $seen = null;
    try {
        H::densityAt(static function (float $t) use ($boom): Complex {
            throw $boom;
        }, 0.0);
    } catch (RuntimeException $e) {
        $seen = $e;
    }
    check($seen === $boom, 'same exception from the characteristic function');
    $seen = null;
    try {
        H::transverseMomentum(static function (float $b) use ($boom): float {
            throw $boom;
        }, 1.0, 0.01, 64);
    } catch (RuntimeException $e) {
        $seen = $e;
    }
    check($seen === $boom, 'same exception from the integrand');
});

run_test('the exception class is final and extends RuntimeException', static function (): void {
    $c = new ReflectionClass(HepSpectralException::class);
    check($c->isFinal(), 'final');
    check($c->isSubclassOf(RuntimeException::class), 'parent');
});
