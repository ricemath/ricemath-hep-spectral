package main;

use strict;
use warnings;
use Math::RiceMath::HepSpectral
    qw(langaus_mode langaus_pdf compound_poisson_scratch_len fox_wolfram beam_tune);

my $langaus = { location => 0, width => 1, sigma => 0.5 };
printf "mode: %.6f\n",  langaus_mode($langaus);
printf "pdf: %.6f\n",   langaus_pdf( 0.5, $langaus );
printf "scratch: %d\n", compound_poisson_scratch_len( 8, 3 );

my $moments = [ 0, 0, 0 ];
fox_wolfram( [ [ 1, 0, 0 ], [ -1, 0, 0 ] ], $moments );
printf "fox-wolfram: %s\n", join q{ }, map { sprintf '%.6f', $_ } @{$moments};

my $pi    = atan2( 1, 1 ) * 4;
my @turns = map { sin( 2 * $pi * 0.2 * $_ ) } 0 .. 63;
printf "tune: %.6f\n", beam_tune( \@turns, [ (0) x 64 ] );

my $bad = { location => 0, width => -1, sigma => 0 };
if ( !eval { langaus_mode($bad); 1 } ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::HepSpectral::Error') ) {
        printf "error: %s\n", $error->kind_name;
        printf "field: %s\n", $error->field;
    }
}

1;
