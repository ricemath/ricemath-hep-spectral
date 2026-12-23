package Math::RiceMath::HepSpectral;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.0.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::HepSpectral - Perl binding of the hep-spectral C library

=head1 SYNOPSIS

    use Math::RiceMath::HepSpectral ();
    print $Math::RiceMath::HepSpectral::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of the hep-spectral crate with L<FFI::Platypus>.
This version exports no function. Later versions add them.

=head1 LICENSE

MIT OR Apache-2.0

=cut
