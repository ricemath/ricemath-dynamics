package Math::RiceMath::Dynamics;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Dynamics::FFI;
our $VERSION = 'v0.1.2';
our @EXPORT_OK;
my @functions = map { [ split /;/xms, $_, -1 ] } split /\n/xms, <<'FUNCTIONS';
free_response;sys u0 v0 t;sys u0 v0 t +result:result;u v a
central_difference;sys dt p init out;sys dt p:p #p init:pair +out:p3;
rayleigh_coefficients;omega_i omega_j zeta_i zeta_j;omega_i omega_j zeta_i zeta_j +result:result;a0 a1
rayleigh_ratio;a0 a1 omega;a0 a1 omega +result:result;value
zeta_from_decay;u_first u_last cycles;u_first u_last cycles +result:result;value
zeta_from_half_power;f1 f2;f1 f2 +result:result;value
rayleigh_damping_matrix;a0 a1 m k n c;a0 a1 m:nn k:nn n +c:nn;
modal_damping_matrix;m phi omega2 zeta n work c;m:nn phi:nn omega2:n zeta:n n +work:nn +c:nn;
modal_damping_ratios;c phi omega2 n zeta;c:nn phi:nn omega2:n n +zeta:n;
harmonic_response;zeta r;zeta r +result:result;rd phase rv ra tr
resonance_peak;zeta;zeta +result:result;r_peak rd_peak
modes_work_len;n;n;value
modes;k m n omega2 phi work;k:nn m:nn n +omega2:n +phi:nn +work:modes;
newmark;sys gamma beta dt p init out;sys gamma beta dt p:p #p init:pair +out:p3;
newmark_bilinear;sys yield_force hardening dt p out;sys yield_force hardening dt p:p #p +out:p4;
newmark_mdof_work_len;n;n;value
newmark_mdof;matrices n dt p init work out;m:nn c:nn k:nn n dt p:p #p u0:n v0:n +work:mdof +out:p3;
piecewise_exact;sys dt p init out;sys dt p:p #p init:pair +out:p3;
piecewise_peak;sys dt p;sys dt p:p #p +result:result;value
energy_history;sys dt ag out;sys dt ag:ag #ag +out:ag4;
input_energy_spectrum;ag dt zeta periods out;ag:ag #ag dt zeta periods:periods #periods +out:periods2;
participation;m n phi iota;m:nn n phi:n iota:n +result:result;gamma effective_mass
srss;r;r:r #r +result:result;value
cqc_correlation;beta zeta;beta zeta +result:result;value
cqc;r omega zeta;r:r #r omega:omega #omega zeta +result:result;value
modal_time_history;basis zeta ag dt dof work out;omega2:n phi:nn n gamma:n zeta ag:ag #ag dt dof +work:ag3 +out:ag;
modal_force_frf;omega2 phi n zeta force w out;omega2:n phi:nn n zeta force:n w +out:n2;
modal_ground_frf;basis zeta w out;omega2:n phi:nn n gamma:n zeta w +out:n2;
step_response;sys t;sys t +result:result;u v
rectangular_pulse_response;sys td t;sys td t +result:result;u v
ramp_step_response;sys tr t;sys tr t +result:result;u v
half_sine_pulse_response;sys td t;sys td t +result:result;u v
triangular_pulse_response;sys td t;sys td t +result:result;u v
response_spectrum;ag dt zeta periods out;ag:ag #ag dt zeta periods:periods #periods +out:periods3;
response_spectrum_total;ag dt zeta periods work out;ag:ag #ag dt zeta periods:periods #periods +work:ag3 +out:periods2;
ductility_demand;sys yield_force hardening dt ag work;sys yield_force hardening dt ag:ag #ag +work:ag4 +result:result;value
yield_strength_for_ductility;sys mu hardening dt ag work;sys mu hardening dt ag:ag #ag +work:ag4 +result:result;value
constant_ductility_spectrum;ag dt zeta mu hardening periods work out;ag:ag #ag dt zeta mu hardening periods:periods #periods +work:ag4 +out:periods3;
sdof_from_period;period zeta;period zeta +result:result;omega zeta
sdof_from_mass_stiffness;m k c;m k c +result:result;omega zeta
sdof_period;sys;sys +result:result;value
sdof_damped_omega;sys;sys +result:result;value
FUNCTIONS

for my $row (@functions) {
    my ( $name, $args, $wire, $fields ) = @{$row};
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single                              ? '_f32' : q{} );
        my $cname  = $name . ( $single && $name !~ /_work_len\z/xms ? '_f32' : q{} );
        no strict 'refs'
            ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public function table.
        *{$public}
            = Math::RiceMath::Dynamics::FFI::binding( $cname, $args, $wire, $fields, $single );
        push @EXPORT_OK, $public;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Dynamics - Vibration, response spectra, damping and modal calculations

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Dynamics qw(free_response harmonic_response srss);

    my $sys = { omega => 2, zeta => 0.05 };
    my $free = free_response( $sys, 1, 0, 0.1 );
    printf "free: u=%.6f v=%.6f a=%.6f\n", @{$free}{qw(u v a)};
    my $harmonic = harmonic_response( 0.05, 1 );
    printf "harmonic: rd=%.6f phase=%.6f\n", @{$harmonic}{qw(rd phase)};
    printf "srss: %.6f\n", srss( [ 3, 4 ] );

This prints:

    free: u=0.980199 v=-0.393392 a=-3.842117
    harmonic: rd=10.000000 phase=1.570796
    srss: 5.000000

=head1 DESCRIPTION

This library calculates the motion of one-mass and many-mass systems. It calculates free vibration, forced response,
response spectra, damping, natural modes and combinations of modal peaks. Bilinear spring functions also calculate
response after yield. Use one consistent system of units. The library supplies calculations. It does not read records or
draw graphs.

The module calls the verified Rust core through the C<ricemath-dynamics-capi> C shared library via L<FFI::Platypus>.
There is no second implementation in Perl and no XS build. Prebuilt libraries are available at
L<https://github.com/ricemath/ricemath-dynamics/releases>. Set C<RICEMATH_DYNAMICS_LIB> to select a library file.

=head1 INSTALLATION

Use Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer. Install the prebuilt C<ricemath-dynamics-capi> shared library
for your platform from L<https://github.com/ricemath/ricemath-dynamics/releases>. Set C<RICEMATH_DYNAMICS_LIB> to its
full path if needed. Then install the Perl module:

    cpanm Math::RiceMath::Dynamics

The shared library is C<libricemath_dynamics_capi.so> on Linux, C<libricemath_dynamics_capi.dylib> on macOS, or
C<ricemath_dynamics_capi.dll> on Windows. The loader checks the environment override first. It then checks optional
Alien::RiceMath and FFI::CheckLib results, share directories, system paths, and the repository C<target/release>
directory. The optional modules are not required. An invalid override throws C<LibraryNotFound>. Tests require
L<Test2::V0>. A source distribution can be installed with:

    perl Makefile.PL
    make
    make test
    make install

=head1 EXPORTS

Nothing is exported by default. Import selected names from C<@EXPORT_OK>:

    use Math::RiceMath::Dynamics qw(free_response srss_f32);

Every function below is in C<@EXPORT_OK>, including each C<_f32> form.

=head1 FUNCTIONS

The plain names use f64. The C<_f32> names use f32 with the same call form, input limits, return shape and errors. Each
f32 section links to those details. The work-length helpers use integer arithmetic in both forms. Examples assume that
the named function was imported. A system example uses C<my $sys = { omega =E<gt> 2, zeta =E<gt> 0.05 }>.

C<sys> is a hash reference. C<omega> is a finite, normal number greater than 0, in radians per unit time. C<zeta> is
finite and nonnegative, without units. Every system call checks these fields and can throw C<InvalidInput>. All scalar
real inputs and used array entries must be finite. All time steps C<dt> must be greater than 0. Arrays are array
references. Counts measure scalar elements, not bytes. C<n> is a positive integer matrix order unless a helper states
otherwise. Count products must fit C<size_t>.

Matrices are flat arrays in row order. A mode shape uses C<phi[j*n+i]> for component C<i> of mode C<j>. C<omega2> holds
squared circular frequencies. A modal basis is C<{ omega2 =E<gt> [...], phi =E<gt> [...], n =E<gt> 1, gamma =E<gt> [...]
}>. It has C<n> positive squared frequencies, C<n*n> finite mass-normalized shape entries and C<n> finite participation
factors.

Buffer functions return C<undef>. Allocate every output and work array before the call. Use separate arrays. Unused
tails stay unchanged. A short array throws C<InvalidInput> with C<expected> and C<found>. Work arrays and completed
spectrum rows can change on error. Other outputs stay unchanged on error. All native calls can throw the loader or C
boundary errors described in L</ERRORS>.

A load C<p> is force per unit mass, sampled at C<i*dt>. C<init> is C<[u0, v0]> with finite displacement and speed. A
history has three flat values C<[u, v, a]> per sample. Ground records C<ag> are accelerations. Pass C<ag> itself to
ground functions. Pass C<-ag> as C<p> to load functions. Peaks are at sample times only.

=head2 free_response
 C<free_response(sys, u0, v0, t)>. Find motion after an initial displacement and speed, with no load. C<u0> and C<v0> are finite.
C<t> is finite and nonnegative. Returns a hash reference with C<u>, C<v> and C<a>. Throws C<InvalidInput> for an invalid input or
a nonfinite computed state.

    my $r = free_response( $sys, 1, 0, 0.1 );

=head2 free_response_f32

Example: C<free_response_f32( $sys, 1, 0, 0.1 )>. Uses f32. See L</free_response> for the inputs, result, errors and example setup.

=head2 central_difference
 C<central_difference(sys, dt, p, init, out)>. Calculate an explicit time history. C<p> is nonempty and finite. C<init> has two
values. C<out> needs C<3*@$p> values. Returns C<undef>. Throws C<InvalidInput> for invalid inputs or short arrays. Throws
C<Unstable> when C<omega*dt> is 2 or more.

    my @out = (0) x 9; central_difference( $sys, 0.1, [0, 1, 0], [0, 0], \@out );

=head2 central_difference_f32

Example: C<central_difference_f32( $sys, 0.1, [0, 1, 0], [0, 0], \@out )>. Uses f32. See L</central_difference> for the inputs, result, errors and example setup.

=head2 rayleigh_coefficients
 C<rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)>. Fit mass and stiffness damping coefficients at two frequencies.
C<omega_i> and C<omega_j> must be positive and distinct. Both damping ratios are nonnegative. Returns a hash reference with C<a0>
(1/time) and C<a1> (time). Coefficients can be negative. Throws C<InvalidInput> for invalid inputs.

    my $r = rayleigh_coefficients( 2, 4, 0.05, 0.05 );

=head2 rayleigh_coefficients_f32

Example: C<rayleigh_coefficients_f32( 2, 4, 0.05, 0.05 )>. Uses f32. See L</rayleigh_coefficients> for the inputs, result, errors and example setup.

=head2 rayleigh_ratio
 C<rayleigh_ratio(a0, a1, omega)>. Calculate the damping ratio at one frequency. C<a0> and C<a1> are finite coefficients in 1/time
and time. C<omega> is positive. Returns the number C<a0/(2*omega) + a1*omega/2>. Throws C<InvalidInput> for invalid inputs.

    my $zeta = rayleigh_ratio( 0.5, 0.01, 2 );

=head2 rayleigh_ratio_f32

Example: C<rayleigh_ratio_f32( 0.5, 0.01, 2 )>. Uses f32. See L</rayleigh_ratio> for the inputs, result, errors and example setup.

=head2 zeta_from_decay
 C<zeta_from_decay(u_first, u_last, cycles)>. Estimate damping from two positive free-decay peaks. C<u_first> and C<u_last> are
positive in the same unit. C<u_last> must not exceed C<u_first>. C<cycles> is an integer from 1 through 4294967295. Returns a
damping ratio number. Throws C<InvalidInput> for invalid peaks or zero cycles.

    my $zeta = zeta_from_decay( 1, 0.5, 2 );

=head2 zeta_from_decay_f32

Example: C<zeta_from_decay_f32( 1, 0.5, 2 )>. Uses f32. See L</zeta_from_decay> for the inputs, result, errors and example setup.

=head2 zeta_from_half_power
 C<zeta_from_half_power(f1, f2)>. Estimate damping from the two half-power frequencies. C<f1> and C<f2> are positive in the same
frequency unit. C<f2> must exceed C<f1>. Returns a damping ratio number from the exact half-power relation. Throws C<InvalidInput>
for invalid frequencies.

    my $zeta = zeta_from_half_power( 9.5, 10.5 );

=head2 zeta_from_half_power_f32

Example: C<zeta_from_half_power_f32( 9.5, 10.5 )>. Uses f32. See L</zeta_from_half_power> for the inputs, result, errors and example setup.

=head2 rayleigh_damping_matrix
 C<rayleigh_damping_matrix(a0, a1, m, k, n, c)>. Form the damping matrix C<C = a0*M + a1*K>. C<a0> and C<a1> are finite. C<m> and
C<k> have C<n*n> finite entries. C<c> needs C<n*n> slots. Writes damping in mass/time and returns C<undef>. Throws C<InvalidInput>
for invalid order, nonfinite inputs or short arrays.

    my @c = (0); rayleigh_damping_matrix( 0.5, 0.01, [1], [4], 1, \@c );

=head2 rayleigh_damping_matrix_f32

Example: C<rayleigh_damping_matrix_f32( 0.5, 0.01, [1], [4], 1, \@c )>. Uses f32. See L</rayleigh_damping_matrix> for the inputs, result, errors and example setup.

=head2 modal_damping_matrix
 C<modal_damping_matrix(m, phi, omega2, zeta, n, work, c)>. Form a damping matrix from mass-normalized modes. C<m> and C<phi> have
C<n*n> finite entries. C<omega2> has C<n> positive entries. C<zeta> has C<n> nonnegative ratios. C<work> and C<c> need C<n*n>
slots each. Writes damping in mass/time and returns C<undef>. Throws C<InvalidInput> for invalid order, entries or lengths.

    my @work = (0); my @c = (0); modal_damping_matrix( [4], [0.5], [9], [0.05], 1, \@work, \@c );

=head2 modal_damping_matrix_f32

Example: C<modal_damping_matrix_f32( [4], [0.5], [9], [0.05], 1, \@work, \@c )>. Uses f32. See L</modal_damping_matrix> for the inputs, result, errors and example setup.

=head2 modal_damping_ratios
 C<modal_damping_ratios(c, phi, omega2, n, zeta)>. Read modal damping ratios from a damping matrix. C<c> and mass-normalized
C<phi> have C<n*n> finite entries. C<omega2> has C<n> positive entries. C<zeta> needs C<n> slots. Writes C<phi_j^T C phi_j /
(2*sqrt(omega2_j))> and returns C<undef>. Throws C<InvalidInput> for invalid order, entries or lengths.

    my @zeta = (0); modal_damping_ratios( [1.2], [0.5], [9], 1, \@zeta );

=head2 modal_damping_ratios_f32

Example: C<modal_damping_ratios_f32( [1.2], [0.5], [9], 1, \@zeta )>. Uses f32. See L</modal_damping_ratios> for the inputs, result, errors and example setup.

=head2 harmonic_response
 C<harmonic_response(zeta, r)>. Calculate steady response factors for a harmonic force. C<zeta> and scalar frequency ratio C<r>
are nonnegative. Returns a hash reference with C<rd>, C<phase>, C<rv>, C<ra> and C<tr>. Phase lag is in radians from 0 to pi.
Throws C<InvalidInput> for invalid inputs, undamped resonance at C<r=1>, or nonfinite factors.

    my $r = harmonic_response( 0.05, 1 );

=head2 harmonic_response_f32

Example: C<harmonic_response_f32( 0.05, 1 )>. Uses f32. See L</harmonic_response> for the inputs, result, errors and example setup.

=head2 resonance_peak
 C<resonance_peak(zeta)>. Find the largest harmonic displacement factor. C<zeta> is positive. Returns a hash reference with
C<r_peak> and C<rd_peak>. At or above C<1/sqrt(2)> damping, these are 0 and 1. Throws C<InvalidInput> for invalid damping.

    my $r = resonance_peak( 0.05 );

=head2 resonance_peak_f32

Example: C<resonance_peak_f32( 0.05 )>. Uses f32. See L</resonance_peak> for the inputs, result, errors and example setup.

=head2 modes_work_len
 C<modes_work_len(n)>. Get the work array length for the mode solver. C<n> is a nonnegative C<size_t> integer. Returns the integer
C<3*n*n>. This helper has no core error return. Use a positive order whose work length fits C<size_t>; C<modes> rejects invalid
orders and overflow.

    my @work = (0) x modes_work_len(2);

=head2 modes_work_len_f32

Example: C<modes_work_len_f32(2)>. Uses f32. See L</modes_work_len> for the inputs, result, errors and example setup.

=head2 modes
 C<modes(k, m, n, omega2, phi, work)>. Find natural frequencies and mass-normalized mode shapes. C<k> and C<m> have C<n*n> finite
symmetric entries. C<m> must be positive definite. C<omega2> needs C<n> slots, C<phi> needs C<n*n>, and C<work> needs
C<modes_work_len(n)>. Writes ascending squared frequencies and mode shapes; returns C<undef>. Throws C<InvalidInput>,
C<NotPositiveDefinite> for mass pivots, or C<NotConverged> after 30 sweeps.

    my @w = (0); my @phi = (0); my @work = (0) x 3; modes( [4], [1], 1, \@w, \@phi, \@work );

=head2 modes_f32

Example: C<modes_f32( [4], [1], 1, \@w, \@phi, \@work )>. Uses f32. See L</modes> for the inputs, result, errors and example setup.

=head2 newmark
 C<newmark(sys, gamma, beta, dt, p, init, out)>. Calculate a linear Newmark-beta time history. C<gamma> and C<beta> are positive.
Use 0.5 and 0.25 for average acceleration, or 0.5 and 1/6 for linear acceleration. C<p> is nonempty and finite; C<init> has two
values. C<out> needs C<3*@$p> values. Returns C<undef>. Throws C<InvalidInput> for invalid parameters, loads, initial values or
lengths.

    my @out = (0) x 9; newmark( $sys, 0.5, 0.25, 0.1, [0, 1, 0], [0, 0], \@out );

=head2 newmark_f32

Example: C<newmark_f32( $sys, 0.5, 0.25, 0.1, [0, 1, 0], [0, 0], \@out )>. Uses f32. See L</newmark> for the inputs, result, errors and example setup.

=head2 newmark_bilinear
 C<newmark_bilinear(sys, yield_force, hardening, dt, p, out)>. Calculate response of a yielding bilinear spring from rest.
C<yield_force> is positive force per mass. C<hardening> is in [0,1]. C<p> is nonempty and finite. C<out> needs C<4*@$p> slots for
C<[u,v,a,fs]>, where C<fs> is spring force per mass. Returns C<undef>. Throws C<InvalidInput> for invalid inputs or short output.

    my @out = (0) x 12; newmark_bilinear( $sys, 0.1, 0.05, 0.01, [0, 1, 0], \@out );

=head2 newmark_bilinear_f32

Example: C<newmark_bilinear_f32( $sys, 0.1, 0.05, 0.01, [0, 1, 0], \@out )>. Uses f32. See L</newmark_bilinear> for the inputs, result, errors and example setup.

=head2 newmark_mdof_work_len
 C<newmark_mdof_work_len(n)>. Get the work length for a many-mass Newmark calculation. C<n> is a nonnegative C<size_t> integer.
Returns the integer C<2*n*n+2*n>, or C<size_t> maximum on overflow. This helper has no core error return. C<newmark_mdof> requires
positive C<n> with a result below that maximum.

    my @work = (0) x newmark_mdof_work_len(2);

=head2 newmark_mdof_work_len_f32

Example: C<newmark_mdof_work_len_f32(2)>. Uses f32. See L</newmark_mdof_work_len> for the inputs, result, errors and example setup.

=head2 newmark_mdof
 C<newmark_mdof(matrices, n, dt, p, init, work, out)>. Calculate average-acceleration response of a many-mass system. C<matrices>
is C<{m=E<gt>[...],c=E<gt>[...],k=E<gt>[...]}> with C<n*n> finite symmetric entries each. C<p> is nonempty, finite force with
complete rows of C<n> values. C<init> is C<[\@u0,\@v0]> with C<n> finite entries each. C<work> needs C<newmark_mdof_work_len(n)>
slots; C<out> needs C<3*@$p>. Writes blocks of C<n> displacements, speeds and accelerations per sample; returns C<undef>. Throws
C<InvalidInput> for invalid inputs, or C<NotPositiveDefinite> for a bad mass or effective-stiffness pivot.

    my @work = (0) x 4; my @out = (0) x 3; newmark_mdof( {m=>[1],c=>[0],k=>[4]}, 1, 0.01, [0],
    [[1],[0]], \@work, \@out );

=head2 newmark_mdof_f32

Example: C<newmark_mdof_f32( {m=E<gt>[1],c=E<gt>[0],k=E<gt>[4]}, 1, 0.01, [0], [[1],[0]], \@work, \@out )>. Uses f32. See L</newmark_mdof> for the inputs, result, errors and example setup.

=head2 piecewise_exact
 C<piecewise_exact(sys, dt, p, init, out)>. Calculate response to a load that is linear between samples. C<p> is nonempty and
finite. C<init> has two values. C<out> needs C<3*@$p> slots for the history. Returns C<undef>. Throws C<InvalidInput> for invalid
step, load, initial values or short arrays.

    my @out = (0) x 9; piecewise_exact( $sys, 0.1, [0, 1, 0], [0, 0], \@out );

=head2 piecewise_exact_f32

Example: C<piecewise_exact_f32( $sys, 0.1, [0, 1, 0], [0, 0], \@out )>. Uses f32. See L</piecewise_exact> for the inputs, result, errors and example setup.

=head2 piecewise_peak
 C<piecewise_peak(sys, dt, p)>. Find the largest sampled absolute displacement from rest. C<p> is nonempty and finite, with a
linear load between samples. Returns a nonnegative displacement number. Throws C<InvalidInput> for invalid step or record.

    my $peak = piecewise_peak( $sys, 0.1, [0, 1, 0] );

=head2 piecewise_peak_f32

Example: C<piecewise_peak_f32( $sys, 0.1, [0, 1, 0] )>. Uses f32. See L</piecewise_peak> for the inputs, result, errors and example setup.

=head2 energy_history
 C<energy_history(sys, dt, ag, out)>. Calculate energy per unit mass under ground motion, from rest. C<ag> is nonempty and finite.
C<out> needs C<4*@$ag> slots for C<[EK,ED,ES,EI]>: kinetic, damping, strain and input energy. Energy units are length squared/time
squared. Returns C<undef>. Throws C<InvalidInput> for invalid step, record or short output.

    my @out = (0) x 12; energy_history( $sys, 0.1, [0, 1, 0], \@out );

=head2 energy_history_f32

Example: C<energy_history_f32( $sys, 0.1, [0, 1, 0], \@out )>. Uses f32. See L</energy_history> for the inputs, result, errors and example setup.

=head2 input_energy_spectrum
 C<input_energy_spectrum(ag, dt, zeta, periods, out)>. Find peak input energy for each natural period. C<ag> is nonempty and
finite. C<zeta> is nonnegative. C<periods> is nonempty with positive finite times. C<out> needs C<2*@$periods> slots for
C<[max_EI,sqrt(2*max_EI)]>: energy per mass and equivalent velocity. Returns C<undef>. Throws C<InvalidInput> for invalid inputs,
a period that overflows frequency, or short output.

    my @out = (0) x 2; input_energy_spectrum( [0, 1, 0], 0.1, 0.05, [1], \@out );

=head2 input_energy_spectrum_f32

Example: C<input_energy_spectrum_f32( [0, 1, 0], 0.1, 0.05, [1], \@out )>. Uses f32. See L</input_energy_spectrum> for the inputs, result, errors and example setup.

=head2 participation
 C<participation(m, n, phi, iota)>. Find the participation factor and effective mass of one mode. C<m> has C<n*n> finite entries.
C<phi> and C<iota> have C<n> finite values each. The modal mass C<phi^T M phi> must be positive. Returns a hash reference with
C<gamma> and C<effective_mass>. Throws C<InvalidInput> for invalid order, entries, lengths or modal mass.

    my $r = participation( [1, 0, 0, 1], 2, [1, 0], [1, 1] );

=head2 participation_f32

Example: C<participation_f32( [1, 0, 0, 1], 2, [1, 0], [1, 1] )>. Uses f32. See L</participation> for the inputs, result, errors and example setup.

=head2 srss
 C<srss(r)>. Combine modal peaks by the square root of their squared sum. C<r> is a nonempty array of finite peaks in one response
unit. Signed values are accepted. Returns a nonnegative number in that unit. Scaling protects the intermediate squares. Throws
C<InvalidInput> for empty or nonfinite input.

    my $peak = srss( [3, 4] );

=head2 srss_f32

Example: C<srss_f32( [3, 4] )>. Uses f32. See L</srss> for the inputs, result, errors and example setup.

=head2 cqc_correlation
 C<cqc_correlation(beta, zeta)>. Calculate the equal-damping correlation of two modes. C<beta> is a positive frequency ratio.
C<zeta> is positive damping. Returns a correlation number from 0 to 1. It is 1 for equal frequencies. Throws C<InvalidInput> for
invalid inputs.

    my $rho = cqc_correlation( 1.1, 0.05 );

=head2 cqc_correlation_f32

Example: C<cqc_correlation_f32( 1.1, 0.05 )>. Uses f32. See L</cqc_correlation> for the inputs, result, errors and example setup.

=head2 cqc
 C<cqc(r, omega, zeta)>. Combine modal peaks with correlations between modes. C<r> is nonempty and finite. C<omega> has the same
length and positive finite frequencies in matching mode order. C<zeta> is positive. Returns a nonnegative peak number in the unit
of C<r>. Throws C<InvalidInput> for invalid entries, damping or lengths.

    my $peak = cqc( [3, 4], [10, 10.5], 0.05 );

=head2 cqc_f32

Example: C<cqc_f32( [3, 4], [10, 10.5], 0.05 )>. Uses f32. See L</cqc> for the inputs, result, errors and example setup.

=head2 modal_time_history
 C<modal_time_history(basis, zeta, ag, dt, dof, work, out)>. Calculate relative displacement at one degree of freedom from modes.
C<basis> follows the modal basis rules above. C<zeta> is nonnegative. C<ag> is nonempty and finite. The integer C<dof> is
zero-based and less than C<n>. C<work> needs C<3*@$ag> slots; C<out> needs C<@$ag> displacements. Returns C<undef>. Throws
C<InvalidInput> for invalid inputs or short arrays.

    my $basis = {n=>1,omega2=>[4],phi=>[1],gamma=>[1]}; my @work = (0) x 9; my @out = (0) x 3;
    modal_time_history( $basis, 0.05, [0,1,0], 0.1, 0, \@work, \@out );

=head2 modal_time_history_f32

Example: C<modal_time_history_f32( $basis, 0.05, [0,1,0], 0.1, 0, \@work, \@out )>. Uses f32. See L</modal_time_history> for the inputs, result, errors and example setup.

=head2 modal_force_frf
 C<modal_force_frf(omega2, phi, n, zeta, force, w, out)>. Calculate complex displacement amplitudes for a harmonic force.
C<omega2> has C<n> positive entries. Mass-normalized C<phi> has C<n*n> finite entries. C<force> has C<n> finite force values.
C<zeta> and circular forcing frequency C<w> are nonnegative. C<out> needs C<2*n> slots for real/imaginary displacement pairs with
C<exp(i*w*t)>. Returns C<undef>. Throws C<InvalidInput> for invalid inputs, short arrays or undamped resonance.

    my @out = (0) x 2; modal_force_frf( [4], [1], 1, 0.05, [1], 0, \@out );

=head2 modal_force_frf_f32

Example: C<modal_force_frf_f32( [4], [1], 1, 0.05, [1], 0, \@out )>. Uses f32. See L</modal_force_frf> for the inputs, result, errors and example setup.

=head2 modal_ground_frf
 C<modal_ground_frf(basis, zeta, w, out)>. Calculate relative displacement per harmonic ground acceleration. C<basis> follows the
modal basis rules above. C<zeta> and circular forcing frequency C<w> are nonnegative. C<out> needs C<2*n> slots for real/imaginary
pairs, in time squared, with C<exp(i*w*t)>. Returns C<undef>. Throws C<InvalidInput> for invalid inputs, short arrays or undamped
resonance.

    my $basis = {n=>1,omega2=>[4],phi=>[1],gamma=>[1]}; my @out = (0) x 2; modal_ground_frf( $basis,
    0.05, 0, \@out );

=head2 modal_ground_frf_f32

Example: C<modal_ground_frf_f32( $basis, 0.05, 0, \@out )>. Uses f32. See L</modal_ground_frf> for the inputs, result, errors and example setup.

=head2 step_response
 C<step_response(sys, t)>. Calculate response from rest to a sudden constant load. C<t> is finite and nonnegative. Returns a hash
reference with C<u> and C<v> per unit static deflection. Multiply both by load divided by stiffness for physical motion. Throws
C<InvalidInput> for invalid inputs or nonfinite internal states.

    my $r = step_response( $sys, 1 );

=head2 step_response_f32

Example: C<step_response_f32( $sys, 1 )>. Uses f32. See L</step_response> for the inputs, result, errors and example setup.

=head2 rectangular_pulse_response
 C<rectangular_pulse_response(sys, td, t)>. Calculate response from rest to a constant pulse. C<t> is finite and nonnegative.
C<td> is a positive finite duration. Returns a hash reference with C<u> and C<v> per unit static deflection. Multiply both by load
divided by stiffness for physical motion. Throws C<InvalidInput> for invalid inputs or nonfinite internal states.

    my $r = rectangular_pulse_response( $sys, 1, 2 );

=head2 rectangular_pulse_response_f32

Example: C<rectangular_pulse_response_f32( $sys, 1, 2 )>. Uses f32. See L</rectangular_pulse_response> for the inputs, result, errors and example setup.

=head2 ramp_step_response
 C<ramp_step_response(sys, tr, t)>. Calculate response from rest to a load that rises and then stays. C<t> is finite and
nonnegative. C<tr> is a positive finite duration. Returns a hash reference with C<u> and C<v> per unit static deflection. Multiply
both by load divided by stiffness for physical motion. Throws C<InvalidInput> for invalid inputs or nonfinite internal states.

    my $r = ramp_step_response( $sys, 1, 2 );

=head2 ramp_step_response_f32

Example: C<ramp_step_response_f32( $sys, 1, 2 )>. Uses f32. See L</ramp_step_response> for the inputs, result, errors and example setup.

=head2 half_sine_pulse_response
 C<half_sine_pulse_response(sys, td, t)>. Calculate response from rest to one half-sine pulse. C<t> is finite and nonnegative.
C<td> is a positive finite duration. Returns a hash reference with C<u> and C<v> per unit static deflection. Multiply both by load
divided by stiffness for physical motion. Throws C<InvalidInput> for invalid inputs or nonfinite internal states.

    my $r = half_sine_pulse_response( $sys, 1, 2 );

=head2 half_sine_pulse_response_f32

Example: C<half_sine_pulse_response_f32( $sys, 1, 2 )>. Uses f32. See L</half_sine_pulse_response> for the inputs, result, errors and example setup.

=head2 triangular_pulse_response
 C<triangular_pulse_response(sys, td, t)>. Calculate response from rest to a symmetric triangular pulse. C<t> is finite and
nonnegative. C<td> is a positive finite duration. Returns a hash reference with C<u> and C<v> per unit static deflection. Multiply
both by load divided by stiffness for physical motion. Throws C<InvalidInput> for invalid inputs or nonfinite internal states.

    my $r = triangular_pulse_response( $sys, 1, 2 );

=head2 triangular_pulse_response_f32

Example: C<triangular_pulse_response_f32( $sys, 1, 2 )>. Uses f32. See L</triangular_pulse_response> for the inputs, result, errors and example setup.

=head2 response_spectrum
 C<response_spectrum(ag, dt, zeta, periods, out)>. Calculate elastic displacement and pseudo response spectra. C<ag> is nonempty
and finite. C<zeta> is nonnegative. C<periods> is nonempty with positive finite times. C<out> needs C<3*@$periods> slots for
C<[SD,PSV,PSA]>: displacement, C<omega*SD> and C<omega*PSV>. Returns C<undef>. Throws C<InvalidInput> for invalid inputs,
frequency overflow or short output.

    my @out = (0) x 3; response_spectrum( [0, 1, 0], 0.1, 0.05, [1], \@out );

=head2 response_spectrum_f32

Example: C<response_spectrum_f32( [0, 1, 0], 0.1, 0.05, [1], \@out )>. Uses f32. See L</response_spectrum> for the inputs, result, errors and example setup.

=head2 response_spectrum_total
 C<response_spectrum_total(ag, dt, zeta, periods, work, out)>. Calculate relative velocity and total acceleration spectra. C<ag>
is nonempty and finite. C<zeta> is nonnegative. C<periods> is nonempty with positive finite times. C<work> needs C<3*@$ag> slots;
C<out> needs C<2*@$periods> for C<[SV,SA]>. These are peak relative speed and total acceleration. Returns C<undef>. Throws
C<InvalidInput> for invalid inputs, frequency overflow or short arrays.

    my @work = (0) x 9; my @out = (0) x 2; response_spectrum_total( [0,1,0], 0.1, 0.05, [1], \@work,
    \@out );

=head2 response_spectrum_total_f32

Example: C<response_spectrum_total_f32( [0,1,0], 0.1, 0.05, [1], \@work, \@out )>. Uses f32. See L</response_spectrum_total> for the inputs, result, errors and example setup.

=head2 ductility_demand
 C<ductility_demand(sys, yield_force, hardening, dt, ag, work)>. Find peak displacement divided by yield displacement.
C<yield_force> is positive force per mass. C<hardening> is in [0,1]. C<ag> is nonempty and finite. C<work> needs C<4*@$ag> slots.
Returns a nonnegative ductility number from rest. Throws C<InvalidInput> for invalid inputs or short work.

    my @work = (0) x 12; my $mu = ductility_demand( $sys, 1, 0, 0.1, [0,1,0], \@work );

=head2 ductility_demand_f32

Example: C<ductility_demand_f32( $sys, 1, 0, 0.1, [0,1,0], \@work )>. Uses f32. See L</ductility_demand> for the inputs, result, errors and example setup.

=head2 yield_strength_for_ductility
 C<yield_strength_for_ductility(sys, mu, hardening, dt, ag, work)>. Find yield force per mass for a target ductility. C<mu> is
finite and at least 1. C<hardening> is in [0,1]. C<ag> is nonempty and finite. C<work> needs C<4*@$ag> slots. Returns a
force-per-mass number using a grid search and bisection. Throws C<InvalidInput> for invalid inputs, or C<NotConverged> for zero
response or no grid crossing.

    my @work = (0) x 12; my $fy = yield_strength_for_ductility( $sys, 1, 0, 0.1, [0,1,0], \@work );

=head2 yield_strength_for_ductility_f32

Example: C<yield_strength_for_ductility_f32( $sys, 1, 0, 0.1, [0,1,0], \@work )>. Uses f32. See L</yield_strength_for_ductility> for the inputs, result, errors and example setup.

=head2 constant_ductility_spectrum
 C<constant_ductility_spectrum(ag, dt, zeta, mu, hardening, periods, work, out)>. Find a yield-strength spectrum for a target
ductility. C<ag> is nonempty and finite. C<zeta> is nonnegative. C<mu> is at least 1. C<hardening> is in [0,1]. C<periods> is
nonempty with positive finite times. C<work> needs C<4*@$ag> slots; C<out> needs C<3*@$periods> for C<[fy,fy/omega**2,f0/fy]>.
These are yield force per mass, yield displacement and elastic-force reduction factor. Returns C<undef>. Throws C<InvalidInput>
for invalid inputs or short arrays, or C<NotConverged> as in C<yield_strength_for_ductility>.

    my @work = (0) x 12; my @out = (0) x 3; constant_ductility_spectrum( [0,1,0], 0.1, 0.05, 1, 0,
    [1], \@work, \@out );

=head2 constant_ductility_spectrum_f32

Example: C<constant_ductility_spectrum_f32( [0,1,0], 0.1, 0.05, 1, 0, [1], \@work, \@out )>. Uses f32. See L</constant_ductility_spectrum> for the inputs, result, errors and example setup.


=head2 sdof_from_period

C<sdof_from_period(period, zeta)>. Calculate the natural circular frequency from the natural period. C<period> is positive and C<zeta> is not negative. Returns a hash reference with C<omega> and C<zeta>. Throws C<InvalidInput> for invalid inputs. Give a hash reference C<{ value =E<gt> x, std_dev =E<gt> s }> for an input to get values with a standard deviation.

    my $sys = sdof_from_period( 1, 0.05 );

=head2 sdof_from_period_f32

Example: C<sdof_from_period_f32( ... )>. Uses f32. See L</sdof_from_period> for the inputs, result, errors and example setup.

=head2 sdof_from_mass_stiffness

C<sdof_from_mass_stiffness(m, k, c)>. Calculate the natural circular frequency and the damping ratio from mass C<m>, stiffness C<k> and viscous damping C<c>. C<m> and C<k> are positive and C<c> is not negative. Returns a hash reference with C<omega> and C<zeta>. Throws C<InvalidInput> for invalid inputs.

    my $sys = sdof_from_mass_stiffness( 2.0, 800.0, 8.0 );

=head2 sdof_from_mass_stiffness_f32

Example: C<sdof_from_mass_stiffness_f32( ... )>. Uses f32. See L</sdof_from_mass_stiffness> for the inputs, result, errors and example setup.

=head2 sdof_period

C<sdof_period(sys)>. Calculate the natural period of the system C<sys>, a hash reference with C<omega> and C<zeta>. Returns the number C<2*pi/omega>. Throws C<InvalidInput> for an invalid system.

    my $period = sdof_period( { omega => 2, zeta => 0.05 } );

=head2 sdof_period_f32

Example: C<sdof_period_f32( ... )>. Uses f32. See L</sdof_period> for the inputs, result, errors and example setup.

=head2 sdof_damped_omega

C<sdof_damped_omega(sys)>. Calculate the damped circular frequency of the system C<sys>. Returns 0 for critical damping and for overdamping. Throws C<InvalidInput> for an invalid system.

    my $wd = sdof_damped_omega( { omega => 2, zeta => 0.4 } );

=head2 sdof_damped_omega_f32

Example: C<sdof_damped_omega_f32( ... )>. Uses f32. See L</sdof_damped_omega> for the inputs, result, errors and example setup.

=head1 ERRORS

A failed call throws an object under C<Math::RiceMath::Dynamics::Error>. Each call has fresh details. Save C<$@>
immediately after C<eval>:

    my $ok = eval { free_response( $sys, 1, 0, -1 ); 1 };
    if ( !$ok ) {
        my $error = $@;
        die $error unless ref $error;
        printf "%s: %s\n", $error->kind_name, $error->field;
    }

Classes have the prefix C<Math::RiceMath::Dynamics::Error::>:

=over 4

=item C<InvalidInput>

An input is outside its domain or an array is too short. C<field> and C<reason> identify the input. Short Perl arrays
set C<expected> and C<found> to their required and actual element counts.

=item C<Unstable>

Central difference reached or exceeded its step limit. C<expected_value> is the exclusive limit C<2/omega>.

=item C<NotPositiveDefinite>

A Cholesky pivot is not positive. C<index> is the zero-based column.

=item C<NotConverged>

An iteration or search did not converge. C<found> gives the iteration count when supplied by the core. For the mode
solver it is the sweep count.

=item C<NullPointer>

A required C pointer is null. An undefined system or array can cause this.

=item C<Panic>

The C library captured a Rust panic in a build with C<std>.

=item C<UnknownError>

The C layer received an error variant that it does not recognize.

=item C<LibraryNotFound>

The native library could not be found. The message gives the override or search locations and the release link. C
numeric details are not set.

=item C<Ok>

This class corresponds to C kind 0. A successful public call returns its result and does not throw it.

=back

Errors stringify to their message. The methods C<status>, C<kind>, C<kind_name>, C<field>, C<reason> and C<position>
read the C details. C<status> is the full C code. C<kind> is C<status % 256>. C<position> is the zero-based C argument
position, or C<undef>. It can differ from the Perl argument position. C<field> retains the core name. C<expected>,
C<found>, C<index>, C<expected_value> and C<found_value> return C<undef> unless present. C<LibraryNotFound> has only a
message. The base class C<throw> method takes named fields and throws the object. C<from_detail> converts a C detail
record and throws the matching subclass. See L<Math::RiceMath::Dynamics::Error>.

=head1 NUMBER TYPES AND ACCURACY

Results are Perl numbers, including results from C<_f32> functions. Plain names compute in f64. C<_f32> names round real
inputs to f32 and compute in f32. The two work-length helpers use the same C integer helper for both names. Counts use
C<size_t>; C<cycles> uses an unsigned 32-bit integer. Supply exact whole numbers within those ranges. The wrapper does
not add integer or string validation. Numeric strings undergo the normal Perl and FFI numeric conversions. They do not
enable decimal or arbitrary precision. Use numeric scalars for real values. Rounding can place a value outside a
function's domain. In particular, values can overflow f32 or round to zero.

The C library returns results from the Rust core in the selected precision. Perl receives those results as its native
numeric type. The validation report contains 3,870 rows in f64 and f32, including 120 error rows. Reference values use
mpmath at 60 digits. Some rows also compare with scipy and numpy. Error is measured in units of C<eps * scale>, where
C<eps> is the number type's step size and C<scale> measures the row values. These measured bounds do not guarantee
accuracy for every input. See L<https://github.com/ricemath/ricemath-dynamics/blob/HEAD/docs/validation-report.json> and
the per-function measurements in L<https://github.com/ricemath/ricemath-dynamics/blob/HEAD/docs/perl.md>.

=head1 SEE ALSO

L<Math::RiceMath::Dynamics::Error>, L<Math::RiceMath::Dynamics::FFI>, L<Math::RiceMath>, L<FFI::Platypus>,
L<https://github.com/ricemath/ricemath-dynamics/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-dynamics/issues>. Read this POD at
L<https://metacpan.org/pod/Math::RiceMath::Dynamics>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option. See the LICENSE file in the
distribution for both license texts. L<https://justanyone.com> is the author's home page.

=cut
