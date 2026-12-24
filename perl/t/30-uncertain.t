package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use Math::RiceMath::Dynamics
    qw(rayleigh_ratio resonance_peak harmonic_response zeta_from_decay free_response);

my %keys = (
    rayleigh_coefficients => [qw(a0 a1)],
    harmonic_response     => [qw(rd phase rv ra tr)],
    resonance_peak        => [qw(r_peak rd_peak)],
    free_response         => [qw(u v a)],
);
my $near = sub {
    my ( $x, $y, $t ) = @_;
    abs( $x - $y ) <= $t * ( abs($x) > abs($y) ? abs($x) : abs($y) > 1e-12 ? abs($y) : 1e-12 );
};

# Given tests/data/uncertain_reference.tsv, when records go to the functions, then value, std_dev and gradient agree.
plan( skip_all => 'repository checkout required' )
    if !-e "$Bin/../../tests/data/uncertain_reference.tsv";
open my $fh, '<', "$Bin/../../tests/data/uncertain_reference.tsv" or croak "reference file: $!";
my @lines = <$fh>;
close $fh or croak "reference file: $!";
my $rows = 0;
for my $line (@lines) {
    chomp $line;
    next if $line eq q{} || $line =~ /^\#/xms;
    my ( $name, $index, $in, undef, $grad ) = split /\t/xms, $line;
    next if $name =~ /^sdof_/xms;
    my @x    = split /,/xms, $in;
    my @grad = split /,/xms, $grad;
    my @extra;
    ( $name, @extra ) = ( 'zeta_from_decay', ( $name =~ /_(\d+)\z/xms ) )
        if $name =~ /^zeta_from_decay_/xms;
    next if !Math::RiceMath::Dynamics->can($name);
    my $plain = Math::RiceMath::Dynamics->can($name)->( @x, @extra );
    my $exact = Math::RiceMath::Dynamics->can($name)
        ->( ( map { +{ value => $_, std_dev => 0 } } @x ), @extra );
    my $out = $keys{$name} ? $exact->{ $keys{$name}[$index] } : $exact;
    my $pv
        = $keys{$name} ? $plain->{ $keys{$name}[$index] } : ref $plain ? $plain->{value} : $plain;
    is( $out->{value},   $pv, "$name value bits" );
    is( $out->{std_dev}, 0,   "$name exact std_dev" );
    ok( $near->( $out->{gradient}[$_], $grad[$_], 1e-9 )
            || abs( $out->{gradient}[$_] - $grad[$_] ) < 1e-12,
        "$name gradient $_"
    ) for 0 .. $#grad;
    $rows++;
}
ok( $rows > 15, 'reference rows were used' );

# Given plain numbers, when the function runs, then the result is a plain number.
is( ref \rayleigh_ratio( 0.1, 0.01, 4 ), 'SCALAR', 'plain result' );

# Given a bad std_dev, when the function runs, then the error names std_dev.
for my $bad ( -1, 9**9**9, -sin 9**9**9 ) {
    like( dies { resonance_peak( { value => 0.05, std_dev => $bad } ) },
        qr/std_dev/xms, 'bad std_dev named' );
}

# Given an Uncertain object, when the function runs, then an error names the reason.
like( dies { resonance_peak( bless { value => 1 }, 'Math::RiceMath::Uncertain' ) },
    qr/Uncertain/xms, 'Uncertain object refused' );

# Given an input near its limit, when the function runs, then the full result and a warning come back.
my @warned;
my $limit_result = do {
    local $SIG{__WARN__} = sub { push @warned, @_ };
    resonance_peak( { value => 0.05, std_dev => 0.03 } );
};
is( $limit_result->{warnings}[0]{input}, 'zeta', 'warning names the input' );
ok( scalar @warned, 'carp called' );
done_testing;

1;
