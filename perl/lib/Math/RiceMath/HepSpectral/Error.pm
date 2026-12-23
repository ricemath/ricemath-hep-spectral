package Math::RiceMath::HepSpectral::Error;

use strict;
use warnings;

use overload
    q{""}    => \&message,
    q{bool}  => sub {1},
    fallback => 1;

our $VERSION = '0.0.0';

my %KIND_CLASS = (
    1 => 'Invalid',
    2 => 'Length',
    3 => 'Overflow',
    4 => 'Null',
    5 => 'Internal',
);

for my $suffix ( values %KIND_CLASS, 'LibraryNotFound' ) {
    no strict 'refs';    ## no critic (ProhibitNoStrict) -- the subclass list is made from one table
    @{ __PACKAGE__ . "::${suffix}::ISA" } = (__PACKAGE__);
}

sub class_of_status {
    my ( $class, $status ) = @_;
    my $suffix = $KIND_CLASS{ $status // 0 } // 'Internal';
    return __PACKAGE__ . "::$suffix";
}

sub new {
    my ( $class, %args ) = @_;
    my %self = (
        status   => 0,
        kind     => 0,
        field    => q{},
        reason   => q{},
        position => undef,
        %args,
    );
    $self{kind_name} //= lc( ( split /::/xms, $class )[-1] );
    return bless \%self, $class;
}

sub throw {
    my ( $class, %args ) = @_;
    die $class->new(%args);    ## no critic (RequireCarping) -- the object is the exception
}

for my $name (qw(status kind kind_name field reason position)) {
    no strict 'refs';          ## no critic (ProhibitNoStrict) -- accessors are made from one list
    *{ __PACKAGE__ . "::$name" } = sub { my ($self) = @_; return $self->{$name} };
}

sub message {
    my ($self) = @_;
    my $text = $self->{kind_name};
    $text .= ": $self->{field}"  if length $self->{field};
    $text .= ": $self->{reason}" if length $self->{reason};
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::HepSpectral::Error - error classes of Math::RiceMath::HepSpectral

=head1 SYNOPSIS

    use Scalar::Util 'blessed';
    my $ok = eval { Math::RiceMath::HepSpectral::langaus_mode( {} ); 1 };
    if ( !$ok && blessed $@ ) {
        print $@->kind_name, q{ }, $@->field, "\n";
    }

=head1 DESCRIPTION

The base class is C<Math::RiceMath::HepSpectral::Error>. The C library gives
one status code for each kind of error. Each kind has one subclass:
C<::Invalid> (1), C<::Length> (2), C<::Overflow> (3), C<::Null> (4) and
C<::Internal> (5). The class C<::LibraryNotFound> means the C library is missing.
An object gives its message when it is used as text.

=head1 METHODS

=over

=item throw(%fields)

Class method. It dies with a new object.

=item status

The status code of the C function.

=item kind

The kind in the detail record of the C function.

=item kind_name

The kind as a lower-case word, for example C<invalid>.

=item field

The name of the argument that the C library reports.

=item reason

The rule that the argument broke.

=item position

An index when the library reports one, else C<undef>. The C library gives none now.

=item message

The text of the error.

=item class_of_status

Class method. It gives the class name for a status code.

=item new

Class method. It makes an error object without a throw.

=back

=cut
