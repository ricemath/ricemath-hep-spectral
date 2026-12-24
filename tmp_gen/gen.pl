use strict;
use warnings;
open my $fh, '<', 'perl/lib/Math/RiceMath/HepSpectral.pm' or die;
local $/;
my $t = <$fh>;
$t =~ s/.*=head1 FUNCTIONS//s;
my @items = $t =~ /=item (\w+)\(([^)]*)\)\n\n(.*?)\n\n/sg;
while ( my ( $n, $a, $d ) = splice @items, 0, 3 ) {
    next if $n =~ /_f32$/;
    $d =~ s/C<([^>]*)>/`$1`/g;
    $d =~ s/\n/ /g;
    print "$n\t$a\t$d\n";
}
