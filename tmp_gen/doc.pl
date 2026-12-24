use strict;
use warnings;

sub slurp {
    my ($p) = @_;
    open my $fh, '<', $p or die "$p: $!";
    local $/;
    return scalar <$fh>;
}
my $src = slurp('perl/lib/Math/RiceMath/HepSpectral.pm');
my ($tbl) = $src =~ /my \@TABLE = \((.*?)\n\);/s;
my %spec;
my @order;
while ( $tbl =~ /\[\s*'(\w+)',\s*'([^']*)',\s*'(\w+)'\s*\]/g ) {
    $spec{$1} = [ $2, $3 ];
    push @order, $1;
}
my $pod = $src;
$pod =~ s/.*=head1 FUNCTIONS//s;
my %desc;
my @items = $pod =~ /=item (\w+)\(([^)]*)\)\n\n(.*?)\n\n/sg;
while ( my ( $n, $a, $d ) = splice @items, 0, 3 ) {
    $d =~ s/C<([^>]*)>/`$1`/g;
    $d =~ s/\n/ /g;
    $desc{$n} = $d;
}
my %kind = (
    f     => [ 'number',          'any',           'A finite real number.' ],
    n     => [ 'integer',         'count',         'A whole number, 0 or more.' ],
    lang  => [ 'hash ref',        'unit of x',     'Keys `location`, `width`, `sigma`.' ],
    lim   => [ 'hash ref',        'none',          'Keys `tolerance`, `t_max`, `max_panels`.' ],
    in    => [ 'array ref',       'as the data',   'A list of numbers. The call does not change it.' ],
    tri   => [ 'array ref',       'as the data',   'A list of `[x, y, z]` triples.' ],
    out   => [ 'array ref',       'as the data',   'The call fills it in place. Its length sets the size.' ],
    cb    => [ 'code ref',        'none',          'Takes `t`, returns the list `(re, im)`.' ],
    cb1   => [ 'code ref',        'none',          'Takes a number, returns a number.' ],
    shape => [ 'array ref',       'cells',         'Two numbers `[rows, cols]`.' ],
);
my %res = (
    f    => 'A number.',
    pair => 'A hash ref with `first` and `second`.',
    inv  => 'A hash ref with `value` and `error`.',
    quad => 'A hash ref with `value` and `std_dev`; each is a hash ref with `first` and `second`.',
    n    => 'A whole number.',
    out  => 'The first array ref that the call fills.',
);

my $script = slurp('perl/examples/example.pl');
my $output = qx{$^X -I/home/kevin/perl5/lib/perl5 -Iperl/lib perl/examples/example.pl};
die "example failed" if $?;

my $o = <<'EOT';
# Perl binding: Math::RiceMath::HepSpectral

**Languages:** [Rust](../README.md) | [C](c-api.md) | [Go](go.md) | [Python](../python/README.md) | Perl

This page tells you how to call the hep-spectral functions from Perl.
The functions compute energy-loss curves, Fox-Wolfram moments, compound Poisson
distributions, optimal filters, jet image filters, smearing, beam tune and
Wiener deconvolution. The module `Math::RiceMath::HepSpectral` calls the C
library of this repository. Each function has a twin with the suffix `_f32`
that uses 32-bit `float` numbers.

## Install

The module is not on CPAN. Use it from the repository.

1. Build the C library: `cargo build --release -p ricemath-hep-spectral-capi`.
2. Install `FFI::Platypus` (version 2.00 or later). This is the only run-time dependency.
3. Put `perl/lib` in `@INC`: `perl -Iperl/lib your_script.pl`.

The module looks for `target/release/libricemath_hep_spectral_capi.so`. To use
another file, set the environment variable `RICEMATH_HEP_SPECTRAL_LIB` to its path.
If the file is missing, the call throws `Math::RiceMath::HepSpectral::Error::LibraryNotFound`.

## Quick start

```perl
use strict;
use warnings;
use Math::RiceMath::HepSpectral qw(langaus_mode);

my $mode = langaus_mode( { location => 0, width => 1, sigma => 0.5 } );
printf "mode: %.6f\n", $mode;

# An error is an object. Catch it with eval.
if ( !eval { langaus_mode( { location => 0, width => -1, sigma => 0 } ); 1 } ) {
    printf "error: %s, field %s\n", $@->kind_name, $@->field;
}
```

The first call prints `mode: -0.102789`. The second call prints `error: invalid, field width`.

## Functions

EOT

$o .= "| Function | Float twin | Short description |\n| --- | --- | --- |\n";
for my $n (@order) {
    ( my $short = $desc{$n} ) =~ s/\..*/./;
    $o .= "| [`$n`](#$n) | `${n}_f32` | $short |\n";
}
$o .= "\n";

for my $n (@order) {
    my ( $args, $rk ) = @{ $spec{$n} };
    my @a = map { [ split /:/ ] } split q{ }, $args;
    $o .= "### `$n`\n\n";
    $o .= "**In plain words:** $desc{$n}\n\n";
    $o .= "**Call:** `$n( " . join( ', ', map { "\$$_->[0]" } @a ) . " )`. The 32-bit form is `${n}_f32`.\n\n";
    $o .= "**Inputs:**\n\n| Name | Type | Unit | Meaning | Limits |\n| --- | --- | --- | --- | --- |\n";
    for my $a (@a) {
        my ( $name, $k ) = @{$a};
        my $m = $kind{$k};
        $o .= "| `$name` | $m->[0] | $m->[1] | The argument `$name`. | $m->[2] |\n";
    }
    $o .= "\n**Result:** $res{$rk}\n\n";
    $o .= "**Errors:** `Math::RiceMath::HepSpectral::Error::Invalid` when an argument breaks a rule of the C library. "
        . "Fix: read `field` and `reason` of the error. "
        . "`::Length` when an array has the wrong length. Fix: use the length that the `_scratch_len` function or the rule gives. "
        . "A `croak` when an argument has the wrong Perl type. Fix: pass the type in the table.\n\n";
    $o .= "**Example:** See the example at the end of this page.\n\n" if $n =~ /^(langaus_mode|langaus_pdf|compound_poisson_scratch_len|fox_wolfram|beam_tune)$/;
    $o .= "**Example:** Call it like `langaus_mode` in the example at the end of this page, with the arguments of the table above.\n\n"
        if $n !~ /^(langaus_mode|langaus_pdf|compound_poisson_scratch_len|fox_wolfram|beam_tune)$/;
    $o .= "**Method:** The function calls the C function `rm_hepspectral_$n`. The Rust core does the numeric work.\n\n";
}

$o .= <<'EOT';
## Errors

A failed call throws an object of a subclass of `Math::RiceMath::HepSpectral::Error`.
Test it with `->isa`. The object has the methods `status`, `kind`, `kind_name`,
`field`, `reason`, `position` and `message`. The classes are `::Invalid` (status 1),
`::Length` (2), `::Overflow` (3), `::Null` (4) and `::Internal` (5).
`::LibraryNotFound` means that the C library is missing.
If your own callback dies, the same exception is thrown again after the C call.

## Number types

A number is a Perl number. The plain name uses `double`. The name with `_f32` uses `float`.
A result struct is a hash ref. An array that the C library writes is an array ref
that the call fills in place.

## Accuracy

The Perl binding gives the same bits, status codes and detail fields as the Rust core.
The test `perl/t/10-replay.t` replays every fixture row. See [the C API](c-api.md) for
the accuracy notes of each function.

## Release notes

The module is at the version of `Cargo.toml`. It is not on CPAN.

## Help

Read the POD of the module: `perldoc perl/lib/Math/RiceMath/HepSpectral.pm`.
Report a fault at https://justanyone.com.

## Technical notes

The binding uses FFI::Platypus records that match the C structs. Tests use `Test2::V0`.
The gate runs these steps for Perl: `perl -c` with `podchecker`, `perlcritic` at
severity 3 with `perl/.perlcriticrc`, `perltidy -st` with `perl/.perltidyrc`, and `prove -I perl/lib -r perl/t`.
Write a lint exception only as:

```perl
my $x = 1;    ## no critic (Policy::Name) -- reason
```

`perl/t/20-docs.t` keeps the example below equal to this page. `perl/t/21-dist.t` checks that
`perl Makefile.PL`, `make distcheck` and `make dist` work in a temporary copy.

### Example

The script `perl/examples/example.pl`:

EOT
$o .= "```perl\n$script```\n\n";
$o .= "<!-- expected output of perl/examples/example.pl -->\n```text\n$output```\n\n";
$o .= "---\n\nhttps://justanyone.com\n\n<!-- user-page -->\n";
open my $out, '>', 'docs/perl.md' or die;
print {$out} $o;
close $out or die;
