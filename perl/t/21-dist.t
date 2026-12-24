package main;

use strict;
use warnings;
use Test2::V0;
use Cwd qw(getcwd);
use File::Copy::Recursive ();
use File::Temp qw(tempdir);

my $make = qx{make --version 2>&1};
skip_all('make is not installed') if $? != 0;

my $root = -d 'perl' ? 'perl' : q{.};
my $tmp  = tempdir( CLEANUP => 1 );
my $copy = "$tmp/perl";
File::Copy::Recursive::dircopy( $root, $copy ) or bail_out("cannot copy perl/: $!");

my $here = getcwd();
chdir $copy or bail_out("cannot enter the copy: $!");
for my $step ( ["$^X Makefile.PL"], ['make distcheck'], ['make dist'] ) {
    my $out = qx{$step->[0] 2>&1};
    is( $? >> 8, 0, $step->[0] ) or diag $out;
}
my @tarballs = glob 'Math-RiceMath-HepSpectral-*.tar.gz';
is( scalar @tarballs, 1, 'make dist made one tarball' );
chdir $here or bail_out("cannot return: $!");

done_testing;

1;
