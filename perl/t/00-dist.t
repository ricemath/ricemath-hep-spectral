package main;

use strict;
use warnings;
use Test2::V0;
use File::Find;
use File::Spec;

my $root = -d 'perl' ? 'perl' : q{.};

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or bail_out("cannot open $path: $!");
    my @lines = <$fh>;
    close $fh or bail_out("cannot close $path: $!");
    chomp @lines;
    return @lines;
}

my %on_disk;
find(
    {   wanted => sub {
            -f $_ and $on_disk{ File::Spec->abs2rel( $File::Find::name, $root ) } = 1;
        },
        no_chdir => 1,
    },
    $root
);
my %listed = map { ( $_ => 1 ) } grep {length} read_lines("$root/MANIFEST");

is( [ grep { !$listed{$_} } sort keys %on_disk ],  [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-e "$root/$_" } sort keys %listed ], [], 'every MANIFEST line exists' );

my ($version_line) = grep {m{\A version \s* = \s* "}xms} read_lines("$root/../Cargo.toml");
my ($cargo)        = ( $version_line // q{} ) =~ m{"([^"]+)"}xms;

require Math::RiceMath::HepSpectral;
ok( defined $cargo, 'Cargo.toml has a version' );
is( $Math::RiceMath::HepSpectral::VERSION, $cargo, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::HepSpectral->can('import'), 'the module loads' );

done_testing;

1;
