package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp    qw(croak);
use FindBin qw($Bin);
use Math::RiceMath::Dynamics
    qw(rayleigh_ratio resonance_peak harmonic_response zeta_from_decay free_response
    sdof_from_period sdof_from_mass_stiffness sdof_period sdof_damped_omega);

my %keys = (
    rayleigh_coefficients    => [qw(a0 a1)],
    harmonic_response        => [qw(rd phase rv ra tr)],
    resonance_peak           => [qw(r_peak rd_peak)],
    free_response            => [qw(u v a)],
    sdof_from_period         => [qw(omega zeta)],
    sdof_from_mass_stiffness => [qw(omega zeta)],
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
    next if $name eq 'sdof_new';    # no function: omega and zeta are the system
    my @x    = split /,/xms, $in;
    my @grad = split /,/xms, $grad;
    my @extra;
    ( $name, @extra ) = ( 'zeta_from_decay', ( $name =~ /_(\d+)\z/xms ) )
        if $name =~ /^zeta_from_decay_/xms;
    next if !Math::RiceMath::Dynamics->can($name);
    my $sys   = $name =~ /^sdof_(?:period|damped_omega)\z/xms;    # these take the system as a hash
    my $plain = Math::RiceMath::Dynamics->can($name)
        ->( $sys ? { omega => $x[0], zeta => $x[1] } : @x, @extra );
    my $exact = Math::RiceMath::Dynamics->can($name)->(
        $sys
        ? { omega => { value => $x[0], std_dev => 0 }, zeta => { value => $x[1], std_dev => 0 } }
        : ( map { +{ value => $_, std_dev => 0 } } @x ),
        @extra
    );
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

# Given the SDOF functions, when they run, then they match the formulas and refuse bad input.
ok( abs( sdof_period( { omega => 2, zeta => 0.05 } ) - 3.14159265358979 ) < 1e-12, 'sdof_period' );
is( sdof_damped_omega( { omega => 2, zeta => 1 } ), 0, 'sdof_damped_omega at critical damping' );
ok( abs( sdof_from_period( 1, 0.05 )->{omega} - 6.28318530717959 ) < 1e-12, 'sdof_from_period' );
ok( abs( sdof_from_mass_stiffness( 1.5, 6, 0.3 )->{omega} - 2 ) < 1e-12,
    'sdof_from_mass_stiffness' );
like( dies { sdof_from_period( 0, 0.05 ) },                  qr/period/xms, 'bad period named' );
like( dies { sdof_from_mass_stiffness( 1, 0, 0 ) },          qr/k/xms,      'bad stiffness named' );
like( dies { sdof_period( { omega => -1, zeta => 0.05 } ) }, qr/omega/xms,  'bad omega named' );
like( dies { sdof_damped_omega( { omega => 2, zeta => -1 } ) }, qr/zeta/xms, 'bad zeta named' );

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
