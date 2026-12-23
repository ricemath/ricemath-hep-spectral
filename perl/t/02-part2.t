package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec;
use Math::RiceMath::HepSpectral ();

my @names = @Math::RiceMath::HepSpectral::EXPORT_OK;
ok( scalar @names >= 30, 'the functions of part 2 and their _f32 twins are exported' );

# Every exported name has POD.
my $root = -d 'perl' ? 'perl' : q{.};
my $pm   = File::Spec->catfile( $root, 'lib', 'Math', 'RiceMath', 'HepSpectral.pm' );
open my $fh, '<', $pm or bail_out("cannot open $pm: $!");
my $text = do { local $/ = undef; <$fh> };
close $fh or bail_out("cannot close $pm: $!");
for my $name (@names) {
    like( $text, qr/^=item \s \Q$name\E \(/xms, "POD for $name" );
}

my $par = { location => 1.0, width => 0.5, sigma => 0.25 };

# The float twin gives a float value near the double value.
my $pdf  = Math::RiceMath::HepSpectral::langaus_pdf( 1.5, $par );
my $pdf2 = Math::RiceMath::HepSpectral::langaus_pdf_f32( 1.5, $par );
ok( $pdf > 0, 'pdf is positive' );
is( $pdf2, unpack( 'f', pack( 'f', $pdf2 ) ), 'f32 result is a float value' );
ok( abs( $pdf2 - $pdf ) < 1e-3 * $pdf, 'f32 twin is near the f64 value' );

# Error case of the energy_loss module: a width of zero is invalid.
my $err = dies {
    Math::RiceMath::HepSpectral::langaus_pdf( 1.5, { location => 1, width => 0, sigma => 0.25 } );
};
isa_ok( $err, ['Math::RiceMath::HepSpectral::Error::Invalid'], 'invalid width' );
ok( length $err->field,  'the detail names a field' );
ok( length $err->reason, 'the detail gives a reason' );

# A die in a callback is thrown again unchanged.
my $marker = bless {}, 'My::Marker';
my $caught = dies {
    Math::RiceMath::HepSpectral::density_at(
        sub { die $marker },    ## no critic (RequireCarping) -- the test throws an object
        0.5,
        { tolerance => 1e-8, t_max => 10, max_panels => 100 }
    );
};
ref_is( $caught, $marker, 'callback exception is thrown again unchanged' );

done_testing;

1;
