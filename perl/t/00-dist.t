use strict;
use warnings;
use Test2::V0;
use File::Find;
use File::Spec;

my $root = -d 'perl' ? 'perl' : '.';

my %on_disk;
find(
    {   wanted => sub {
            -f $_ and $on_disk{ File::Spec->abs2rel( $File::Find::name, $root ) } = 1;
        },
        no_chdir => 1,
    },
    $root
);
open my $mh, '<', "$root/MANIFEST" or die "MANIFEST: $!";
my %listed = map { chomp; ( $_ => 1 ) } grep {/\S/} <$mh>;
close $mh;

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-e "$root/$_" } sort keys %listed ], [], 'every MANIFEST line exists' );

my $cargo = q{};
open my $ch, '<', "$root/../Cargo.toml" or die "Cargo.toml: $!";
while (<$ch>) {
    if (/^version\s*=\s*"([^"]+)"/) { $cargo = $1; last }
}
close $ch;

require Math::RiceMath::HepSpectral;
ok( length $cargo, 'Cargo.toml has a version' );
is( $Math::RiceMath::HepSpectral::VERSION, $cargo, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::HepSpectral->can('import'), 'the module loads' );

done_testing;
