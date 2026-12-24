package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec;
use Math::RiceMath::HepSpectral ();

my $NS    = 'Math::RiceMath::HepSpectral';
my @names = @Math::RiceMath::HepSpectral::EXPORT_OK;
is( scalar @names, 74, 'thirty-seven functions and thirty-seven _f32 twins are exported' );

# Every exported name has POD.
my $root = -d 'perl' ? 'perl' : q{.};
my $pm   = File::Spec->catfile( $root, 'lib', 'Math', 'RiceMath', 'HepSpectral.pm' );
open my $fh, '<', $pm or bail_out("cannot open $pm: $!");
my $text = do { local $/ = undef; <$fh> };
close $fh or bail_out("cannot close $pm: $!");
for my $name (@names) {
    like( $text, qr/^=item \s \Q$name\E \(/xms, "POD for $name" );
}

# The expected bits come from one run of the Rust functions of the C library
# (f64 as 16 hex digits, f32 as 8 hex digits for each value, in call order).
# The input k of the second run is 2; the input k of the first run is 1.
my %EXPECT = (
    'beam_tune/1'       => '3fd3d551dad4eed5',
    'beam_tune/2'       => '3fd84e7b63716f8a',
    'beam_tune_f32/1'   => '3e9eaa8f',
    'beam_tune_f32/2'   => '3ec273db',
    'beam_tune_u/1'     => '3fd3d551dad4eed53f2b010cb6183c64',
    'beam_tune_u/2'     => '3fd84e7b63716f8a3f2b314c73f400ce',
    'beam_tune_u_f32/1' => '3e9eaa8f39580866',
    'beam_tune_u_f32/2' => '3ec273db39598a63',
    'fox_wolfram_u/1'   =>
        '3ff00000000000003fe0ecc4e6ee41d23fcc56b13b15b0183fd3a13f1a77b27f3c51e26152b3584c3f964b44e18f77f53f94f2d30a9ee13e3fa14dff66ba4d22',
    'fox_wolfram_u/2' =>
        '3ff00000000000003fe4090212aecdda3fcef1dffeb15ef23fc34f343e32d7243c55783cf6acb3983f93612a30b6f26c3f976ef2ca8877483f9612cc0c1f5d71',
    'fox_wolfram_u_f32/1' => '3f7fffff3f0766273e62b5883e9d09f7319c5dee3cb25a273ca796983d0a6ff9',
    'fox_wolfram_u_f32/2' => '3f8000003f20480f3e778efc3e1a79a0314423093c9b09513cbb77943cb0965e',
    'jet_image_filter/1'  =>
        '3fea6666666666663fecccccccccccce3fef3333333333333ffe66666666666640000000000000004000cccccccccccc40003333333333334000cccccccccccd4001666666666666',
    'jet_image_filter/2' =>
        '3ffa6666666666663ffcccccccccccce3fff333333333333400e66666666666640100000000000004010cccccccccccc40103333333333334010cccccccccccd4011666666666666',
    'jet_image_filter_f32/1' =>
        '3f5333343f6666663f79999a3ff3333240000001400666664001999a40066666400b3333',
    'jet_image_filter_f32/2' =>
        '3fd333343fe666663ff9999a4073333240800001408666664081999a40866666408b3333',
    'jet_image_filter_u/1' =>
        '3fea6666666666663fecccccccccccce3fef3333333333333ffe66666666666640000000000000004000cccccccccccc40003333333333334000cccccccccccd40016666666666663f8c0b1bee5a6d843f8c0b1bee5a6d843f8c0b1bee5a6d843f8eb851eb851eb83f8eb851eb851eb83f8eb851eb851eb83f8c0b1bee5a6d843f8c0b1bee5a6d843f8c0b1bee5a6d84',
    'jet_image_filter_u/2' =>
        '3ffa6666666666663ffcccccccccccce3fff333333333333400e66666666666640100000000000004010cccccccccccc40103333333333334010cccccccccccd40116666666666663f8c0b1bee5a6d843f8c0b1bee5a6d843f8c0b1bee5a6d843f8eb851eb851eb83f8eb851eb851eb83f8eb851eb851eb83f8c0b1bee5a6d843f8c0b1bee5a6d843f8c0b1bee5a6d84',
    'jet_image_filter_u_f32/1' =>
        '3f5333343f6666663f79999a3ff3333240000001400666664001999a40066666400b33333c6058df3c6058df3c6058df3c75c28f3c75c28f3c75c28f3c6058e03c6058e03c6058e0',
    'jet_image_filter_u_f32/2' =>
        '3fd333343fe666663ff9999a4073333240800001408666664081999a40866666408b33333c6058df3c6058df3c6058df3c75c28f3c75c28f3c75c28f3c6058e03c6058e03c6058e0',
    'smear/1' =>
        '3fe5fe3cbb5670523ff8d4164d19d27b400421c2c1d3364e4007a3d51b32882e400421c2c1d3364e3ff8d4164d19d27c3fe5fe3cbb5670543fcb6e3e07c4c877',
    'smear/2' =>
        '3ff5fe3cbb5670524008d4164d19d27b401421c2c1d3364e4017a3d51b32882e401421c2c1d3364e4008d4164d19d27c3ff5fe3cbb5670543fdb6e3e07c4c877',
    'smear_f32/1'    => '3f2ff1e53fc6a0b240210e16403d1ea840210e163fc6a0b33f2ff1e73e5b71fa',
    'smear_f32/2'    => '3faff1e54046a0b240a10e1640bd1ea840a10e164046a0b33faff1e73edb71fa',
    'smear_kernel/1' =>
        '3fcffffffffffff73ff40000000000004008000000000000401000000000000040080000000000003ff40000000000003fd00000000000063ca61f78a9abaa59',
    'smear_kernel/2' =>
        '3fdffffffffffff7400400000000000040180000000000004020000000000000401800000000000040040000000000003fe00000000000063cb61f78a9abaa59',
    'smear_kernel_f32/1' => '3e7ffff93f9ffffe4040000040800000404000003fa000003e80000232ec835e',
    'smear_kernel_f32/2' => '3efffff9401ffffe40c000004100000040c00000402000003f000002336c835e',
    'smear_kernel_scratch_len/1'     => '0000000000000040',
    'smear_kernel_scratch_len/2'     => '0000000000000080',
    'smear_kernel_scratch_len_f32/1' => '0000000000000040',
    'smear_kernel_scratch_len_f32/2' => '0000000000000080',
    'smear_kernel_u/1'               =>
        '3fcffffffffffff73ff40000000000004008000000000000401000000000000040080000000000003ff40000000000003fd00000000000063ca61f78a9abaa593fac9f25c5bfedda3faf5a7cecdb684b3faf5a7cecdb684b3faf5a7cecdb684b3faf5a7cecdb684b3faf5a7cecdb684b3faf5a7cecdb684b3fac9f25c5bfedda',
    'smear_kernel_u/2' =>
        '3fdffffffffffff7400400000000000040180000000000004020000000000000401800000000000040040000000000003fe00000000000063cb61f78a9abaa593fac9f25c5bfedda3faf5a7cecdb684b3faf5a7cecdb684b3faf5a7cecdb684b3faf5a7cecdb684b3faf5a7cecdb684b3faf5a7cecdb684b3fac9f25c5bfedda',
    'smear_kernel_u_f32/1' =>
        '3e7ffff93f9ffffe4040000040800000404000003fa000003e80000232ec835e3d64f92e3d7ad3e73d7ad3e73d7ad3e83d7ad3e83d7ad3e83d7ad3e83d64f92f',
    'smear_kernel_u_f32/2' =>
        '3efffff9401ffffe40c000004100000040c00000402000003f000002336c835e3d64f92e3d7ad3e73d7ad3e73d7ad3e83d7ad3e83d7ad3e83d7ad3e83d64f92f',
    'smear_scratch_len/1'     => '0000000000000080',
    'smear_scratch_len/2'     => '0000000000000100',
    'smear_scratch_len_f32/1' => '0000000000000080',
    'smear_scratch_len_f32/2' => '0000000000000100',
    'smear_u/1'               =>
        '3fe5fe3cbb5670523ff8d4164d19d27b400421c2c1d3364e4007a3d51b32882e400421c2c1d3364e3ff8d4164d19d27c3fe5fe3cbb5670543fcb6e3e07c4c8773fa33fd139c1c4a93fa652cef22c55073fa6ef3bbb2d873f3fa6fb427ea0b0633fa6fb427ea0b0633fa6ef3bbb2d873f3fa652cef22c55073fa33fd139c1c4a8',
    'smear_u/2' =>
        '3ff5fe3cbb5670524008d4164d19d27b401421c2c1d3364e4017a3d51b32882e401421c2c1d3364e4008d4164d19d27c3ff5fe3cbb5670543fdb6e3e07c4c8773fa33fd139c1c4a93fa652cef22c55073fa6ef3bbb2d873f3fa6fb427ea0b0633fa6fb427ea0b0633fa6ef3bbb2d873f3fa652cef22c55073fa33fd139c1c4a8',
    'smear_u_f32/1' =>
        '3f2ff1e53fc6a0b240210e16403d1ea840210e163fc6a0b33f2ff1e73e5b71fa3d19fe8a3d3296773d3779de3d37da143d37da143d3779de3d3296783d19fe8a',
    'smear_u_f32/2' =>
        '3faff1e54046a0b240a10e1640bd1ea840a10e164046a0b33faff1e73edb71fa3d19fe8a3d3296773d3779de3d37da143d37da143d3779de3d3296783d19fe8a',
    'transverse_momentum/1'     => '3f2250dca5ddf5a73fc5d8be4a0cfbfb',
    'transverse_momentum/2'     => '3f101ca6d6e69c3b3fa030dc58a10982',
    'transverse_momentum_f32/1' => '3915ac9f3e2ec5f3',
    'transverse_momentum_f32/2' => '38852bfe3d0186e4',
    'wiener_deconvolve/1'       =>
        '3feee1712cae34403ff815fcb2c4ada63fffd5613a41c7053fe3f2ed8faf8afc3fc81374f8e6cee2bfcfaabb20023e2c3fb34ba4f3b835503f9b4d93b999b3c0',
    'wiener_deconvolve/2' =>
        '3ffee1712cae3440400815fcb2c4ada6400fd5613a41c7053ff3f2ed8faf8afc3fd81374f8e6cee2bfdfaabb20023e2c3fc34ba4f3b835503fab4d93b999b3c0',
    'wiener_deconvolve_f32/1' => '3f770b8b3fc0afe53ffeab0a3f1f976a3e409ba4be7d55d83d9a5d203cda6cb0',
    'wiener_deconvolve_f32/2' => '3ff70b8b4040afe5407eab0a3f9f976a3ec09ba4befd55d83e1a5d203d5a6cb0',
    'wiener_deconvolve_u/1'   =>
        '3feee1712cae34403ff815fcb2c4ada63fffd5613a41c7053fe3f2ed8faf8afc3fc81374f8e6cee2bfcfaabb20023e2c3fb34ba4f3b835503f9b4d93b999b3c03fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f276126',
    'wiener_deconvolve_u/2' =>
        '3ffee1712cae3440400815fcb2c4ada6400fd5613a41c7053ff3f2ed8faf8afc3fd81374f8e6cee2bfdfaabb20023e2c3fc34ba4f3b835503fab4d93b999b3c03fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f2761263fbc55d29f276126',
    'wiener_deconvolve_u_f32/1' =>
        '3f770b8b3fc0afe53ffeab0a3f1f976a3e409ba4be7d55d83d9a5d203cda6cb03de2ae963de2ae963de2ae963de2ae963de2ae963de2ae963de2ae963de2ae96',
    'wiener_deconvolve_u_f32/2' =>
        '3ff70b8b4040afe5407eab0a3f9f976a3ec09ba4befd55d83e1a5d203d5a6cb03de2ae963de2ae963de2ae963de2ae963de2ae963de2ae963de2ae963de2ae96',
);

sub _flat {
    my (@items) = @_;
    my @out;
    for my $v (@items) {
        if ( ref $v eq 'HASH' ) {
            push @out, _flat( map { $v->{$_} } sort keys %{$v} );
        }
        elsif ( ref $v eq 'ARRAY' ) { push @out, _flat( @{$v} ) }
        else                        { push @out, $v }
    }
    return @out;
}

sub _zeros { my ($n) = @_; return [ (0) x $n ] }

sub _sub_of {
    my ( $name, $f32 ) = @_;
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- the test looks up the public subs by name
    return \&{ "${NS}::$name" . ( $f32 ? '_f32' : q{} ) };
}

# Each case builds its input from k and returns the values of the call.
my %CASE = (
    jet_image_filter => sub {
        my ( $f, $k ) = @_;
        my @kernel = ( 0.25, 0.5, 0.25, 0.5, 1, 0.5, 0.25, 0.5, 0.25 );
        my $out    = _zeros(9);
        $f->( [ map { $k * $_ / 10 } 1 .. 9 ], [ 3, 3 ], \@kernel, [ 3, 3 ], $out, _zeros(3) );
        return @{$out};
    },
    jet_image_filter_u => sub {
        my ( $f, $k ) = @_;
        my @kernel = ( 0.25, 0.5, 0.25, 0.5, 1, 0.5, 0.25, 0.5, 0.25 );
        my ( $out, $sd ) = ( _zeros(9), _zeros(9) );
        $f->(
            [ map { $k * $_ / 10 } 1 .. 9 ],
            [ (0.01) x 9 ],
            [ 3, 3 ],
            \@kernel, [ 3, 3 ],
            $out,     $sd, _zeros(9)
        );
        return ( @{$out}, @{$sd} );
    },
    fox_wolfram_u => sub {
        my ( $f, $k ) = @_;
        my @p = ( [ 1, 2, 3 ], [ -1, 0.5, 2 ], [ 0.3, -2, $k ] );
        my ( $out, $sd ) = ( _zeros(4), _zeros(4) );
        $f->( \@p, [ ( [ 0.1, 0.1, 0.1 ] ) x 3 ], $out, $sd );
        return ( @{$out}, @{$sd} );
    },
    smear_scratch_len        => sub { my ( $f, $k ) = @_; return $f->( 8 * $k, 0.5, 0.7 ) },
    smear_kernel_scratch_len => sub { my ( $f, $k ) = @_; return $f->( 8 * $k, 3 ) },
    smear                    => sub {
        my ( $f, $k ) = @_;
        my $out = _zeros(8);
        $f->( [ map { $k * $_ } 0, 1, 3, 5, 3, 1, 0, 0 ], 0.5, 0.7, $out, _zeros(128) );
        return @{$out};
    },
    smear_kernel => sub {
        my ( $f, $k ) = @_;
        my $out = _zeros(8);
        $f->( [ map { $k * $_ } 0, 1, 3, 5, 3, 1, 0, 0 ], [ 0.25, 0.5, 0.25 ], $out, _zeros(64) );
        return @{$out};
    },
    smear_u => sub {
        my ( $f,   $k )  = @_;
        my ( $out, $sd ) = ( _zeros(8), _zeros(8) );
        $f->(
            [ map { $k * $_ } 0, 1, 3, 5, 3, 1, 0, 0 ],
            [ (0.1) x 8 ],
            0.5, 0.7, $out, $sd, _zeros(128)
        );
        return ( @{$out}, @{$sd} );
    },
    smear_kernel_u => sub {
        my ( $f,   $k )  = @_;
        my ( $out, $sd ) = ( _zeros(8), _zeros(8) );
        $f->(
            [ map { $k * $_ } 0, 1, 3, 5, 3, 1, 0, 0 ],
            [ (0.1) x 8 ],
            [ 0.25, 0.5, 0.25 ],
            $out, $sd, _zeros(64)
        );
        return ( @{$out}, @{$sd} );
    },
    transverse_momentum => sub {
        my ( $f, $k ) = @_;
        return _flat( $f->( sub { exp( -$_[0] ) }, 1.5 * $k, 0.1, 20 ) );
    },
    beam_tune => sub {
        my ( $f, $k ) = @_;
        return $f->( [ map { sin( 2 * 3.14159265358979 * 0.31 * $k * $_ ) } 0 .. 15 ], _zeros(16) );
    },
    beam_tune_u => sub {
        my ( $f, $k ) = @_;
        return _flat(
            $f->(
                [ map { sin( 2 * 3.14159265358979 * 0.31 * $k * $_ ) } 0 .. 15 ],
                [ (0.01) x 16 ],
                _zeros(16)
            )
        );
    },
    wiener_deconvolve => sub {
        my ( $f, $k ) = @_;
        my $out = _zeros(8);
        $f->(
            [ map { $k * $_ } 1, 2,   3,    2, 1, 0, 0, 0 ],
            [ 1,                 0.5, 0.25, 0, 0, 0, 0, 0 ],
            [ (0.01) x 8 ],
            [ (1) x 8 ],
            $out, _zeros(48)
        );
        return @{$out};
    },
    wiener_deconvolve_u => sub {
        my ( $f,   $k )  = @_;
        my ( $out, $sd ) = ( _zeros(8), _zeros(8) );
        $f->(
            [ map { $k * $_ } 1, 2,   3,    2, 1, 0, 0, 0 ],
            [ 1,                 0.5, 0.25, 0, 0, 0, 0, 0 ],
            [ (0.01) x 8 ],
            [ (1) x 8 ],
            [ (0.1) x 8 ],
            $out, $sd, _zeros(64)
        );
        return ( @{$out}, @{$sd} );
    },
);

# A size_t result is an integer: its bits are 8 bytes big-endian.
my %COUNT = map { $_ => 1 } qw(smear_scratch_len smear_kernel_scratch_len);

for my $name ( sort keys %CASE ) {
    for my $f32 ( 0, 1 ) {
        for my $k ( 1, 2 ) {
            my $label = "$name" . ( $f32 ? '_f32' : q{} ) . "/$k";
            my @got   = $CASE{$name}->( _sub_of( $name, $f32 ), $k );
            my $hex   = unpack 'H*', pack( $COUNT{$name} ? 'J>*' : $f32 ? 'f>*' : 'd>*', @got );
            is( $hex, $EXPECT{$label} // 'missing', "$label bits" ) or diag("GOT $label $hex");
        }
    }
}

# One error case per module: the class and the fields of the C detail.
my %ERROR = (
    image => [
        sub {
            _sub_of( 'jet_image_filter', 0 )
                ->( [ (1) x 9 ], [ 3, 3 ], [ (1) x 4 ], [ 3, 3 ], _zeros(9), _zeros(3) );
        },
        'Length',
        'kernel',
    ],
    smear => [
        sub { _sub_of( 'smear', 0 )->( [ (1) x 8 ], 0, 0.7, _zeros(8), _zeros(128) ) },
        'Invalid',
        'step',
    ],
    transverse => [
        sub {
            _sub_of( 'transverse_momentum', 0 )->( sub {1}, 0, 0.1, 20 );
        },
        'Invalid',
        'q',
    ],
    tune => [
        sub { _sub_of( 'beam_tune', 0 )->( [ 1, 2 ], _zeros(2) ) },
        'Invalid',
        'turns',
    ],
    waveform => [
        sub {
            _sub_of( 'wiener_deconvolve', 0 )
                ->( [ (1) x 8 ], [ (1) x 8 ], [ (1) x 8 ], [ (1) x 8 ], _zeros(8), _zeros(3) );
        },
        'Length',
        'scratch',
    ],
);
for my $module ( sort keys %ERROR ) {
    my ( $code, $class, $field ) = @{ $ERROR{$module} };
    my $err = dies { $code->() };
    isa_ok( $err, ["${NS}::Error::$class"], "$module error class" );
    is( $err->field, $field, "$module error field" );
    ok( length $err->reason, "$module error reason" );
    isnt( $err->status, 0, "$module error status" );
}

# A die in the integrand is thrown again unchanged; the call does not unwind.
my $marker  = bless {}, 'My::Marker';
my $thrower = sub { die $marker };                                                        ## no critic (RequireCarping) -- the test throws an object
my $caught  = dies { _sub_of( 'transverse_momentum', 0 )->( $thrower, 1.5, 0.1, 20 ) };
ref_is( $caught, $marker, 'integrand exception is thrown again unchanged' );

done_testing;

1;
