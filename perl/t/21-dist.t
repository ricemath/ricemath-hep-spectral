package main;

use strict;
use warnings;
use Test2::V0;
use Cwd        qw(getcwd);
use File::Temp qw(tempdir);

my $have_make = open my $probe, '-|', 'make', '--version';
skip_all('make is not installed') if !$have_make;
my @probe_lines = <$probe>;
skip_all('make is not installed') if !close $probe;

my $root = -d 'perl' ? 'perl' : q{.};
my $tmp  = tempdir( CLEANUP => 1 );
my $copy = "$tmp/perl";
system( "cp", "-R", $root, $copy ) == 0 or bail_out("cannot copy perl/");

my $here = getcwd();
chdir $copy or bail_out("cannot enter the copy: $!");
for my $step ( [ $^X, 'Makefile.PL' ], [ 'make', 'distcheck' ], [ 'make', 'dist' ] ) {
    my $ok = system( @{$step} ) == 0;
    ok( $ok, join q{ }, @{$step} );
}
my @tarballs = glob 'Math-RiceMath-HepSpectral-*.tar.gz';
is( scalar @tarballs, 1, 'make dist made one tarball' );
chdir $here or bail_out("cannot return: $!");

done_testing;

1;
