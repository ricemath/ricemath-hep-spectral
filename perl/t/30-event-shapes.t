package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec;
use Math::RiceMath::HepSpectral qw(
    thrust thrust_u sphericity sphericity_u linear_tensor linear_tensor_u
    event_isotropy_work_len event_isotropy
    thrust_f32 event_isotropy_f32
);

# The reference rows come from tests/fixtures/event_shapes.tsv (read in place).
my $root = -d 'perl' ? q{.} : File::Spec->catdir( File::Spec->updir );
my $path = File::Spec->catfile( $root, 'tests', 'fixtures', 'event_shapes.tsv' );
open my $fh, '<', $path or bail_out("cannot open $path: $!");
my @lines = <$fh>;
close $fh or bail_out("cannot close $path: $!");
splice @lines, 0, 2;

sub _triples {
    my (@v) = @_;
    my @t;
    push @t, [ splice @v, 0, 3 ] while @v;
    return \@t;
}

sub _near {
    my ( $got, $want, $label ) = @_;
    my $eps = 2**-52;
    ok( abs( $got - $want ) <= 1024 * $eps, $label ) or diag("got $got, want $want");
    return;
}

for my $line (@lines) {
    chomp $line;
    my ( $name, $args, $error, $value ) = split /\t/xms, $line;
    if ($error) {
        my ( $flat, $ring ) = split /;/xms, $args;
        my $m = _triples( split /,/xms, $flat );
        if ( $name eq 'thrust' ) {
            ok( dies { thrust( $m, [ (0) x 12 ] ) }, 'thrust error row' );
        }
        elsif ( $name eq 'tensors' ) {
            ok( dies { sphericity( $m, [ (0) x 5 ] ) },    'sphericity error row' );
            ok( dies { linear_tensor( $m, [ (0) x 5 ] ) }, 'linear tensor error row' );
        }
        else {
            ok( dies { event_isotropy( $m, $ring, [ (0) x ( 2 * @{$m} ) ], [0] ) },
                'isotropy error row' );
        }
        next;
    }
    my @want = split /,/xms, $value;
    if ( $name eq 'thrust' ) {
        my $out = [ (0) x 12 ];
        thrust( _triples( split /,/xms, $args ), $out );
        _near( $out->[$_], $want[ $_ / 4 ], "thrust shape $_" ) for 0, 4, 8;
    }
    elsif ( $name eq 'tensors' ) {
        my $m = _triples( split /,/xms, $args );
        my ( $s, $l ) = ( [ (0) x 5 ], [ (0) x 5 ] );
        sphericity( $m, $s );
        linear_tensor( $m, $l );
        my @got = ( @{$s}[ 0, 1 ], @{$l}[ 0, 1 ], @{$s}[ 2 .. 4 ], @{$l}[ 2 .. 4 ] );
        _near( $got[$_], $want[$_], "tensor value $_" ) for 0 .. 9;
    }
    else {
        my ( $flat, $ring ) = split /;/xms, $args;
        my $m    = _triples( split /,/xms, $flat );
        my $work = [ (0) x event_isotropy_work_len( scalar @{$m} ) ];
        my $out  = [0];
        event_isotropy( $m, $ring, $work, $out );
        _near( $out->[0], $want[0], 'event isotropy' );
    }
}

is( event_isotropy_work_len(5), 10, 'the work length is 2 for each particle' );

my $m = [ [ 1, 0, 0 ], [ -1, 0, 0 ] ];
my $z = [ [ 0, 0, 0 ], [  0, 0, 0 ] ];
my ( $o, $sd ) = ( [ (0) x 12 ], [0] );
thrust_u( $m, $z, $o, $sd );
is( $sd->[0], 0, 'zero uncertainty gives zero thrust uncertainty' );
my ( $s5, $s2 ) = ( [ (0) x 5 ], [ 0, 0 ] );
sphericity_u( $m, $z, $s5, $s2 );
linear_tensor_u( $m, $z, $s5, $s2 );
is( $s2, [ 0, 0 ], 'zero uncertainty gives zero C and D uncertainty' );

my $f32 = [ (0) x 12 ];
thrust_f32( $m, $f32 );
is( $f32->[0], 1, 'the float form works' );

# One invalid input: no momenta.
ok( dies { thrust( [], [ (0) x 12 ] ) },                       'thrust with no momenta throws' );
ok( dies { event_isotropy_f32( $m, 0, [ 0, 0, 0, 0 ], [0] ) }, 'ring_points 0 throws' );

done_testing;

1;
