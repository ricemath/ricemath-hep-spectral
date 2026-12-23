package Replay;

use strict;
use warnings;

use Carp                        ();
use Scalar::Util                qw(blessed);
use Math::RiceMath::HepSpectral ();

our $VERSION = '0.0.0';

# The bits of a double as 16 hexadecimal digits, and back.
sub bits_of { my ($x) = @_; return sprintf '%016x', unpack 'Q<', pack 'd<', $x }
sub from_bits { my ($h) = @_; return unpack 'd<', scalar reverse pack 'H*', $h }

# The same for a float with 8 digits.
sub bits32_of { my ($x) = @_; return sprintf '%08x', unpack 'L<', pack 'f<', $x }
sub from_bits32 { my ($h) = @_; return unpack 'f<', pack 'L<', hex $h }

sub results_path {
    my $path = $ENV{RICEMATH_HEP_SPECTRAL_RESULTS};
    Carp::croak('RICEMATH_HEP_SPECTRAL_RESULTS is not set: it names the fixture results file')
        if !defined $path || !length $path;
    return $path;
}

# Returns ( \@rows, $end ). A row is a hash ref of the fields of one R line.
sub read_results {
    my ($path) = @_;
    open my $fh, '<', $path or Carp::croak("cannot open $path: $!");
    my @lines = <$fh>;
    close $fh or Carp::croak("cannot close $path: $!");
    my ( @rows, $end );
    for my $line (@lines) {
        chomp $line;
        if ( $line =~ /\AEND\s+(\d+)\z/xms ) { $end = $1; next }
        my @f = split /\t/xms, $line, -1;
        next                               if $f[0] ne 'R';
        Carp::croak("short R line: $line") if @f != 8;
        my %row;
        @row{qw(tag type number id args results status detail)} = @f;
        ( $row{name} ) = split /:/xms, $row{id};
        push @rows, \%row;
    }
    return ( \@rows, $end );
}

sub _items { my ($s) = @_; return $s eq q{-} ? () : split /,/xms, $s }

# Reads one argument of kind f (float), i (integer), t (text), s (slice).
sub _take {
    my ( $kind, $items ) = @_;
    my $first = shift @{$items};
    return from_bits($first) if $kind eq 'f';
    return substr $first, 1 if $kind eq 'i';
    return pack 'H*', substr $first, 1 if $kind eq 't';
    my $n = substr $first, 1;
    return [ map { from_bits( shift @{$items} ) } 1 .. $n ];
}

sub _triples {
    my ($v) = @_;
    return [ map { [ @{$v}[ 3 * $_ .. 3 * $_ + 2 ] ] } 0 .. $#{$v} / 3 ];
}
sub _zeros { my ($n) = @_; return [ (0) x $n ] }

sub _phi {
    my ($law) = @_;
    return sub { my ($t) = @_; return ( exp( -0.5 * $t * $t ), 0 ) }
        if $law eq 'normal';
    return sub { my ($t) = @_; return ( exp( -$t ), 0 ) }
        if $law eq 'cauchy';
    return sub { my ($t) = @_; return ( 1 / ( 1 + $t * $t ), 0 ) }
        if $law eq 'laplace';
    return sub {
        my ($t) = @_;
        my $d = ( ( 1 + $t * $t ) * ( 1 + $t * $t ) ) * ( 1 + $t * $t );
        return ( ( 1 - 3 * $t * $t ) / $d, ( 3 * $t - $t * $t * $t ) / $d );
    };
}

# One function: argument kinds (a string of letters) and the call that gives the result list.
my %CALL = (
    langaus => [
        'ff',
        sub {
            my ( $x, $s ) = @_;
            my $p = { location => 0, width => 1, sigma => $s };
            return (
                Math::RiceMath::HepSpectral::langaus_pdf( $x, $p ),
                Math::RiceMath::HepSpectral::langaus_cdf( $x, $p )
            );
        }
    ],
    fox_wolfram => [
        's',
        sub {
            my ($p) = @_;
            return @{ Math::RiceMath::HepSpectral::fox_wolfram( _triples($p), _zeros(7) ) };
        }
    ],
    smear => [
        'ffs',
        sub {
            my ( $step, $res, $d ) = @_;
            my $len = scalar @{$d};
            my $n   = Math::RiceMath::HepSpectral::smear_scratch_len( $len, $step, $res );
            return
                @{ Math::RiceMath::HepSpectral::smear( $d, $step, $res, _zeros($len), _zeros($n) )
                };
        }
    ],
    compound_poisson => [
        'fsi',
        sub {
            my ( $mean, $single, $len ) = @_;
            my $n = Math::RiceMath::HepSpectral::compound_poisson_scratch_len( $len,
                scalar @{$single} );
            return @{
                Math::RiceMath::HepSpectral::compound_poisson( $mean, $single, _zeros($len),
                    _zeros($n) )
            };
        }
    ],
    characteristic_inversion => [
        'tf',
        sub {
            my ( $law, $x ) = @_;
            my $tol    = ( $law eq 'normal' || $law eq 'cauchy' ) ? 1e-10 : 1e-7;
            my $limits = { tolerance => $tol, t_max => 1e8, max_panels => 200_000 };
            my $d      = Math::RiceMath::HepSpectral::density_at( _phi($law), $x, $limits );
            my $c      = Math::RiceMath::HepSpectral::distribution_at( _phi($law), $x, $limits );
            return ( $d->{value}, $c->{value}, $d->{error}, $c->{error} );
        }
    ],
    wiener_deconvolve => [
        'ssss',
        sub {
            my ( $data, $resp, $noise, $sig ) = @_;
            my $n = scalar @{$data};
            return @{
                Math::RiceMath::HepSpectral::wiener_deconvolve( $data, $resp, $noise, $sig,
                    _zeros($n), _zeros( 6 * $n ) )
            };
        }
    ],
    optimal_filter => [
        'sss',
        sub {
            my ( $pulse, $slope, $cov ) = @_;
            my $n = scalar @{$pulse};
            my ( $wa, $wt ) = ( _zeros($n), _zeros($n) );
            my $v = Math::RiceMath::HepSpectral::optimal_filter( $pulse, $slope, $cov, $wa, $wt,
                _zeros( $n * $n + 2 * $n ) );
            return ( @{$wa}, @{$wt}, $v->{first}, $v->{second} );
        }
    ],
    jet_image_filter => [
        'iisiis',
        sub {
            my ( $r, $c, $image, $kr, $kc, $kernel ) = @_;
            return @{
                Math::RiceMath::HepSpectral::jet_image_filter(
                    $image, [ $r, $c ],
                    $kernel,
                    [ $kr, $kc ],
                    _zeros( $r * $c ),
                    _zeros($c)
                )
            };
        }
    ],
    transverse_momentum => [
        'tf',
        sub {
            my ( $kind, $q ) = @_;
            my $f
                = $kind eq 'gauss'
                ? sub { my ($b) = @_; return exp( -$b * $b / 2 ) }
                : sub { my ($b) = @_; return 1 / ( ( 1 + $b * $b ) * sqrt( 1 + $b * $b ) ) };
            my $r = Math::RiceMath::HepSpectral::transverse_momentum( $f, $q, 0.001, 4096 );
            return ( $r->{value}, $r->{error} );
        }
    ],
    beam_tune => [
        'iff',
        sub {
            my ( $n, $phase, $tune ) = @_;
            my $tau   = 2 * 3.141592653589793;
            my @turns = map { cos( $tau * ( $tune * $_ + $phase ) ) } 0 .. $n - 1;
            return Math::RiceMath::HepSpectral::beam_tune( \@turns, _zeros($n) );
        }
    ],
);

sub function_names { my @names = sort keys %CALL; return @names }

# Runs one R line through the public subs. Returns ( $status, $result_text, $detail ).
sub run_row {
    my ($row) = @_;
    my $entry = $CALL{ $row->{name} } or Carp::croak("no public sub for $row->{name}");
    my @items = _items( $row->{args} );
    my @args  = map { _take( $_, \@items ) } split //xms, $entry->[0];
    my @got;
    my $ok = eval { @got = $entry->[1]->(@args); 1 };
    if ( !$ok ) {
        my $e = $@;
        die $e    ## no critic (RequireCarping) -- rethrow unchanged
            if !( blessed $e && $e->isa('Math::RiceMath::HepSpectral::Error') );
        return ( $e->status, q{-}, $e->field );
    }
    return ( 0, join( q{,}, map { bits_of($_) } @got ) || q{-}, q{-} );
}

1;

__END__

=head1 NAME

Replay - helpers of the fixture replay test 10-replay.t

=head1 DESCRIPTION

It reads the fixture results file, gives bit helpers (C<pack> and C<unpack>
with the little-endian codes Q, d, L and f), and maps each function name to the public
subs of Math::RiceMath::HepSpectral.

=cut
