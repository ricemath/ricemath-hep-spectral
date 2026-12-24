package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec;

my $root = -d 'perl' ? 'perl' : q{.};
my $top  = File::Spec->catdir( $root, File::Spec->updir );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or bail_out("cannot open $path: $!");
    local $/ = undef;
    my $text = <$fh>;
    close $fh or bail_out("cannot close $path: $!");
    return $text;
}

my $doc    = slurp("$top/docs/perl.md");
my $script = slurp("$root/examples/example.pl");

my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ m{\Q$marker\E\n```text\n(.*?)```}xms;
ok( defined $expected, 'the document has the marker and a text block' );

my $lib = File::Spec->catdir( $root, 'lib' );
open my $pipe, '-|', $^X, "-I$lib", "$root/examples/example.pl"
    or bail_out("cannot run the example: $!");
my $got = do { local $/ = undef; <$pipe> };
close $pipe;
is( $? >> 8, 0, 'the example exits with 0' );

my @want = split /\n/xms, $expected // q{};
my @have = split /\n/xms, $got;
for my $i ( 0 .. ( @want > @have ? $#want : $#have ) ) {
    is( $have[$i], $want[$i], 'output line ' . ( $i + 1 ) . ' equals the document' );
}

my ($block) = $doc =~ m{```perl\n(package\smain;.*?)```}xms;
is( $block, $script, 'the perl block of the document equals the script' );

require Math::RiceMath::HepSpectral;
my @missing = grep { index( $doc, "`$_`" ) < 0 } @Math::RiceMath::HepSpectral::EXPORT_OK;
is( \@missing, [], 'the document names every name of @EXPORT_OK' );

done_testing;

1;
