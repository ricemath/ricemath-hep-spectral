package main;

use strict;
use warnings;
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/lib";
use Replay ();

# The variable must be set.
{
    local $ENV{RICEMATH_HEP_SPECTRAL_RESULTS} = undef;
    my $err = dies { Replay::results_path() };
    like(
        $err,
        qr/RICEMATH_HEP_SPECTRAL_RESULTS/xms,
        'an unset variable gives a message that names it'
    );
}

is( Replay::bits_of(1.0),                  '3ff0000000000000', 'bits of a double' );
is( Replay::from_bits('3ff0000000000000'), 1.0,                'a double from its bits' );
is( Replay::bits32_of(1.0),                '3f800000',         'bits of a float' );
is( Replay::from_bits32('3f800000'),       1.0,                'a float from its bits' );

my $path = Replay::results_path();
my ( $rows, $end ) = Replay::read_results($path);
ok( defined $end, 'the file has an END line' ) or bail_out('no END line in the results file');
is( scalar @{$rows}, $end, 'the R count equals END' );
ok( $end > 0, 'the file has R lines' );

# Every function has a line, and its number is its place in the sorted list.
my @names = Replay::function_names();
my %seen  = map { $_->{name} => $_->{number} } @{$rows};
for my $k ( 0 .. $#names ) {
    is( $seen{ $names[$k] }, $k, "$names[$k] has a line with function number $k" );
}
is( [ sort keys %seen ], [@names], 'no line names an unknown function' );

# Every R line gives the same status, bits and detail.
my ( @diff, $same );
for my $row ( @{$rows} ) {
    my ( $status, $bits, $detail ) = Replay::run_row($row);
    if ( $status == $row->{status} && $bits eq $row->{results} && $detail eq $row->{detail} ) {
        $same++;
        next;
    }
    push @diff,
        "$row->{id}: want $row->{status} $row->{results} $row->{detail}, got $status $bits $detail";
}
note($_) for grep {defined} @diff[ 0 .. ( $#diff < 9 ? $#diff : 9 ) ];
note(     'replayed '
        . scalar @{$rows}
        . ' lines, same '
        . ( $same // 0 )
        . ', different '
        . scalar @diff );
is( scalar @diff, 0, 'every R line has the same status, bits and detail' );

done_testing;

1;
