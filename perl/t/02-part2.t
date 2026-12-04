package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Dynamics ();

# Given the public API, when loaded, then every requested precision is exported.
my @names = qw(free_response central_difference rayleigh_coefficients rayleigh_ratio
    zeta_from_decay zeta_from_half_power rayleigh_damping_matrix modal_damping_matrix
    modal_damping_ratios harmonic_response resonance_peak modes_work_len modes newmark
    newmark_bilinear newmark_mdof_work_len newmark_mdof piecewise_exact piecewise_peak
    energy_history input_energy_spectrum);
for my $name (@names) {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Dynamics->can("$name$suffix"), "$name$suffix exists" );
    }
}
done_testing;
1;
