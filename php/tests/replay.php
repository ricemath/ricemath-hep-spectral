<?php

declare(strict_types=1);

// Replay the data of the Java tests (tests/fixtures/) with the same tolerances.

require __DIR__ . '/common.php';

use RiceMath\HepSpectral\Complex;
use RiceMath\HepSpectral\HepSpectral as H;
use RiceMath\HepSpectral\Limits;

/** @var array<string, true> $used the C functions that a replay called */
$used = [];

/** Note the C functions of a replay. */
function used(string ...$names): void
{
    global $used;
    foreach ($names as $name) {
        $used[$name] = true;
    }
}

/** The characteristic function of a named law. */
function law(string $name, float $t): Complex
{
    return match ($name) {
        'normal' => new Complex(exp(-0.5 * $t * $t)),
        'cauchy' => new Complex(exp(-$t)),
        'laplace' => new Complex(1 / (1 + $t * $t)),
        default => (static function (float $t): Complex {
            $d = (1 + $t * $t) ** 3;

            return new Complex((1 - 3 * $t * $t) / $d, (3 * $t - $t ** 3) / $d);
        })($t),
    };
}

run_test('fox_wolfram fixtures', static function (): void {
    used('fox_wolfram');
    foreach (rows('values.tsv', 'fox_wolfram') as $r) {
        $want = numbers($r['value']);
        close(H::foxWolfram(triples(numbers($r['args'][0])), count($want)), $want, 64 * EPS, 'fox_wolfram');
    }
});

run_test('smear fixtures', static function (): void {
    used('smear', 'smear_scratch_len');
    foreach (rows('values.tsv', 'smear') as $r) {
        close(H::smear(numbers($r['args'][2]), (float) $r['args'][0], (float) $r['args'][1]), numbers($r['value']), 256 * EPS * $r['scale'], 'smear');
    }
});

run_test('langaus fixtures', static function (): void {
    used('langaus_pdf', 'langaus_cdf');
    foreach (rows('values.tsv', 'langaus') as $r) {
        $p = [0, 1, (float) $r['args'][1]];
        $x = (float) $r['args'][0];
        close([H::langausPdf($x, $p), H::langausCdf($x, $p)], numbers($r['value']), 256 * EPS * $r['scale'], 'langaus');
    }
});

run_test('compound_poisson fixtures', static function (): void {
    used('compound_poisson', 'compound_poisson_panjer', 'compound_poisson_scratch_len');
    foreach (rows('values.tsv', 'compound_poisson') as $r) {
        $want = numbers($r['value']);
        $mean = (float) $r['args'][0];
        $single = numbers($r['args'][1]);
        $limit = 256 * EPS * $r['scale'];
        close(H::compoundPoisson($mean, $single, count($want)), $want, $limit, 'fft');
        close(H::compoundPoissonPanjer($mean, $single, count($want)), $want, $limit, 'panjer');
    }
});

run_test('characteristic_inversion fixtures', static function (): void {
    used('density_at', 'distribution_at');
    foreach (rows('values.tsv', 'characteristic_inversion') as $r) {
        $name = $r['args'][0];
        $tolerance = $name === 'normal' || $name === 'cauchy' ? 1e-10 : 1e-7;
        $limits = new Limits($tolerance, 1e8, 200000);
        $x = (float) $r['args'][1];
        $phi = static fn (float $t): Complex => law($name, $t);
        $d = H::densityAt($phi, $x, $limits);
        $c = H::distributionAt($phi, $x, $limits);
        close([$d->value, $c->value], numbers($r['value']), $tolerance * $r['scale'], "inversion $name");
    }
});

run_test('transverse_momentum fixtures', static function (): void {
    used('transverse_momentum');
    foreach (rows('values.tsv', 'transverse_momentum') as $r) {
        $f = $r['args'][0] === 'gauss'
            ? static fn (float $b): float => exp(-$b * $b / 2)
            : static fn (float $b): float => 1 / ((1 + $b * $b) * sqrt(1 + $b * $b));
        $got = H::transverseMomentum($f, (float) $r['args'][1], 0.001, 4096);
        close([$got->value], [(float) $r['value']], 1e-10 * $r['scale'], 'transverse');
    }
});

run_test('wiener_deconvolve fixtures', static function (): void {
    used('wiener_deconvolve');
    foreach (rows('values.tsv', 'wiener_deconvolve') as $r) {
        $a = $r['args'];
        close(H::wienerDeconvolve(numbers($a[0]), numbers($a[1]), numbers($a[2]), numbers($a[3])), numbers($r['value']), 256 * EPS * $r['scale'], 'wiener');
    }
});

run_test('optimal_filter fixtures', static function (): void {
    used('optimal_filter');
    foreach (rows('values.tsv', 'optimal_filter') as $r) {
        $got = H::optimalFilter(numbers($r['args'][0]), numbers($r['args'][1]), numbers($r['args'][2]));
        close([...$got->amplitudeWeights, ...$got->timeWeights], numbers($r['value']), 512 * EPS * $r['scale'], 'optimal_filter');
        check($got->amplitudeVariance > 0 && $got->timeVariance > 0, 'variances');
    }
});

run_test('jet_image_filter fixtures', static function (): void {
    used('jet_image_filter');
    foreach (rows('values.tsv', 'jet_image_filter') as $r) {
        $a = $r['args'];
        $got = H::jetImageFilter(numbers($a[2]), [(int) $a[0], (int) $a[1]], numbers($a[5]), [(int) $a[3], (int) $a[4]]);
        close($got, numbers($r['value']), 64 * EPS * $r['scale'], 'jet');
    }
});

run_test('beam_tune fixtures', static function (): void {
    used('beam_tune');
    foreach (rows('values.tsv', 'beam_tune') as $r) {
        $n = (int) $r['args'][0];
        $phase = (float) $r['args'][1];
        $tune = (float) $r['value'];
        $turns = [];
        for ($j = 0; $j < $n; $j++) {
            $turns[] = cos(2 * M_PI * ($tune * $j + $phase));
        }
        close([H::beamTune($turns)], [$tune], max(32 * EPS, 1e-6) * $r['scale'], 'beam_tune');
    }
});

/**
 * Event shape rows of one function; a row with an error checks the field name of the error.
 *
 * @return list<array{args: list<string>, value: string, scale: float}>
 */
function shape_rows(string $name): array
{
    $out = [];
    foreach (fixture_rows('event_shapes.tsv') as $c) {
        if ($c[0] !== $name) {
            continue;
        }
        if ($c[2] === '') {
            $out[] = ['args' => explode(';', $c[1]), 'value' => $c[3], 'scale' => (float) $c[4]];
            continue;
        }
        $args = explode(';', $c[1]);
        $field = explode(':', $c[2])[1];
        $m = triples(numbers($args[0]));
        $got = match ($name) {
            'thrust' => rejected(static fn () => H::thrust($m))->argument,
            'tensors' => rejected(static fn () => H::sphericity($m))->argument,
            default => rejected(static fn () => H::eventIsotropy($m, (int) $args[1]))->argument,
        };
        check($got === $field, "event shape error row of $name: $got vs $field");
        if ($name === 'tensors') {
            check(rejected(static fn () => H::linearTensor($m))->argument === $field, 'linear tensor error row');
        }
    }

    return $out;
}

run_test('event shape fixtures, double and float', static function (): void {
    used('thrust', 'thrust_u', 'sphericity', 'sphericity_u', 'linear_tensor', 'linear_tensor_u', 'event_isotropy', 'event_isotropy_work_len');
    $tol = 256 * EPS;
    $tolF = 256 * EPS32;
    $zero = static fn (array $m): array => array_map(static fn (array $row): array => [0.0, 0.0, 0.0], $m);
    foreach (shape_rows('thrust') as $r) {
        $m = triples(numbers($r['args'][0]));
        $want = numbers($r['value']);
        foreach ([[false, $tol], [true, $tolF]] as [$single, $limit]) {
            $t = H::thrust($m, $single);
            close([$t->thrust, $t->major, $t->minor], $want, $limit, 'thrust' . ($single ? ' f32' : ''));
        }
        $t = H::thrust($m);
        $u = H::thrustU($m, $zero($m));
        check($u->value->thrust === $t->thrust && $u->stdDev === 0.0, 'thrustU');
    }
    foreach (shape_rows('tensors') as $r) {
        $m = triples(numbers($r['args'][0]));
        $v = numbers($r['value']);
        $s = H::sphericity($m);
        $l = H::linearTensor($m);
        $got = [$s->sphericity, $s->aplanarity, $l->c, $l->d, ...$s->eigenvalues, ...$l->eigenvalues];
        close($got, $v, $tol, 'tensors');
        $su = H::sphericityU($m, $zero($m));
        $lu = H::linearTensorU($m, $zero($m));
        check($su->value->sphericity === $s->sphericity && $su->stdDev->first === 0.0, 'sphericityU');
        check($lu->value->c === $l->c && $lu->stdDev->second === 0.0, 'linearTensorU');
        $sf = H::sphericity($m, true);
        close([$sf->sphericity, $sf->aplanarity], [$v[0], $v[1]], $tolF, 'sphericity f32');
    }
    foreach (shape_rows('event_isotropy') as $r) {
        $m = triples(numbers($r['args'][0]));
        $ring = (int) $r['args'][1];
        $want = numbers($r['value']);
        check(H::eventIsotropyWorkLen(count($m)) === 2 * count($m), 'work len');
        close([H::eventIsotropy($m, $ring)], $want, 1024 * EPS, 'event_isotropy');
        close([H::eventIsotropy($m, $ring, true)], $want, 1024 * EPS32, 'event_isotropy f32');
    }
});

run_test('float forms agree with the double forms', static function (): void {
    used('smear_f32', 'langaus_pdf_f32', 'density_at_f32', 'smear_u_f32');
    $d = [0.1, 0.5, 1.0, 0.5, 0.1];
    $a = H::smear($d, 1.0, 0.7);
    $b = H::smear($d, 1.0, 0.7, true);
    foreach ($a as $i => $v) {
        check(abs($v - $b[$i]) < 1e-5, "smear f32 $i");
    }
    $pdf = H::langausPdf(1.0, [0, 1, 0.5]);
    check(abs($pdf - H::langausPdf(1.0, [0, 1, 0.5], true)) < 1e-5, 'langaus f32');
    $i32 = H::densityAt(static fn (float $t): Complex => new Complex(exp(-$t)), 0.0, new Limits(1e-4, 1e4, 20000), true);
    check(abs($i32->value - 1 / M_PI) < 1e-3, "density f32 {$i32->value}");
    $u = H::smearU($d, [0.01], 1.0, 0.7, true);
    check(count($u->value) === 5 && count($u->stdDev) === 5, 'smearU f32');
});

run_test('uncertainty forms', static function (): void {
    used('smear_u', 'apply_filter_u', 'langaus_pdf_u', 'compound_poisson_u', 'fox_wolfram_u', 'beam_tune_u', 'apply_filter');
    $u = H::smearU([1.0], [0.2], 1.0, 0.0);
    check($u->value[0] === 1.0 && abs($u->stdDev[0] - 0.2) < 1e-15, 'smearU');
    $q = H::applyFilterU([2.0], [1.0], [0.5], [0.0]);
    check($q->value->first === 2.0 && $q->value->second === 1.0 && $q->stdDev->first === 0.0, 'applyFilterU');
    $p = H::langausPdfU(1.0, [0, 1, 0.5], [0, 0, 0]);
    check($p->first === H::langausPdf(1.0, [0, 1, 0.5]) && $p->second === 0.0, 'langausPdfU');
    $cp = H::compoundPoissonU(1.0, [0.0, 1.0], 0.0, [0.0], 3);
    check(count($cp->stdDev) === 3, 'compoundPoissonU');
    $fw = H::foxWolframU([[1, 0, 0]], [[0, 0, 0]], 2);
    check($fw->value[0] === 1.0 && $fw->stdDev[0] === 0.0, 'foxWolframU');
    check(H::compoundPoissonScratchLen(3, 2) >= 0, 'scratch length');
    check(H::beamTuneU([1, 0, -1, 0, 1, 0, -1, 0], [0.0])->second >= 0, 'beamTuneU');
    $af = H::applyFilter([2.0], [1.0], [0.5]);
    check($af->first === 2.0, 'applyFilter');
});

// A function with no replay data is named here with the reason. It is not a failure.
$header = file_get_contents(root() . '/capi/include/ricemath_hep_spectral.h');
check($header !== false, 'header');
foreach (header_functions($header) as $symbol) {
    $base = str_ends_with($symbol, '_f32') ? substr($symbol, 0, -4) : $symbol;
    if (!isset($used[$base]) && !isset($used[$symbol])) {
        echo "NO-REPLAY-DATA $symbol: no row in tests/fixtures, and the Java tests replay no data for it\n";
    }
}
