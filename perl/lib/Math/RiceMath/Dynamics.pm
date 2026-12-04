package Math::RiceMath::Dynamics;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dynamics::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = (
    [ 'free_response', 'sys u0 v0 t', 'sys u0 v0 t result:result', 'u v a' ],
    [ 'central_difference', 'sys dt p init out', 'sys dt p:p #p init:pair out:p3', '' ],
    [ 'rayleigh_coefficients', 'omega_i omega_j zeta_i zeta_j', 'omega_i omega_j zeta_i zeta_j result:result', 'a0 a1' ],
    [ 'rayleigh_ratio', 'a0 a1 omega', 'a0 a1 omega result:result', 'value' ],
    [ 'zeta_from_decay', 'u_first u_last cycles', 'u_first u_last cycles result:result', 'value' ],
    [ 'zeta_from_half_power', 'f1 f2', 'f1 f2 result:result', 'value' ],
    [ 'rayleigh_damping_matrix', 'a0 a1 m k n c', 'a0 a1 m:nn k:nn n c:nn', '' ],
    [ 'modal_damping_matrix', 'm phi omega2 zeta n work c', 'm:nn phi:nn omega2:n zeta:n n work:nn c:nn', '' ],
    [ 'modal_damping_ratios', 'c phi omega2 n zeta', 'c:nn phi:nn omega2:n n zeta:n', '' ],
    [ 'harmonic_response', 'zeta r', 'zeta r result:result', 'rd phase rv ra tr' ],
    [ 'resonance_peak', 'zeta', 'zeta result:result', 'r_peak rd_peak' ],
    [ 'modes_work_len', 'n', 'n', 'value' ],
    [ 'modes', 'k m n omega2 phi work', 'k:nn m:nn n omega2:n phi:nn work:modes', '' ],
    [ 'newmark', 'sys gamma beta dt p init out', 'sys gamma beta dt p:p #p init:pair out:p3', '' ],
    [ 'newmark_bilinear', 'sys yield_force hardening dt p out', 'sys yield_force hardening dt p:p #p out:p4', '' ],
    [ 'newmark_mdof_work_len', 'n', 'n', 'value' ],
    [ 'newmark_mdof', 'matrices n dt p init work out', 'm:nn c:nn k:nn n dt p:p #p u0:n v0:n work:mdof out:p3', '' ],
    [ 'piecewise_exact', 'sys dt p init out', 'sys dt p:p #p init:pair out:p3', '' ],
    [ 'piecewise_peak', 'sys dt p', 'sys dt p:p #p result:result', 'value' ],
    [ 'energy_history', 'sys dt ag out', 'sys dt ag:ag #ag out:ag4', '' ],
    [ 'input_energy_spectrum', 'ag dt zeta periods out', 'ag:ag #ag dt zeta periods:periods #periods out:periods2', '' ],
 );
for my $row (@functions) {
    my ( $name, $args, $wire, $fields ) = @{$row};
    for my $single (0, 1) {
        my $public = $name . ($single ? '_f32' : q{});
        my $cname = $name . ($single && $name !~ /_work_len\z/xms ? '_f32' : q{});
        no strict 'refs'; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public function table.
        *{$public} = Math::RiceMath::Dynamics::FFI::binding($cname, $args, $wire, $fields, $single);
        push @EXPORT_OK, $public;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Dynamics - Structural dynamics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Dynamics qw(free_response);
    my $response = free_response({ omega => 2, zeta => 0.05 }, 1, 0, 0.1);

=head1 FUNCTIONS

All functions also have an C<_f32> twin with the same arguments. Systems are
hash references with omega and zeta. Buffers are flat array references, supplied
by the caller with sufficient space; history rows contain u,v,a, with a fourth
plastic-displacement component for bilinear response. Energy rows contain
kinetic,strain,damping,input. Spectrum rows contain energy pairs. Matrices are
row-major; phi is mode-major. MDOF matrices is a hash with m,c,k arrays; its init
is [u0,v0] arrays and output rows contain n displacements, n velocities and n
accelerations. Buffer functions modify the supplied arrays and return undef.
Scalar functions return a number; fixed results return a hash with named fields.
Work lengths are precision-independent. Buffers may not alias one another.

=head2 free_response(sys, u0, v0, t)

Returns u, v, a.

=head2 central_difference(sys, dt, p, init, out)

Writes caller output buffers.

=head2 rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)

Returns a0, a1.

=head2 rayleigh_ratio(a0, a1, omega)

Returns value.

=head2 zeta_from_decay(u_first, u_last, cycles)

Returns value.

=head2 zeta_from_half_power(f1, f2)

Returns value.

=head2 rayleigh_damping_matrix(a0, a1, m, k, n, c)

Writes caller output buffers.

=head2 modal_damping_matrix(m, phi, omega2, zeta, n, work, c)

Writes caller output buffers.

=head2 modal_damping_ratios(c, phi, omega2, n, zeta)

Writes caller output buffers.

=head2 harmonic_response(zeta, r)

Returns rd, phase, rv, ra, tr.

=head2 resonance_peak(zeta)

Returns r_peak, rd_peak.

=head2 modes_work_len(n)

Returns value.

=head2 modes(k, m, n, omega2, phi, work)

Writes caller output buffers.

=head2 newmark(sys, gamma, beta, dt, p, init, out)

Writes caller output buffers.

=head2 newmark_bilinear(sys, yield_force, hardening, dt, p, out)

Writes caller output buffers.

=head2 newmark_mdof_work_len(n)

Returns value.

=head2 newmark_mdof(matrices, n, dt, p, init, work, out)

Writes caller output buffers.

=head2 piecewise_exact(sys, dt, p, init, out)

Writes caller output buffers.

=head2 piecewise_peak(sys, dt, p)

Returns value.

=head2 energy_history(sys, dt, ag, out)

Writes caller output buffers.

=head2 input_energy_spectrum(ag, dt, zeta, periods, out)

Writes caller output buffers.

=head1 ERRORS

Failures throw Math::RiceMath::Dynamics::Error subclasses, with status, kind,
kind_name, field, reason and position accessors. Numeric detail accessors exist
only when their C set bits are present; otherwise they return undef. See
L<Math::RiceMath::Dynamics::Error>. Each call owns a fresh detail record.
Missing libraries throw LibraryNotFound naming the environment path and the
repository fallback. Set RICEMATH_DYNAMICS_LIB to override the release library.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
