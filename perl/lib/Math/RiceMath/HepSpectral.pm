package Math::RiceMath::HepSpectral;

use strict;
use warnings;

use Carp ();
use Exporter 'import';
use FFI::Platypus::Buffer              qw(scalar_to_pointer);
use Math::RiceMath::HepSpectral::Error ();
use Math::RiceMath::HepSpectral::FFI   ();

our $VERSION   = '0.0.0';
our @EXPORT_OK = ();

# One line for each public function: name, argument kinds, kind of result.
# Argument kinds: f float, n size_t, lang Langaus, lim limits, in array,
# tri array of triples, out array that the call fills, cb callback.
my @TABLE = (
    [ 'langaus_pdf',                  'x:f parameters:lang',                  'f' ],
    [ 'langaus_cdf',                  'x:f parameters:lang',                  'f' ],
    [ 'langaus_pdf_u',                'x:f parameters:lang std_dev:lang',     'pair' ],
    [ 'langaus_cdf_u',                'x:f parameters:lang std_dev:lang',     'pair' ],
    [ 'langaus_mode',                 'parameters:lang',                      'f' ],
    [ 'fox_wolfram',                  'momenta:tri out:out',                  'out' ],
    [ 'density_at',                   'phi:cb x:f limits:lim',                'inv' ],
    [ 'distribution_at',              'phi:cb x:f limits:lim',                'inv' ],
    [ 'compound_poisson_scratch_len', 'n:n single_len:n',                     'n' ],
    [ 'compound_poisson',             'mean:f single:in out:out scratch:out', 'out' ],
    [ 'compound_poisson_panjer',      'mean:f single:in out:out',             'out' ],
    [   'compound_poisson_u',
        'mean:f single:in std_mean:f std_single:in out:out out_std_dev:out scratch:out', 'out'
    ],
    [   'optimal_filter',
        'pulse:in slope:in covariance:in amplitude_weights:out time_weights:out work:out', 'pair'
    ],
    [   'jet_image_filter',
        'image:in shape:shape kernel:in kernel_shape:shape out:out scratch:out', 'out'
    ],
    [   'jet_image_filter_u',
        'image:in std_dev:in shape:shape kernel:in kernel_shape:shape out:out out_std_dev:out scratch:out',
        'out'
    ],
    [ 'fox_wolfram_u',            'momenta:tri std_dev:tri out:out out_std_dev:out',    'out' ],
    [ 'smear_scratch_len',        'n:n step:f resolution:f',                            'n' ],
    [ 'smear_kernel_scratch_len', 'n:n kernel_len:n',                                   'n' ],
    [ 'smear',                    'density:in step:f resolution:f out:out scratch:out', 'out' ],
    [ 'smear_kernel',             'density:in kernel:in out:out scratch:out',           'out' ],
    [   'smear_u',
        'density:in std_dev:in step:f resolution:f out:out out_std_dev:out scratch:out', 'out'
    ],
    [   'smear_kernel_u', 'density:in std_dev:in kernel:in out:out out_std_dev:out scratch:out',
        'out'
    ],
    [ 'transverse_momentum', 'f:cb1 q:f step:f terms:n',     'inv' ],
    [ 'beam_tune',           'turns:in work:out',            'f' ],
    [ 'beam_tune_u',         'turns:in std_dev:in work:out', 'pair' ],
    [   'wiener_deconvolve',
        'data:in response:in noise_power:in signal_power:in out:out scratch:out', 'out'
    ],
    [   'wiener_deconvolve_u',
        'data:in response:in noise_power:in signal_power:in std_dev:in out:out out_std_dev:out scratch:out',
        'out'
    ],
    [ 'thrust',                  'momenta:tri out:ptr',                                        'out' ],
    [ 'thrust_u',                'momenta:tri std_dev:tri out:ptr out_std_dev:ptr',            'out' ],
    [ 'sphericity',              'momenta:tri out:ptr',                                        'out' ],
    [ 'sphericity_u',            'momenta:tri std_dev:tri out:ptr out_std_dev:ptr',            'out' ],
    [ 'linear_tensor',           'momenta:tri out:ptr',                                        'out' ],
    [ 'linear_tensor_u',         'momenta:tri std_dev:tri out:ptr out_std_dev:ptr',            'out' ],
    [ 'event_isotropy_work_len', 'particles:n',                                                'n' ],
    [ 'event_isotropy',          'momenta:tri ring_points:n work:wk out:ptr',                  'out' ],
    [ 'apply_filter',            'samples:in amplitude_weights:in time_weights:in',            'pair' ],
    [ 'apply_filter_u', 'samples:in amplitude_weights:in time_weights:in std_dev:in', 'quad' ],
);

my %PACK = ( double => [ 'd', 8 ], float => [ 'f', 4 ] );

sub _call_context {
    my ($float) = @_;
    return {
        float  => $float,
        fmt    => $PACK{$float}[0],
        fields => {},
        keep   => [],
        post   => [],
        out    => []
    };
}

sub _zero_buffer {
    my ( $ctx, $count ) = @_;
    my $buf = pack( "$ctx->{fmt}*", (0) x $count );
    push @{ $ctx->{keep} }, \$buf;
    return \$buf;
}

sub _pointer_of {
    my ( $ctx, $buffer ) = @_;
    return 0 if !length ${$buffer};
    return scalar_to_pointer( ${$buffer} );
}

sub _need {
    my ( $name, $value, $type ) = @_;
    Carp::croak("argument $name must be a $type") if ref $value ne $type;
    return $value;
}

sub _put_float {
    my ( $ctx, $name, $value ) = @_;
    Carp::croak("argument $name must be a number") if !defined $value || ref $value;
    $ctx->{fields}{$name} = $value;
    return;
}

sub _put_hash {
    my ( $ctx, $name, $value, @keys ) = @_;
    _need( $name, $value, 'HASH' );
    for my $key (@keys) {
        _put_float( $ctx, "${name}_$key", $value->{$key} );
    }
    return;
}

sub _put_shape {
    my ( $ctx, $name, $value ) = @_;
    _need( $name, $value, 'ARRAY' );
    Carp::croak("argument $name must have two numbers") if @{$value} != 2;
    $ctx->{fields}{"${name}_0"} = $value->[0];
    $ctx->{fields}{"${name}_1"} = $value->[1];
    return;
}

sub _put_integrand {
    my ( $ctx, $name, $value ) = @_;
    _need( $name, $value, 'CODE' );
    my $nan  = 9**9**9 - 9**9**9;
    my $code = sub {
        my ($t) = @_;
        return $nan if defined $ctx->{saved};
        my $result;
        my $ok = do {
            local $@ = undef;
            my $good = eval { $result = $value->($t); 1 };
            $ctx->{saved} = $@ if !$good;
            $good;
        };
        return $ok ? $result : $nan;
    };
    my ( $closure, $address )
        = Math::RiceMath::HepSpectral::FFI::scalar_closure_for( $ctx->{float}, $code );
    push @{ $ctx->{keep} }, $closure;
    $ctx->{fields}{$name} = $address;
    $ctx->{fields}{context} = 0;
    return;
}

sub _put_in {
    my ( $ctx, $name, $value, $width ) = @_;
    _need( $name, $value, 'ARRAY' );
    my @flat = $width ? map { @{ _need( $name, $_, 'ARRAY' ) } } @{$value} : @{$value};
    my $buf  = pack( "$ctx->{fmt}*", @flat );
    push @{ $ctx->{keep} }, \$buf;
    $ctx->{fields}{"${name}_data"} = _pointer_of( $ctx, \$buf );
    $ctx->{fields}{"${name}_len"}  = scalar @{$value};
    return;
}

sub _put_out {
    my ( $ctx, $name, $value ) = @_;
    _need( $name, $value, 'ARRAY' );
    my $count   = scalar @{$value};
    my $data    = _zero_buffer( $ctx, $count );
    my $staging = _zero_buffer( $ctx, $count );
    $ctx->{fields}{"${name}_data"}    = _pointer_of( $ctx, $data );
    $ctx->{fields}{"${name}_staging"} = _pointer_of( $ctx, $staging );
    $ctx->{fields}{"${name}_len"}     = $count;
    push @{ $ctx->{out} },  $value;
    push @{ $ctx->{post} }, sub { @{$value} = unpack( "$ctx->{fmt}*", ${$data} ) };
    return;
}

# A caller array that the C call fills through a bare pointer (no length field).
sub _put_ptr {
    my ( $ctx, $name, $value ) = @_;
    _need( $name, $value, 'ARRAY' );
    my $data = _zero_buffer( $ctx, scalar @{$value} );
    $ctx->{fields}{$name} = _pointer_of( $ctx, $data );
    push @{ $ctx->{out} },  $value;
    push @{ $ctx->{post} }, sub { @{$value} = unpack( "$ctx->{fmt}*", ${$data} ) };
    return;
}

# A scratch array with a length field; the caller does not read it back.
sub _put_work {
    my ( $ctx, $name, $value ) = @_;
    _need( $name, $value, 'ARRAY' );
    my $data = _zero_buffer( $ctx, scalar @{$value} );
    $ctx->{fields}{"${name}_data"} = _pointer_of( $ctx, $data );
    $ctx->{fields}{"${name}_len"}  = scalar @{$value};
    return;
}

sub _put_callback {
    my ( $ctx, $name, $value ) = @_;
    _need( $name, $value, 'CODE' );
    my $pair = Math::RiceMath::HepSpectral::FFI::pair_class( $ctx->{float} );
    my $nan  = 9**9**9 - 9**9**9;
    my $code = sub {
        my ($t) = @_;
        return $pair->new( first => $nan, second => $nan ) if defined $ctx->{saved};
        my @pair;
        my $done = do {
            local $@ = undef;
            my $ok = eval { @pair = $value->($t); 1 };
            $ctx->{saved} = $@ if !$ok;
            $ok;
        };
        return $pair->new( first => $nan,     second => $nan ) if !$done || @pair != 2;
        return $pair->new( first => $pair[0], second => $pair[1] );
    };
    my ( $closure, $address )
        = Math::RiceMath::HepSpectral::FFI::closure_for( $ctx->{float}, $code );
    push @{ $ctx->{keep} }, $closure;
    $ctx->{fields}{$name} = $address;
    $ctx->{fields}{context} = 0;
    return;
}

my %PUT = (
    f     => \&_put_float,
    n     => \&_put_float,
    lang  => sub { _put_hash( @_[ 0 .. 2 ], qw(location width sigma) ) },
    lim   => sub { _put_hash( @_[ 0 .. 2 ], qw(tolerance t_max max_panels) ) },
    in    => sub { _put_in( @_[ 0 .. 2 ], 0 ) },
    tri   => sub { _put_in( @_[ 0 .. 2 ], 1 ) },
    out   => \&_put_out,
    ptr   => \&_put_ptr,
    wk    => \&_put_work,
    cb    => \&_put_callback,
    cb1   => \&_put_integrand,
    shape => \&_put_shape,
);

# Result buffer sizes in units of the float size, and how to read them.
sub _result_buffer {
    my ( $ctx, $kind ) = @_;
    return if $kind eq 'out';
    my %count = ( f => 1, pair => 2, inv => 2, quad => 4, n => 0 );
    my $bytes = $kind eq 'n' ? 8 : $count{$kind} * $PACK{ $ctx->{float} }[1];
    my $buf   = "\0" x $bytes;
    push @{ $ctx->{keep} }, \$buf;
    $ctx->{fields}{result} = scalar_to_pointer($buf);
    return \$buf;
}

sub _read_result {
    my ( $ctx, $kind, $buf ) = @_;
    return $ctx->{out}[0]         if $kind eq 'out';
    return unpack( 'J', ${$buf} ) if $kind eq 'n';
    my @v = unpack( "$ctx->{fmt}*", ${$buf} );
    return $v[0] if $kind eq 'f';
    return { first => $v[0], second => $v[1] } if $kind eq 'pair';
    return { value => $v[0], error  => $v[1] } if $kind eq 'inv';
    return {
        value   => { first => $v[0], second => $v[1] },
        std_dev => { first => $v[2], second => $v[3] },
    };
}

sub _text {
    my ($raw) = @_;
    $raw //= q{};
    $raw =~ s/\0.*//xms;
    return $raw;
}

sub _throw_status {
    my ( $status, $detail ) = @_;
    my $class = Math::RiceMath::HepSpectral::Error->class_of_status($status);
    $class->throw(
        status     => $status,
        kind       => $detail->kind,
        field      => _text( $detail->name ),
        reason     => _text( $detail->reason ),
        name_len   => $detail->name_len,
        reason_len => $detail->reason_len,
    );
    return;
}

sub _invoke {
    my ( $spec, $float,   $args )        = @_;
    my ( $name, $argspec, $result_kind ) = @{$spec};
    my @arg_defs = map { [ split /:/xms ] } split q{ }, $argspec;
    Carp::croak( "$name needs " . scalar(@arg_defs) . ' arguments' ) if @{$args} != @arg_defs;

    my $ctx = _call_context($float);
    my @layout;
    for my $i ( 0 .. $#arg_defs ) {
        my ( $arg, $kind ) = @{ $arg_defs[$i] };
        $PUT{$kind}->( $ctx, $arg, $args->[$i] );
        push @layout, Math::RiceMath::HepSpectral::FFI::fields_of( $kind, $arg, $float );
    }
    my $buf = _result_buffer( $ctx, $result_kind );
    push @layout, Math::RiceMath::HepSpectral::FFI::fields_of( 'res', 'result', $float ) if $buf;

    my $suffix = $float eq 'float' ? '_f32' : q{};
    my $cname  = "rm_hepspectral_$name$suffix";
    my $class  = Math::RiceMath::HepSpectral::FFI::record_class( "$name$suffix", @layout );
    my $fn     = Math::RiceMath::HepSpectral::FFI::bind_function( $cname, $class );
    my $detail = Math::RiceMath::HepSpectral::FFI::detail_class()->new;
    my $status = $fn->call( $class->new( %{ $ctx->{fields} } ), $detail );

    die $ctx->{saved}                 if defined $ctx->{saved};    ## no critic (RequireCarping) -- rethrow unchanged
    _throw_status( $status, $detail ) if $status != 0;
    $_->() for @{ $ctx->{post} };
    return _read_result( $ctx, $result_kind, $buf );
}

for my $spec (@TABLE) {
    for my $float (qw(double float)) {
        my $public = $spec->[0] . ( $float eq 'float' ? '_f32' : q{} );
        my $entry  = $spec;
        my $type   = $float;
        no strict 'refs';    ## no critic (ProhibitNoStrict) -- the public subs come from one table
        *{$public} = sub { return _invoke( $entry, $type, [@_] ) };
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::HepSpectral - Perl binding of the hep-spectral C library

=head1 SYNOPSIS

    use Math::RiceMath::HepSpectral qw(langaus_mode);
    my $mode = langaus_mode( { location => 0, width => 1, sigma => 0.5 } );

=head1 DESCRIPTION

This module binds the C library of the hep-spectral crate with L<FFI::Platypus>.
Each function has an C<_f32> twin that uses C<float>. A result struct is a hash ref.
An array that the C library writes is an array ref: the call fills it in place.

=head1 FUNCTIONS

=over

=item langaus_pdf(x, parameters)

Returns the Landau-Gauss density at C<x> (a number). C<parameters> is a hash ref with C<location>, C<width> and C<sigma>.

=item langaus_pdf_f32(x, parameters)

The C<float> form of C<langaus_pdf>.

=item langaus_cdf(x, parameters)

Returns the Landau-Gauss distribution at C<x>.

=item langaus_cdf_f32(x, parameters)

The C<float> form of C<langaus_cdf>.

=item langaus_pdf_u(x, parameters, std_dev)

Returns the density with its standard uncertainty. C<std_dev> is a hash ref like C<parameters>. It returns a hash ref with C<first> (value) and C<second> (uncertainty).

=item langaus_pdf_u_f32(x, parameters, std_dev)

The C<float> form of C<langaus_pdf_u>.

=item langaus_cdf_u(x, parameters, std_dev)

Returns the distribution with its standard uncertainty, as C<langaus_pdf_u>.

=item langaus_cdf_u_f32(x, parameters, std_dev)

The C<float> form of C<langaus_cdf_u>.

=item langaus_mode(parameters)

Returns the coordinate of the density maximum.

=item langaus_mode_f32(parameters)

The C<float> form of C<langaus_mode>.

=item fox_wolfram(momenta, out)

Returns the normalized Fox-Wolfram moments. C<momenta> is an array ref of C<[px, py, pz]> triples. C<out> is an array ref that the call fills in place; its length is the number of moments. It returns C<out>.

=item fox_wolfram_f32(momenta, out)

The C<float> form of C<fox_wolfram>.

=item thrust(momenta, out)

Returns the thrust event shape. C<momenta> is an array ref of C<[px, py, pz]> triples in one unit. C<out> is an array ref of 12 items that the call fills in place: thrust, axis (3), major, major axis (3), minor, minor axis (3). It returns C<out>. The shapes have no unit. More than 24 particles, no particles or a non-finite value throw an error.

=item thrust_f32(momenta, out)

The C<float> form of C<thrust>.

=item thrust_u(momenta, std_dev, out, out_std_dev)

As C<thrust>, with one C<[px, py, pz]> uncertainty triple for each momentum. C<out_std_dev> has one item: the uncertainty of the thrust.

=item thrust_u_f32(momenta, std_dev, out, out_std_dev)

The C<float> form of C<thrust_u>.

=item sphericity(momenta, out)

Returns sphericity and aplanarity. C<out> has 5 items: sphericity, aplanarity and the three eigenvalues.

=item sphericity_f32(momenta, out)

The C<float> form of C<sphericity>.

=item sphericity_u(momenta, std_dev, out, out_std_dev)

As C<sphericity>. C<out_std_dev> has 2 items: the uncertainties of sphericity and aplanarity.

=item sphericity_u_f32(momenta, std_dev, out, out_std_dev)

The C<float> form of C<sphericity_u>.

=item linear_tensor(momenta, out)

Returns the linear tensor values C and D. C<out> has 5 items: C, D and the three eigenvalues.

=item linear_tensor_f32(momenta, out)

The C<float> form of C<linear_tensor>.

=item linear_tensor_u(momenta, std_dev, out, out_std_dev)

As C<linear_tensor>. C<out_std_dev> has 2 items: the uncertainties of C and D.

=item linear_tensor_u_f32(momenta, std_dev, out, out_std_dev)

The C<float> form of C<linear_tensor_u>.

=item event_isotropy_work_len(particles)

Returns the number of work items that C<event_isotropy> needs (2 for each particle).

=item event_isotropy_work_len_f32(particles)

The C<float> form of C<event_isotropy_work_len>.

=item event_isotropy(momenta, ring_points, work, out)

Returns the event isotropy in radians, in the transverse plane, against a ring of C<ring_points> equal weights (1 to 65536). C<work> is an array ref with C<event_isotropy_work_len> items. C<out> is an array ref of one item that the call fills.

=item event_isotropy_f32(momenta, ring_points, work, out)

The C<float> form of C<event_isotropy>.

=item density_at(phi, x, limits)

Returns the density at C<x> by Fourier inversion. C<phi> is a code ref: it takes C<t> and returns the list C<(re, im)> of the characteristic function. C<limits> is a hash ref with C<tolerance>, C<t_max> and C<max_panels>. It returns a hash ref with C<value> and C<error>. When C<phi> dies, the exception is thrown again after the C call.

=item density_at_f32(phi, x, limits)

The C<float> form of C<density_at>.

=item distribution_at(phi, x, limits)

Returns the distribution at C<x>, as C<density_at>.

=item distribution_at_f32(phi, x, limits)

The C<float> form of C<distribution_at>.

=item compound_poisson_scratch_len(n, single_len)

Returns the number of scratch elements that C<compound_poisson> needs.

=item compound_poisson_scratch_len_f32(n, single_len)

The C<float> form of C<compound_poisson_scratch_len>.

=item compound_poisson(mean, single, out, scratch)

Returns the compound Poisson distribution by FFT. C<single>, C<out> and C<scratch> are array refs; the call fills C<out> in place and returns it.

=item compound_poisson_f32(mean, single, out, scratch)

The C<float> form of C<compound_poisson>.

=item compound_poisson_panjer(mean, single, out)

Returns the compound Poisson distribution by the Panjer recursion. The call fills C<out> in place and returns it.

=item compound_poisson_panjer_f32(mean, single, out)

The C<float> form of C<compound_poisson_panjer>.

=item compound_poisson_u(mean, single, std_mean, std_single, out, out_std_dev, scratch)

Returns as C<compound_poisson> with standard uncertainties. The call fills C<out> and C<out_std_dev> in place.

=item compound_poisson_u_f32(mean, single, std_mean, std_single, out, out_std_dev, scratch)

The C<float> form of C<compound_poisson_u>.

=item optimal_filter(pulse, slope, covariance, amplitude_weights, time_weights, work)

Returns the optimal filter weights. The call fills C<amplitude_weights> and C<time_weights> in place and returns a hash ref with C<first> and C<second>.

=item optimal_filter_f32(pulse, slope, covariance, amplitude_weights, time_weights, work)

The C<float> form of C<optimal_filter>.

=item apply_filter(samples, amplitude_weights, time_weights)

Returns the amplitude and the time shift of C<samples>, as a hash ref with C<first> and C<second>.

=item apply_filter_f32(samples, amplitude_weights, time_weights)

The C<float> form of C<apply_filter>.

=item apply_filter_u(samples, amplitude_weights, time_weights, std_dev)

Returns as C<apply_filter> with uncertainties. It returns a hash ref with C<value> and C<std_dev>, each a hash ref with C<first> and C<second>.

=item apply_filter_u_f32(samples, amplitude_weights, time_weights, std_dev)

The C<float> form of C<apply_filter_u>.

=item jet_image_filter(image, shape, kernel, kernel_shape, out, scratch)

Filters a jet image with a kernel. C<shape> and C<kernel_shape> are array refs C<[rows, cols]>. The call fills C<out> in place and returns it.

=item jet_image_filter_f32(image, shape, kernel, kernel_shape, out, scratch)

The C<float> form of C<jet_image_filter>.

=item jet_image_filter_u(image, std_dev, shape, kernel, kernel_shape, out, out_std_dev, scratch)

Filters as C<jet_image_filter> with standard uncertainties. The call fills C<out> and C<out_std_dev> in place.

=item jet_image_filter_u_f32(image, std_dev, shape, kernel, kernel_shape, out, out_std_dev, scratch)

The C<float> form of C<jet_image_filter_u>.

=item fox_wolfram_u(momenta, std_dev, out, out_std_dev)

Returns the Fox-Wolfram moments with standard uncertainties. The call fills C<out> and C<out_std_dev> in place.

=item fox_wolfram_u_f32(momenta, std_dev, out, out_std_dev)

The C<float> form of C<fox_wolfram_u>.

=item smear_scratch_len(n, step, resolution)

Returns the number of scratch elements that C<smear> needs.

=item smear_scratch_len_f32(n, step, resolution)

The C<float> form of C<smear_scratch_len>.

=item smear_kernel_scratch_len(n, kernel_len)

Returns the number of scratch elements that C<smear_kernel> needs.

=item smear_kernel_scratch_len_f32(n, kernel_len)

The C<float> form of C<smear_kernel_scratch_len>.

=item smear(density, step, resolution, out, scratch)

Smears a density with a Gaussian resolution. The call fills C<out> in place and returns it.

=item smear_f32(density, step, resolution, out, scratch)

The C<float> form of C<smear>.

=item smear_kernel(density, kernel, out, scratch)

Smears a density with a kernel. The call fills C<out> in place and returns it.

=item smear_kernel_f32(density, kernel, out, scratch)

The C<float> form of C<smear_kernel>.

=item smear_u(density, std_dev, step, resolution, out, out_std_dev, scratch)

Smears as C<smear> with standard uncertainties. The call fills C<out> and C<out_std_dev>.

=item smear_u_f32(density, std_dev, step, resolution, out, out_std_dev, scratch)

The C<float> form of C<smear_u>.

=item smear_kernel_u(density, std_dev, kernel, out, out_std_dev, scratch)

Smears as C<smear_kernel> with standard uncertainties. The call fills C<out> and C<out_std_dev>.

=item smear_kernel_u_f32(density, std_dev, kernel, out, out_std_dev, scratch)

The C<float> form of C<smear_kernel_u>.

=item transverse_momentum(f, q, step, terms)

Returns the transverse momentum transform at C<q>. C<f> is a code ref that takes a number and returns a number. It returns a hash ref with C<value> and C<error>. When C<f> dies, the exception is thrown again after the C call.

=item transverse_momentum_f32(f, q, step, terms)

The C<float> form of C<transverse_momentum>.

=item beam_tune(turns, work)

Returns the beam tune from turn-by-turn samples. C<work> is a scratch array ref of the same length as C<turns>.

=item beam_tune_f32(turns, work)

The C<float> form of C<beam_tune>.

=item beam_tune_u(turns, std_dev, work)

Returns the beam tune with its uncertainty, as a hash ref with C<first> and C<second>.

=item beam_tune_u_f32(turns, std_dev, work)

The C<float> form of C<beam_tune_u>.

=item wiener_deconvolve(data, response, noise_power, signal_power, out, scratch)

Returns the Wiener deconvolution of C<data>. The call fills C<out> in place and returns it.

=item wiener_deconvolve_f32(data, response, noise_power, signal_power, out, scratch)

The C<float> form of C<wiener_deconvolve>.

=item wiener_deconvolve_u(data, response, noise_power, signal_power, std_dev, out, out_std_dev, scratch)

Deconvolves as C<wiener_deconvolve> with standard uncertainties. The call fills C<out> and C<out_std_dev>.

=item wiener_deconvolve_u_f32(data, response, noise_power, signal_power, std_dev, out, out_std_dev, scratch)

The C<float> form of C<wiener_deconvolve_u>.

=back

=head1 ERRORS

A function throws an object of a class below C<Math::RiceMath::HepSpectral::Error>
when the C library returns a non-zero status. The classes are C<Invalid>, C<Length>,
C<Overflow>, C<Null> and C<Internal>. The object has C<status>, C<kind>, C<kind_name>,
C<field> and C<reason>. When the C library is missing, the class is C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
