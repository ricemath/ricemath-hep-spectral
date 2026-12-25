package Math::RiceMath::HepSpectral::FFI;

# Internal module: it loads the C library and builds the record types.
# The public module Math::RiceMath::HepSpectral uses it. Do not use it directly.

use strict;
use warnings;

use File::Spec ();
use FFI::Platypus 2.00;
use FFI::Platypus::Record              ();
use Math::RiceMath::HepSpectral::Error ();

our $VERSION = '0.1.0';

my $FFI;
my %CLASS_OF;

sub _library_name {
    my $suffix = $^O eq 'darwin' ? 'dylib' : 'so';
    return "libricemath_hep_spectral_capi.$suffix";
}

sub _repository_root {
    my $here = File::Spec->rel2abs(__FILE__);
    my ( $volume, $dirs ) = File::Spec->splitpath($here);
    my @parts = File::Spec->splitdir($dirs);
    pop @parts while @parts && !length $parts[-1];
    splice @parts, -5;    # HepSpectral, RiceMath, Math, lib, perl
    return File::Spec->catpath( $volume, File::Spec->catdir(@parts), q{} );
}

sub library_path {
    my $from_env = $ENV{RICEMATH_HEP_SPECTRAL_LIB};
    my $default  = File::Spec->catfile( _repository_root(), 'target', 'release', _library_name() );
    return $from_env if defined $from_env && length $from_env && -f $from_env;
    return $default  if -f $default;
    my $named = defined $from_env && length $from_env ? $from_env : '(unset)';
    Math::RiceMath::HepSpectral::Error::LibraryNotFound->throw(
        reason => "C library not found: RICEMATH_HEP_SPECTRAL_LIB=$named; default path $default", );
    return;
}

# Make a record class in its own package from a list of (type, name) pairs.
sub record_class {
    my ( $name, @layout ) = @_;
    my $class = __PACKAGE__ . "::Rec::$name";
    return $CLASS_OF{$class} if $CLASS_OF{$class};
    my $ffi = ffi();
    my $made
        = eval "package $class; FFI::Platypus::Record::record_layout_1( \$ffi, \@layout ); 1";    ## no critic (ProhibitStringyEval) -- record_layout_1 reads the caller package
    die $@ if !$made;                                                                             ## no critic (RequireCarping) -- rethrow the saved error unchanged
    $CLASS_OF{$class} = $class;
    return $class;
}

sub ffi {
    return $FFI if $FFI;
    my $path = library_path();
    $FFI = FFI::Platypus->new( api => 2, lib => [$path] );
    return $FFI;
}

sub detail_class {
    ffi();
    return record_class(
        'Detail',
        sint32        => 'kind',
        'string(64)'  => 'name',
        'string(192)' => 'reason',
        size_t        => 'name_len',
        size_t        => 'reason_len',
    );
}

sub pair_class {
    my ($float) = @_;
    ffi();
    return record_class( "Pair$float", $float => 'first', $float => 'second' );
}

# Fields of one argument kind: a flat list of (type, name) pairs.
# A flat layout has the same ABI as the nested C structure.
sub fields_of {
    my ( $kind, $name, $float ) = @_;
    my %shape = (
        f    => sub { return ( $float => $name ) },
        n    => sub { return ( size_t => $name ) },
        lang => sub {
            return map { ( $float => "${name}_$_" ) } qw(location width sigma);
        },
        lim => sub {
            return (
                $float => "${name}_tolerance",
                $float => "${name}_t_max",
                size_t => "${name}_max_panels"
            );
        },
        in  => sub { return ( opaque => "${name}_data", size_t => "${name}_len" ) },
        out => sub {
            return (
                opaque => "${name}_data",
                opaque => "${name}_staging",
                size_t => "${name}_len"
            );
        },
        cb    => sub { return ( opaque => $name,       opaque => 'context' ) },
        shape => sub { return ( size_t => "${name}_0", size_t => "${name}_1" ) },
        res   => sub { return ( opaque => 'result' ) },
    );
    $shape{tri} = $shape{in};
    $shape{wk}  = $shape{in};
    $shape{ptr} = $shape{f};
    $shape{ptr} = sub { return ( opaque => $name ) };
    $shape{cb1} = $shape{cb};
    my $make = $shape{$kind} or die "unknown argument kind $kind\n";    ## no critic (RequireCarping) -- table fault
    return $make->();
}

# Bind a C function that takes one record by value and a detail pointer.
sub bind_function {
    my ( $cname, $class ) = @_;
    my $ffi = ffi();
    return $ffi->function(
        $cname => [ "record($class)", 'record(' . detail_class() . ')*' ] => 'sint32' );
}

# Make a C function pointer from a code ref that returns a pair record.
sub closure_for {
    my ( $float, $code ) = @_;
    my $ffi     = ffi();
    my $pair    = pair_class($float);
    my $type    = "($float,opaque)->record($pair)";
    my $closure = $ffi->closure($code);
    return ( $closure, $ffi->cast( $type => 'opaque', $closure ) );
}

# Make a C function pointer from a code ref that returns one float.
sub scalar_closure_for {
    my ( $float, $code ) = @_;
    my $ffi     = ffi();
    my $closure = $ffi->closure($code);
    return ( $closure, $ffi->cast( "($float,opaque)->$float" => 'opaque', $closure ) );
}

1;

__END__

=head1 NAME

Math::RiceMath::HepSpectral::FFI - internal loader of the C library

=head1 DESCRIPTION

This module is internal. It finds the C library, makes the L<FFI::Platypus>
object and builds the record types of the argument structures. Do not use it.

The library is the path in the variable C<RICEMATH_HEP_SPECTRAL_LIB>. Without
that variable, it is C<target/release/libricemath_hep_spectral_capi.so> (C<.dylib>
on macOS) under the repository root. When neither exists, the module dies with
C<Math::RiceMath::HepSpectral::Error::LibraryNotFound>.

=head1 FUNCTIONS

=over

=item library_path

The path of the C library.

=item ffi

The shared L<FFI::Platypus> object.

=item record_class

Make a record class from a list of type and name pairs.

=item detail_class

The record class of the C detail structure.

=item pair_class

The record class of a pair of floats.

=item fields_of

The record fields of one argument kind.

=item bind_function

Bind a C function by its name and the record class of its arguments.

=item closure_for

Make a C callback from a code ref.

=item scalar_closure_for

Make a C callback from a code ref that returns one float.

=back

=cut
