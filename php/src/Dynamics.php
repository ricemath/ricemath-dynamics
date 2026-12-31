<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Dynamics;

use FFI;

/** The functions of the C library, one static method for each C export. */
final class Dynamics
{
    private function __construct()
    {
    }

    /**
     * Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order. C function: `rm_dynamics_newmark`.
     * @param list<float> $p
     * @param list<float> $init
     * @return list<float>
     */
    public static function newmark(Sdof $sys, float $gamma, float $beta, float $dt, array $p, array $init): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $pC = Marshal::in($ffi, 'double', $p, 'p');
        $n = count($p);
        $initC = Marshal::in($ffi, 'double', $init, 'init', 2);
        $outC = Marshal::buf($ffi, 'double', 3 * $n);
        $status = $ffi->rm_dynamics_newmark(FFI::addr($sysC), $gamma, $beta, $dt, $pC, $n, $initC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 3 * $n);
    }

    /**
     * Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order. C function: `rm_dynamics_newmark_f32`.
     * @param list<float> $p
     * @param list<float> $init
     * @return list<float>
     */
    public static function newmarkF32(Sdof $sys, float $gamma, float $beta, float $dt, array $p, array $init): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $pC = Marshal::in($ffi, 'float', $p, 'p');
        $n = count($p);
        $initC = Marshal::in($ffi, 'float', $init, 'init', 2);
        $outC = Marshal::buf($ffi, 'float', 3 * $n);
        $status = $ffi->rm_dynamics_newmark_f32(FFI::addr($sysC), $gamma, $beta, $dt, $pC, $n, $initC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 3 * $n);
    }

    /**
     * Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order. C function: `rm_dynamics_central_difference`.
     * @param list<float> $p
     * @param list<float> $init
     * @return list<float>
     */
    public static function centralDifference(Sdof $sys, float $dt, array $p, array $init): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $pC = Marshal::in($ffi, 'double', $p, 'p');
        $n = count($p);
        $initC = Marshal::in($ffi, 'double', $init, 'init', 2);
        $outC = Marshal::buf($ffi, 'double', 3 * $n);
        $status = $ffi->rm_dynamics_central_difference(FFI::addr($sysC), $dt, $pC, $n, $initC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 3 * $n);
    }

    /**
     * Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order. C function: `rm_dynamics_central_difference_f32`.
     * @param list<float> $p
     * @param list<float> $init
     * @return list<float>
     */
    public static function centralDifferenceF32(Sdof $sys, float $dt, array $p, array $init): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $pC = Marshal::in($ffi, 'float', $p, 'p');
        $n = count($p);
        $initC = Marshal::in($ffi, 'float', $init, 'init', 2);
        $outC = Marshal::buf($ffi, 'float', 3 * $n);
        $status = $ffi->rm_dynamics_central_difference_f32(FFI::addr($sysC), $dt, $pC, $n, $initC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 3 * $n);
    }

    /**
     * Exact steps: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order. C function: `rm_dynamics_piecewise_exact`.
     * @param list<float> $p
     * @param list<float> $init
     * @return list<float>
     */
    public static function piecewiseExact(Sdof $sys, float $dt, array $p, array $init): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $pC = Marshal::in($ffi, 'double', $p, 'p');
        $n = count($p);
        $initC = Marshal::in($ffi, 'double', $init, 'init', 2);
        $outC = Marshal::buf($ffi, 'double', 3 * $n);
        $status = $ffi->rm_dynamics_piecewise_exact(FFI::addr($sysC), $dt, $pC, $n, $initC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 3 * $n);
    }

    /**
     * Exact steps: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order. C function: `rm_dynamics_piecewise_exact_f32`.
     * @param list<float> $p
     * @param list<float> $init
     * @return list<float>
     */
    public static function piecewiseExactF32(Sdof $sys, float $dt, array $p, array $init): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $pC = Marshal::in($ffi, 'float', $p, 'p');
        $n = count($p);
        $initC = Marshal::in($ffi, 'float', $init, 'init', 2);
        $outC = Marshal::buf($ffi, 'float', 3 * $n);
        $status = $ffi->rm_dynamics_piecewise_exact_f32(FFI::addr($sysC), $dt, $pC, $n, $initC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 3 * $n);
    }

    /**
     * Peak: p has n samples in time order; out holds one peak displacement. C function: `rm_dynamics_piecewise_peak`.
     * @param list<float> $p
     */
    public static function piecewisePeak(Sdof $sys, float $dt, array $p): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $pC = Marshal::in($ffi, 'double', $p, 'p');
        $n = count($p);
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_piecewise_peak(FFI::addr($sysC), $dt, $pC, $n, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Peak: p has n samples in time order; out holds one peak displacement. C function: `rm_dynamics_piecewise_peak_f32`.
     * @param list<float> $p
     */
    public static function piecewisePeakF32(Sdof $sys, float $dt, array $p): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $pC = Marshal::in($ffi, 'float', $p, 'p');
        $n = count($p);
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_piecewise_peak_f32(FFI::addr($sysC), $dt, $pC, $n, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows. C function: `rm_dynamics_response_spectrum`.
     * @param list<float> $ag
     * @param list<float> $periods
     * @return list<float>
     */
    public static function responseSpectrum(array $ag, float $dt, float $zeta, array $periods): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $agC = Marshal::in($ffi, 'double', $ag, 'ag');
        $agLen = count($ag);
        $periodsC = Marshal::in($ffi, 'double', $periods, 'periods');
        $periodsLen = count($periods);
        $outC = Marshal::buf($ffi, 'double', 3 * $periodsLen);
        $status = $ffi->rm_dynamics_response_spectrum($agC, $agLen, $dt, $zeta, $periodsC, $periodsLen, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 3 * $periodsLen);
    }

    /**
     * Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows. C function: `rm_dynamics_response_spectrum_f32`.
     * @param list<float> $ag
     * @param list<float> $periods
     * @return list<float>
     */
    public static function responseSpectrumF32(array $ag, float $dt, float $zeta, array $periods): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $agC = Marshal::in($ffi, 'float', $ag, 'ag');
        $agLen = count($ag);
        $periodsC = Marshal::in($ffi, 'float', $periods, 'periods');
        $periodsLen = count($periods);
        $outC = Marshal::buf($ffi, 'float', 3 * $periodsLen);
        $status = $ffi->rm_dynamics_response_spectrum_f32($agC, $agLen, $dt, $zeta, $periodsC, $periodsLen, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 3 * $periodsLen);
    }

    /**
     * Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged`. C function: `rm_dynamics_modes`.
     * @param list<float> $k
     * @param list<float> $m
     */
    public static function modes(array $k, array $m, int $n): Modes
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $kC = Marshal::in($ffi, 'double', $k, 'k', $n * $n);
        $mC = Marshal::in($ffi, 'double', $m, 'm', $n * $n);
        $omega2C = Marshal::buf($ffi, 'double', $n);
        $phiC = Marshal::buf($ffi, 'double', $n * $n);
        $workC = Marshal::buf($ffi, 'double', 3 * $n * $n);
        $status = $ffi->rm_dynamics_modes($kC, $mC, $n, $omega2C, $phiC, $workC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return new Modes(Marshal::read('double', $omega2C, $n), Marshal::read('double', $phiC, $n * $n));
    }

    /**
     * Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged`. C function: `rm_dynamics_modes_f32`.
     * @param list<float> $k
     * @param list<float> $m
     */
    public static function modesF32(array $k, array $m, int $n): Modes
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $kC = Marshal::in($ffi, 'float', $k, 'k', $n * $n);
        $mC = Marshal::in($ffi, 'float', $m, 'm', $n * $n);
        $omega2C = Marshal::buf($ffi, 'float', $n);
        $phiC = Marshal::buf($ffi, 'float', $n * $n);
        $workC = Marshal::buf($ffi, 'float', 3 * $n * $n);
        $status = $ffi->rm_dynamics_modes_f32($kC, $mC, $n, $omega2C, $phiC, $workC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return new Modes(Marshal::read('float', $omega2C, $n), Marshal::read('float', $phiC, $n * $n));
    }

    /**
     * Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`. C function: `rm_dynamics_participation`.
     * @param list<float> $m
     * @param list<float> $phi
     * @param list<float> $iota
     * @return list<float>
     */
    public static function participation(array $m, int $n, array $phi, array $iota): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::in($ffi, 'double', $m, 'm', $n * $n);
        $phiC = Marshal::in($ffi, 'double', $phi, 'phi', $n);
        $iotaC = Marshal::in($ffi, 'double', $iota, 'iota', $n);
        $outC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_participation($mC, $n, $phiC, $iotaC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2);
    }

    /**
     * Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`. C function: `rm_dynamics_participation_f32`.
     * @param list<float> $m
     * @param list<float> $phi
     * @param list<float> $iota
     * @return list<float>
     */
    public static function participationF32(array $m, int $n, array $phi, array $iota): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::in($ffi, 'float', $m, 'm', $n * $n);
        $phiC = Marshal::in($ffi, 'float', $phi, 'phi', $n);
        $iotaC = Marshal::in($ffi, 'float', $iota, 'iota', $n);
        $outC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_participation_f32($mC, $n, $phiC, $iotaC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2);
    }

    /**
     * SRSS: r holds n responses in mode order; out holds one combined response. C function: `rm_dynamics_srss`.
     * @param list<float> $r
     */
    public static function srss(array $r): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $rC = Marshal::in($ffi, 'double', $r, 'r');
        $n = count($r);
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_srss($rC, $n, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * SRSS: r holds n responses in mode order; out holds one combined response. C function: `rm_dynamics_srss_f32`.
     * @param list<float> $r
     */
    public static function srssF32(array $r): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $rC = Marshal::in($ffi, 'float', $r, 'r');
        $n = count($r);
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_srss_f32($rC, $n, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response. C function: `rm_dynamics_cqc`.
     * @param list<float> $r
     * @param list<float> $omega
     */
    public static function cqc(array $r, array $omega, float $zeta): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $rC = Marshal::in($ffi, 'double', $r, 'r');
        $rLen = count($r);
        $omegaC = Marshal::in($ffi, 'double', $omega, 'omega');
        $omegaLen = count($omega);
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_cqc($rC, $rLen, $omegaC, $omegaLen, $zeta, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response. C function: `rm_dynamics_cqc_f32`.
     * @param list<float> $r
     * @param list<float> $omega
     */
    public static function cqcF32(array $r, array $omega, float $zeta): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $rC = Marshal::in($ffi, 'float', $r, 'r');
        $rLen = count($r);
        $omegaC = Marshal::in($ffi, 'float', $omega, 'omega');
        $omegaLen = count($omega);
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_cqc_f32($rC, $rLen, $omegaC, $omegaLen, $zeta, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns the system from angular frequency and damping ratio. C function: `rm_dynamics_sdof_new`.
     */
    public static function sdofNew(float $omega, float $zeta): Sdof
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = $ffi->new('rm_dynamics_sdof');
        $status = $ffi->rm_dynamics_sdof_new($omega, $zeta, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return new Sdof($outC->omega, $outC->zeta);
    }

    /**
     * Returns the system from angular frequency and damping ratio. C function: `rm_dynamics_sdof_new_f32`.
     */
    public static function sdofNewF32(float $omega, float $zeta): Sdof
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = $ffi->new('rm_dynamics_sdof_f32');
        $status = $ffi->rm_dynamics_sdof_new_f32($omega, $zeta, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return new Sdof($outC->omega, $outC->zeta);
    }

    /**
     * Returns the system from period and damping ratio. C function: `rm_dynamics_sdof_from_period`.
     */
    public static function sdofFromPeriod(float $period, float $zeta): Sdof
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = $ffi->new('rm_dynamics_sdof');
        $status = $ffi->rm_dynamics_sdof_from_period($period, $zeta, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return new Sdof($outC->omega, $outC->zeta);
    }

    /**
     * Returns the system from period and damping ratio. C function: `rm_dynamics_sdof_from_period_f32`.
     */
    public static function sdofFromPeriodF32(float $period, float $zeta): Sdof
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = $ffi->new('rm_dynamics_sdof_f32');
        $status = $ffi->rm_dynamics_sdof_from_period_f32($period, $zeta, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return new Sdof($outC->omega, $outC->zeta);
    }

    /**
     * Returns the system from mass, stiffness and viscous damping. C function: `rm_dynamics_sdof_from_mass_stiffness`.
     */
    public static function sdofFromMassStiffness(float $m, float $k, float $c): Sdof
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = $ffi->new('rm_dynamics_sdof');
        $status = $ffi->rm_dynamics_sdof_from_mass_stiffness($m, $k, $c, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return new Sdof($outC->omega, $outC->zeta);
    }

    /**
     * Returns the system from mass, stiffness and viscous damping. C function: `rm_dynamics_sdof_from_mass_stiffness_f32`.
     */
    public static function sdofFromMassStiffnessF32(float $m, float $k, float $c): Sdof
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = $ffi->new('rm_dynamics_sdof_f32');
        $status = $ffi->rm_dynamics_sdof_from_mass_stiffness_f32($m, $k, $c, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return new Sdof($outC->omega, $outC->zeta);
    }

    /**
     * Returns harmonic factors [rd, phase, rv, ra, tr]. C function: `rm_dynamics_harmonic_response`.
     * @return list<float>
     */
    public static function harmonicResponse(float $zeta, float $r): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'double', 5);
        $status = $ffi->rm_dynamics_harmonic_response($zeta, $r, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 5);
    }

    /**
     * Returns harmonic factors [rd, phase, rv, ra, tr]. C function: `rm_dynamics_harmonic_response_f32`.
     * @return list<float>
     */
    public static function harmonicResponseF32(float $zeta, float $r): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'float', 5);
        $status = $ffi->rm_dynamics_harmonic_response_f32($zeta, $r, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 5);
    }

    /**
     * Returns the resonance peak `[r_peak, rd_peak]`. C function: `rm_dynamics_resonance_peak`.
     * @return list<float>
     */
    public static function resonancePeak(float $zeta): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_resonance_peak($zeta, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2);
    }

    /**
     * Returns the resonance peak `[r_peak, rd_peak]`. C function: `rm_dynamics_resonance_peak_f32`.
     * @return list<float>
     */
    public static function resonancePeakF32(float $zeta): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_resonance_peak_f32($zeta, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2);
    }

    /**
     * Returns Rayleigh coefficients [a0, a1]. C function: `rm_dynamics_rayleigh_coefficients`.
     * @return list<float>
     */
    public static function rayleighCoefficients(float $omegaI, float $omegaJ, float $zetaI, float $zetaJ): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_rayleigh_coefficients($omegaI, $omegaJ, $zetaI, $zetaJ, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2);
    }

    /**
     * Returns Rayleigh coefficients [a0, a1]. C function: `rm_dynamics_rayleigh_coefficients_f32`.
     * @return list<float>
     */
    public static function rayleighCoefficientsF32(float $omegaI, float $omegaJ, float $zetaI, float $zetaJ): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_rayleigh_coefficients_f32($omegaI, $omegaJ, $zetaI, $zetaJ, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2);
    }

    /**
     * Returns the Rayleigh damping ratio at omega. C function: `rm_dynamics_rayleigh_ratio`.
     */
    public static function rayleighRatio(float $a0, float $a1, float $omega): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_rayleigh_ratio($a0, $a1, $omega, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns the Rayleigh damping ratio at omega. C function: `rm_dynamics_rayleigh_ratio_f32`.
     */
    public static function rayleighRatioF32(float $a0, float $a1, float $omega): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_rayleigh_ratio_f32($a0, $a1, $omega, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns damping ratio from free decay peaks separated by cycles. C function: `rm_dynamics_zeta_from_decay`.
     */
    public static function zetaFromDecay(float $uFirst, float $uLast, int $cycles): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_zeta_from_decay($uFirst, $uLast, $cycles, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns damping ratio from free decay peaks separated by cycles. C function: `rm_dynamics_zeta_from_decay_f32`.
     */
    public static function zetaFromDecayF32(float $uFirst, float $uLast, int $cycles): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_zeta_from_decay_f32($uFirst, $uLast, $cycles, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns damping ratio from displacement half-power frequencies. C function: `rm_dynamics_zeta_from_half_power`.
     */
    public static function zetaFromHalfPower(float $f1, float $f2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_zeta_from_half_power($f1, $f2, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns damping ratio from displacement half-power frequencies. C function: `rm_dynamics_zeta_from_half_power_f32`.
     */
    public static function zetaFromHalfPowerF32(float $f1, float $f2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_zeta_from_half_power_f32($f1, $f2, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns the equal-damping CQC correlation coefficient. C function: `rm_dynamics_cqc_correlation`.
     */
    public static function cqcCorrelation(float $beta, float $zeta): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_cqc_correlation($beta, $zeta, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns the equal-damping CQC correlation coefficient. C function: `rm_dynamics_cqc_correlation_f32`.
     */
    public static function cqcCorrelationF32(float $beta, float $zeta): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_cqc_correlation_f32($beta, $zeta, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns the natural period. C function: `rm_dynamics_sdof_period`.
     */
    public static function sdofPeriod(Sdof $sys): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_sdof_period(FFI::addr($sysC), $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns the natural period. C function: `rm_dynamics_sdof_period_f32`.
     */
    public static function sdofPeriodF32(Sdof $sys): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_sdof_period_f32(FFI::addr($sysC), $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns damped angular frequency, or zero for critical or overdamping. C function: `rm_dynamics_sdof_damped_omega`.
     */
    public static function sdofDampedOmega(Sdof $sys): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_sdof_damped_omega(FFI::addr($sysC), $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns damped angular frequency, or zero for critical or overdamping. C function: `rm_dynamics_sdof_damped_omega_f32`.
     */
    public static function sdofDampedOmegaF32(Sdof $sys): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_sdof_damped_omega_f32(FFI::addr($sysC), $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * Returns free vibration [u, v, a] at time t. C function: `rm_dynamics_free_response`.
     * @return list<float>
     */
    public static function freeResponse(Sdof $sys, float $u0, float $v0, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $outC = Marshal::buf($ffi, 'double', 3);
        $status = $ffi->rm_dynamics_free_response(FFI::addr($sysC), $u0, $v0, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 3);
    }

    /**
     * Returns free vibration [u, v, a] at time t. C function: `rm_dynamics_free_response_f32`.
     * @return list<float>
     */
    public static function freeResponseF32(Sdof $sys, float $u0, float $v0, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $outC = Marshal::buf($ffi, 'float', 3);
        $status = $ffi->rm_dynamics_free_response_f32(FFI::addr($sysC), $u0, $v0, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 3);
    }

    /**
     * Returns step response [u, v] per unit static deflection. C function: `rm_dynamics_step_response`.
     * @return list<float>
     */
    public static function stepResponse(Sdof $sys, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $outC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_step_response(FFI::addr($sysC), $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2);
    }

    /**
     * Returns step response [u, v] per unit static deflection. C function: `rm_dynamics_step_response_f32`.
     * @return list<float>
     */
    public static function stepResponseF32(Sdof $sys, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $outC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_step_response_f32(FFI::addr($sysC), $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2);
    }

    /**
     * Returns rectangular pulse response [u, v] per unit static deflection. C function: `rm_dynamics_rectangular_pulse_response`.
     * @return list<float>
     */
    public static function rectangularPulseResponse(Sdof $sys, float $td, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $outC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_rectangular_pulse_response(FFI::addr($sysC), $td, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2);
    }

    /**
     * Returns rectangular pulse response [u, v] per unit static deflection. C function: `rm_dynamics_rectangular_pulse_response_f32`.
     * @return list<float>
     */
    public static function rectangularPulseResponseF32(Sdof $sys, float $td, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $outC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_rectangular_pulse_response_f32(FFI::addr($sysC), $td, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2);
    }

    /**
     * Returns ramp step response [u, v] per unit static deflection. C function: `rm_dynamics_ramp_step_response`.
     * @return list<float>
     */
    public static function rampStepResponse(Sdof $sys, float $tr, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $outC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_ramp_step_response(FFI::addr($sysC), $tr, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2);
    }

    /**
     * Returns ramp step response [u, v] per unit static deflection. C function: `rm_dynamics_ramp_step_response_f32`.
     * @return list<float>
     */
    public static function rampStepResponseF32(Sdof $sys, float $tr, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $outC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_ramp_step_response_f32(FFI::addr($sysC), $tr, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2);
    }

    /**
     * m,k,c have n n values. C function: `rm_dynamics_rayleigh_damping_matrix`.
     * @param list<float> $m
     * @param list<float> $k
     * @return list<float>
     */
    public static function rayleighDampingMatrix(float $a0, float $a1, array $m, array $k, int $n): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::in($ffi, 'double', $m, 'm', $n * $n);
        $kC = Marshal::in($ffi, 'double', $k, 'k', $n * $n);
        $cC = Marshal::buf($ffi, 'double', $n * $n);
        $status = $ffi->rm_dynamics_rayleigh_damping_matrix($a0, $a1, $mC, $kC, $n, $cC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $cC, $n * $n);
    }

    /**
     * m,k,c have n n values. C function: `rm_dynamics_rayleigh_damping_matrix_f32`.
     * @param list<float> $m
     * @param list<float> $k
     * @return list<float>
     */
    public static function rayleighDampingMatrixF32(float $a0, float $a1, array $m, array $k, int $n): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::in($ffi, 'float', $m, 'm', $n * $n);
        $kC = Marshal::in($ffi, 'float', $k, 'k', $n * $n);
        $cC = Marshal::buf($ffi, 'float', $n * $n);
        $status = $ffi->rm_dynamics_rayleigh_damping_matrix_f32($a0, $a1, $mC, $kC, $n, $cC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $cC, $n * $n);
    }

    /**
     * m,phi,work,c have n n values; omega2,zeta have n. C function: `rm_dynamics_modal_damping_matrix`.
     * @param list<float> $m
     * @param list<float> $phi
     * @param list<float> $omega2
     * @param list<float> $zeta
     * @return list<float>
     */
    public static function modalDampingMatrix(array $m, array $phi, array $omega2, array $zeta, int $n): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::in($ffi, 'double', $m, 'm', $n * $n);
        $phiC = Marshal::in($ffi, 'double', $phi, 'phi', $n * $n);
        $omega2C = Marshal::in($ffi, 'double', $omega2, 'omega2', $n);
        $zetaC = Marshal::in($ffi, 'double', $zeta, 'zeta', $n);
        $workC = Marshal::buf($ffi, 'double', $n * $n);
        $cC = Marshal::buf($ffi, 'double', $n * $n);
        $status = $ffi->rm_dynamics_modal_damping_matrix($mC, $phiC, $omega2C, $zetaC, $n, $workC, $cC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $cC, $n * $n);
    }

    /**
     * m,phi,work,c have n n values; omega2,zeta have n. C function: `rm_dynamics_modal_damping_matrix_f32`.
     * @param list<float> $m
     * @param list<float> $phi
     * @param list<float> $omega2
     * @param list<float> $zeta
     * @return list<float>
     */
    public static function modalDampingMatrixF32(array $m, array $phi, array $omega2, array $zeta, int $n): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::in($ffi, 'float', $m, 'm', $n * $n);
        $phiC = Marshal::in($ffi, 'float', $phi, 'phi', $n * $n);
        $omega2C = Marshal::in($ffi, 'float', $omega2, 'omega2', $n);
        $zetaC = Marshal::in($ffi, 'float', $zeta, 'zeta', $n);
        $workC = Marshal::buf($ffi, 'float', $n * $n);
        $cC = Marshal::buf($ffi, 'float', $n * $n);
        $status = $ffi->rm_dynamics_modal_damping_matrix_f32($mC, $phiC, $omega2C, $zetaC, $n, $workC, $cC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $cC, $n * $n);
    }

    /**
     * c,phi have n n values; omega2,zeta have n. C function: `rm_dynamics_modal_damping_ratios`.
     * @param list<float> $c
     * @param list<float> $phi
     * @param list<float> $omega2
     * @return list<float>
     */
    public static function modalDampingRatios(array $c, array $phi, array $omega2, int $n): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $cC = Marshal::in($ffi, 'double', $c, 'c', $n * $n);
        $phiC = Marshal::in($ffi, 'double', $phi, 'phi', $n * $n);
        $omega2C = Marshal::in($ffi, 'double', $omega2, 'omega2', $n);
        $zetaC = Marshal::buf($ffi, 'double', $n);
        $status = $ffi->rm_dynamics_modal_damping_ratios($cC, $phiC, $omega2C, $n, $zetaC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $zetaC, $n);
    }

    /**
     * c,phi have n n values; omega2,zeta have n. C function: `rm_dynamics_modal_damping_ratios_f32`.
     * @param list<float> $c
     * @param list<float> $phi
     * @param list<float> $omega2
     * @return list<float>
     */
    public static function modalDampingRatiosF32(array $c, array $phi, array $omega2, int $n): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $cC = Marshal::in($ffi, 'float', $c, 'c', $n * $n);
        $phiC = Marshal::in($ffi, 'float', $phi, 'phi', $n * $n);
        $omega2C = Marshal::in($ffi, 'float', $omega2, 'omega2', $n);
        $zetaC = Marshal::buf($ffi, 'float', $n);
        $status = $ffi->rm_dynamics_modal_damping_ratios_f32($cC, $phiC, $omega2C, $n, $zetaC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $zetaC, $n);
    }

    /**
     * p has samples values; out has samples rows `[u,v,a,plastic displacement]`. C function: `rm_dynamics_newmark_bilinear`.
     * @param list<float> $p
     * @return list<float>
     */
    public static function newmarkBilinear(Sdof $sys, float $yieldForce, float $hardening, float $dt, array $p): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $pC = Marshal::in($ffi, 'double', $p, 'p');
        $samples = count($p);
        $outC = Marshal::buf($ffi, 'double', 4 * $samples);
        $status = $ffi->rm_dynamics_newmark_bilinear(FFI::addr($sysC), $yieldForce, $hardening, $dt, $pC, $samples, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 4 * $samples);
    }

    /**
     * p has samples values; out has samples rows `[u,v,a,plastic displacement]`. C function: `rm_dynamics_newmark_bilinear_f32`.
     * @param list<float> $p
     * @return list<float>
     */
    public static function newmarkBilinearF32(Sdof $sys, float $yieldForce, float $hardening, float $dt, array $p): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $pC = Marshal::in($ffi, 'float', $p, 'p');
        $samples = count($p);
        $outC = Marshal::buf($ffi, 'float', 4 * $samples);
        $status = $ffi->rm_dynamics_newmark_bilinear_f32(FFI::addr($sysC), $yieldForce, $hardening, $dt, $pC, $samples, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 4 * $samples);
    }

    /**
     * m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error. C function: `rm_dynamics_newmark_mdof`.
     * @param list<float> $m
     * @param list<float> $c
     * @param list<float> $k
     * @param list<float> $p
     * @param list<float> $u0
     * @param list<float> $v0
     * @return list<float>
     */
    public static function newmarkMdof(array $m, array $c, array $k, int $n, float $dt, array $p, array $u0, array $v0): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::in($ffi, 'double', $m, 'm', $n * $n);
        $cC = Marshal::in($ffi, 'double', $c, 'c', $n * $n);
        $kC = Marshal::in($ffi, 'double', $k, 'k', $n * $n);
        $pC = Marshal::in($ffi, 'double', $p, 'p');
        $pLen = count($p);
        $u0C = Marshal::in($ffi, 'double', $u0, 'u0', $n);
        $v0C = Marshal::in($ffi, 'double', $v0, 'v0', $n);
        $workC = Marshal::buf($ffi, 'double', self::newmarkMdofWorkLen($n));
        $outC = Marshal::buf($ffi, 'double', 3 * $pLen);
        $status = $ffi->rm_dynamics_newmark_mdof($mC, $cC, $kC, $n, $dt, $pC, $pLen, $u0C, $v0C, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 3 * $pLen);
    }

    /**
     * m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error. C function: `rm_dynamics_newmark_mdof_f32`.
     * @param list<float> $m
     * @param list<float> $c
     * @param list<float> $k
     * @param list<float> $p
     * @param list<float> $u0
     * @param list<float> $v0
     * @return list<float>
     */
    public static function newmarkMdofF32(array $m, array $c, array $k, int $n, float $dt, array $p, array $u0, array $v0): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::in($ffi, 'float', $m, 'm', $n * $n);
        $cC = Marshal::in($ffi, 'float', $c, 'c', $n * $n);
        $kC = Marshal::in($ffi, 'float', $k, 'k', $n * $n);
        $pC = Marshal::in($ffi, 'float', $p, 'p');
        $pLen = count($p);
        $u0C = Marshal::in($ffi, 'float', $u0, 'u0', $n);
        $v0C = Marshal::in($ffi, 'float', $v0, 'v0', $n);
        $workC = Marshal::buf($ffi, 'float', self::newmarkMdofWorkLen($n));
        $outC = Marshal::buf($ffi, 'float', 3 * $pLen);
        $status = $ffi->rm_dynamics_newmark_mdof_f32($mC, $cC, $kC, $n, $dt, $pC, $pLen, $u0C, $v0C, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 3 * $pLen);
    }

    /**
     * ag has samples values; out has samples rows `[kinetic,strain,damping,input]`. C function: `rm_dynamics_energy_history`.
     * @param list<float> $ag
     * @return list<float>
     */
    public static function energyHistory(Sdof $sys, float $dt, array $ag): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $agC = Marshal::in($ffi, 'double', $ag, 'ag');
        $samples = count($ag);
        $outC = Marshal::buf($ffi, 'double', 4 * $samples);
        $status = $ffi->rm_dynamics_energy_history(FFI::addr($sysC), $dt, $agC, $samples, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 4 * $samples);
    }

    /**
     * ag has samples values; out has samples rows `[kinetic,strain,damping,input]`. C function: `rm_dynamics_energy_history_f32`.
     * @param list<float> $ag
     * @return list<float>
     */
    public static function energyHistoryF32(Sdof $sys, float $dt, array $ag): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $agC = Marshal::in($ffi, 'float', $ag, 'ag');
        $samples = count($ag);
        $outC = Marshal::buf($ffi, 'float', 4 * $samples);
        $status = $ffi->rm_dynamics_energy_history_f32(FFI::addr($sysC), $dt, $agC, $samples, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 4 * $samples);
    }

    /**
     * ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error. C function: `rm_dynamics_input_energy_spectrum`.
     * @param list<float> $ag
     * @param list<float> $periods
     * @return list<float>
     */
    public static function inputEnergySpectrum(array $ag, float $dt, float $zeta, array $periods): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $agC = Marshal::in($ffi, 'double', $ag, 'ag');
        $samples = count($ag);
        $periodsC = Marshal::in($ffi, 'double', $periods, 'periods');
        $periodsLen = count($periods);
        $outC = Marshal::buf($ffi, 'double', 2 * $periodsLen);
        $status = $ffi->rm_dynamics_input_energy_spectrum($agC, $samples, $dt, $zeta, $periodsC, $periodsLen, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2 * $periodsLen);
    }

    /**
     * ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error. C function: `rm_dynamics_input_energy_spectrum_f32`.
     * @param list<float> $ag
     * @param list<float> $periods
     * @return list<float>
     */
    public static function inputEnergySpectrumF32(array $ag, float $dt, float $zeta, array $periods): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $agC = Marshal::in($ffi, 'float', $ag, 'ag');
        $samples = count($ag);
        $periodsC = Marshal::in($ffi, 'float', $periods, 'periods');
        $periodsLen = count($periods);
        $outC = Marshal::buf($ffi, 'float', 2 * $periodsLen);
        $status = $ffi->rm_dynamics_input_energy_spectrum_f32($agC, $samples, $dt, $zeta, $periodsC, $periodsLen, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2 * $periodsLen);
    }

    /**
     * omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error. C function: `rm_dynamics_modal_time_history`.
     * @param list<float> $omega2
     * @param list<float> $phi
     * @param list<float> $gamma
     * @param list<float> $ag
     * @return list<float>
     */
    public static function modalTimeHistory(array $omega2, array $phi, int $n, array $gamma, float $zeta, array $ag, float $dt, int $dof): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omega2C = Marshal::in($ffi, 'double', $omega2, 'omega2', $n);
        $phiC = Marshal::in($ffi, 'double', $phi, 'phi', $n * $n);
        $gammaC = Marshal::in($ffi, 'double', $gamma, 'gamma', $n);
        $agC = Marshal::in($ffi, 'double', $ag, 'ag');
        $samples = count($ag);
        $workC = Marshal::buf($ffi, 'double', 3 * $samples);
        $outC = Marshal::buf($ffi, 'double', $samples);
        $status = $ffi->rm_dynamics_modal_time_history($omega2C, $phiC, $n, $gammaC, $zeta, $agC, $samples, $dt, $dof, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, $samples);
    }

    /**
     * omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error. C function: `rm_dynamics_modal_time_history_f32`.
     * @param list<float> $omega2
     * @param list<float> $phi
     * @param list<float> $gamma
     * @param list<float> $ag
     * @return list<float>
     */
    public static function modalTimeHistoryF32(array $omega2, array $phi, int $n, array $gamma, float $zeta, array $ag, float $dt, int $dof): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omega2C = Marshal::in($ffi, 'float', $omega2, 'omega2', $n);
        $phiC = Marshal::in($ffi, 'float', $phi, 'phi', $n * $n);
        $gammaC = Marshal::in($ffi, 'float', $gamma, 'gamma', $n);
        $agC = Marshal::in($ffi, 'float', $ag, 'ag');
        $samples = count($ag);
        $workC = Marshal::buf($ffi, 'float', 3 * $samples);
        $outC = Marshal::buf($ffi, 'float', $samples);
        $status = $ffi->rm_dynamics_modal_time_history_f32($omega2C, $phiC, $n, $gammaC, $zeta, $agC, $samples, $dt, $dof, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, $samples);
    }

    /**
     * omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs. C function: `rm_dynamics_modal_force_frf`.
     * @param list<float> $omega2
     * @param list<float> $phi
     * @param list<float> $force
     * @return list<float>
     */
    public static function modalForceFrf(array $omega2, array $phi, int $n, float $zeta, array $force, float $w): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omega2C = Marshal::in($ffi, 'double', $omega2, 'omega2', $n);
        $phiC = Marshal::in($ffi, 'double', $phi, 'phi', $n * $n);
        $forceC = Marshal::in($ffi, 'double', $force, 'force', $n);
        $outC = Marshal::buf($ffi, 'double', 2 * $n);
        $status = $ffi->rm_dynamics_modal_force_frf($omega2C, $phiC, $n, $zeta, $forceC, $w, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2 * $n);
    }

    /**
     * omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs. C function: `rm_dynamics_modal_force_frf_f32`.
     * @param list<float> $omega2
     * @param list<float> $phi
     * @param list<float> $force
     * @return list<float>
     */
    public static function modalForceFrfF32(array $omega2, array $phi, int $n, float $zeta, array $force, float $w): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omega2C = Marshal::in($ffi, 'float', $omega2, 'omega2', $n);
        $phiC = Marshal::in($ffi, 'float', $phi, 'phi', $n * $n);
        $forceC = Marshal::in($ffi, 'float', $force, 'force', $n);
        $outC = Marshal::buf($ffi, 'float', 2 * $n);
        $status = $ffi->rm_dynamics_modal_force_frf_f32($omega2C, $phiC, $n, $zeta, $forceC, $w, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2 * $n);
    }

    /**
     * omega2,gamma have n values; phi has n n; out has n `[real,imaginary]` pairs. C function: `rm_dynamics_modal_ground_frf`.
     * @param list<float> $omega2
     * @param list<float> $phi
     * @param list<float> $gamma
     * @return list<float>
     */
    public static function modalGroundFrf(array $omega2, array $phi, int $n, array $gamma, float $zeta, float $w): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omega2C = Marshal::in($ffi, 'double', $omega2, 'omega2', $n);
        $phiC = Marshal::in($ffi, 'double', $phi, 'phi', $n * $n);
        $gammaC = Marshal::in($ffi, 'double', $gamma, 'gamma', $n);
        $outC = Marshal::buf($ffi, 'double', 2 * $n);
        $status = $ffi->rm_dynamics_modal_ground_frf($omega2C, $phiC, $n, $gammaC, $zeta, $w, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2 * $n);
    }

    /**
     * omega2,gamma have n values; phi has n n; out has n `[real,imaginary]` pairs. C function: `rm_dynamics_modal_ground_frf_f32`.
     * @param list<float> $omega2
     * @param list<float> $phi
     * @param list<float> $gamma
     * @return list<float>
     */
    public static function modalGroundFrfF32(array $omega2, array $phi, int $n, array $gamma, float $zeta, float $w): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omega2C = Marshal::in($ffi, 'float', $omega2, 'omega2', $n);
        $phiC = Marshal::in($ffi, 'float', $phi, 'phi', $n * $n);
        $gammaC = Marshal::in($ffi, 'float', $gamma, 'gamma', $n);
        $outC = Marshal::buf($ffi, 'float', 2 * $n);
        $status = $ffi->rm_dynamics_modal_ground_frf_f32($omega2C, $phiC, $n, $gammaC, $zeta, $w, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2 * $n);
    }

    /**
     * ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error. C function: `rm_dynamics_response_spectrum_total`.
     * @param list<float> $ag
     * @param list<float> $periods
     * @return list<float>
     */
    public static function responseSpectrumTotal(array $ag, float $dt, float $zeta, array $periods): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $agC = Marshal::in($ffi, 'double', $ag, 'ag');
        $samples = count($ag);
        $periodsC = Marshal::in($ffi, 'double', $periods, 'periods');
        $periodsLen = count($periods);
        $workC = Marshal::buf($ffi, 'double', 3 * $samples);
        $outC = Marshal::buf($ffi, 'double', 2 * $periodsLen);
        $status = $ffi->rm_dynamics_response_spectrum_total($agC, $samples, $dt, $zeta, $periodsC, $periodsLen, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2 * $periodsLen);
    }

    /**
     * ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error. C function: `rm_dynamics_response_spectrum_total_f32`.
     * @param list<float> $ag
     * @param list<float> $periods
     * @return list<float>
     */
    public static function responseSpectrumTotalF32(array $ag, float $dt, float $zeta, array $periods): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $agC = Marshal::in($ffi, 'float', $ag, 'ag');
        $samples = count($ag);
        $periodsC = Marshal::in($ffi, 'float', $periods, 'periods');
        $periodsLen = count($periods);
        $workC = Marshal::buf($ffi, 'float', 3 * $samples);
        $outC = Marshal::buf($ffi, 'float', 2 * $periodsLen);
        $status = $ffi->rm_dynamics_response_spectrum_total_f32($agC, $samples, $dt, $zeta, $periodsC, $periodsLen, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2 * $periodsLen);
    }

    /**
     * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error. C function: `rm_dynamics_ductility_demand`.
     * @param list<float> $ag
     */
    public static function ductilityDemand(Sdof $sys, float $yieldForce, float $hardening, float $dt, array $ag): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $agC = Marshal::in($ffi, 'double', $ag, 'ag');
        $samples = count($ag);
        $workC = Marshal::buf($ffi, 'double', 4 * $samples);
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_ductility_demand(FFI::addr($sysC), $yieldForce, $hardening, $dt, $agC, $samples, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error. C function: `rm_dynamics_ductility_demand_f32`.
     * @param list<float> $ag
     */
    public static function ductilityDemandF32(Sdof $sys, float $yieldForce, float $hardening, float $dt, array $ag): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $agC = Marshal::in($ffi, 'float', $ag, 'ag');
        $samples = count($ag);
        $workC = Marshal::buf($ffi, 'float', 4 * $samples);
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_ductility_demand_f32(FFI::addr($sysC), $yieldForce, $hardening, $dt, $agC, $samples, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error. C function: `rm_dynamics_yield_strength_for_ductility`.
     * @param list<float> $ag
     */
    public static function yieldStrengthForDuctility(Sdof $sys, float $mu, float $hardening, float $dt, array $ag): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $agC = Marshal::in($ffi, 'double', $ag, 'ag');
        $samples = count($ag);
        $workC = Marshal::buf($ffi, 'double', 4 * $samples);
        $outC = Marshal::buf($ffi, 'double', 1);
        $status = $ffi->rm_dynamics_yield_strength_for_ductility(FFI::addr($sysC), $mu, $hardening, $dt, $agC, $samples, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error. C function: `rm_dynamics_yield_strength_for_ductility_f32`.
     * @param list<float> $ag
     */
    public static function yieldStrengthForDuctilityF32(Sdof $sys, float $mu, float $hardening, float $dt, array $ag): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $agC = Marshal::in($ffi, 'float', $ag, 'ag');
        $samples = count($ag);
        $workC = Marshal::buf($ffi, 'float', 4 * $samples);
        $outC = Marshal::buf($ffi, 'float', 1);
        $status = $ffi->rm_dynamics_yield_strength_for_ductility_f32(FFI::addr($sysC), $mu, $hardening, $dt, $agC, $samples, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return $outC[0];
    }

    /**
     * ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error. C function: `rm_dynamics_constant_ductility_spectrum`.
     * @param list<float> $ag
     * @param list<float> $periods
     * @return list<float>
     */
    public static function constantDuctilitySpectrum(array $ag, float $dt, float $zeta, float $mu, float $hardening, array $periods): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $agC = Marshal::in($ffi, 'double', $ag, 'ag');
        $samples = count($ag);
        $periodsC = Marshal::in($ffi, 'double', $periods, 'periods');
        $periodsLen = count($periods);
        $workC = Marshal::buf($ffi, 'double', 4 * $samples);
        $outC = Marshal::buf($ffi, 'double', 3 * $periodsLen);
        $status = $ffi->rm_dynamics_constant_ductility_spectrum($agC, $samples, $dt, $zeta, $mu, $hardening, $periodsC, $periodsLen, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 3 * $periodsLen);
    }

    /**
     * ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error. C function: `rm_dynamics_constant_ductility_spectrum_f32`.
     * @param list<float> $ag
     * @param list<float> $periods
     * @return list<float>
     */
    public static function constantDuctilitySpectrumF32(array $ag, float $dt, float $zeta, float $mu, float $hardening, array $periods): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $agC = Marshal::in($ffi, 'float', $ag, 'ag');
        $samples = count($ag);
        $periodsC = Marshal::in($ffi, 'float', $periods, 'periods');
        $periodsLen = count($periods);
        $workC = Marshal::buf($ffi, 'float', 4 * $samples);
        $outC = Marshal::buf($ffi, 'float', 3 * $periodsLen);
        $status = $ffi->rm_dynamics_constant_ductility_spectrum_f32($agC, $samples, $dt, $zeta, $mu, $hardening, $periodsC, $periodsLen, $workC, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 3 * $periodsLen);
    }

    /**
     * Returns `half_sine_pulse_response` `[u,v]`. C function: `rm_dynamics_half_sine_pulse_response`.
     * @return list<float>
     */
    public static function halfSinePulseResponse(Sdof $sys, float $td, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $outC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_half_sine_pulse_response(FFI::addr($sysC), $td, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2);
    }

    /**
     * Returns `half_sine_pulse_response` `[u,v]`. C function: `rm_dynamics_half_sine_pulse_response_f32`.
     * @return list<float>
     */
    public static function halfSinePulseResponseF32(Sdof $sys, float $td, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $outC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_half_sine_pulse_response_f32(FFI::addr($sysC), $td, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2);
    }

    /**
     * Returns `triangular_pulse_response` `[u,v]`. C function: `rm_dynamics_triangular_pulse_response`.
     * @return list<float>
     */
    public static function triangularPulseResponse(Sdof $sys, float $td, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof');
        $outC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_triangular_pulse_response(FFI::addr($sysC), $td, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('double', $outC, 2);
    }

    /**
     * Returns `triangular_pulse_response` `[u,v]`. C function: `rm_dynamics_triangular_pulse_response_f32`.
     * @return list<float>
     */
    public static function triangularPulseResponseF32(Sdof $sys, float $td, float $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::sdof($ffi, $sys, 'rm_dynamics_sdof_f32');
        $outC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_triangular_pulse_response_f32(FFI::addr($sysC), $td, $t, $outC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::read('float', $outC, 2);
    }

    /**
     * @generated by tools/gen_c_number_forms.py. Do not edit. C function: `rm_dynamics_modes_work_len`.
     */
    public static function modesWorkLen(int $n): int
    {
        $ffi = Library::ffi();
        return $ffi->rm_dynamics_modes_work_len($n);
    }

    /**
     * @generated by tools/gen_c_number_forms.py. Do not edit. C function: `rm_dynamics_newmark_mdof_work_len`.
     */
    public static function newmarkMdofWorkLen(int $n): int
    {
        $ffi = Library::ffi();
        return $ffi->rm_dynamics_newmark_mdof_work_len($n);
    }

    /**
     * @generated by tools/gen_c_number_forms.py. Do not edit. C function: `rm_dynamics_version`.
     */
    public static function version(): string
    {
        $ffi = Library::ffi();
        return $ffi->rm_dynamics_version();
    }

    /**
     * Call the C function. C function: `rm_dynamics_note_text`.
     */
    public static function noteText(int $note): string
    {
        $ffi = Library::ffi();
        return $ffi->rm_dynamics_note_text($note);
    }

    /**
     * Uncertain rayleigh_coefficients. C function: `rm_dynamics_rayleigh_coefficients_u`.
     * @return list<Uncertain>
     */
    public static function rayleighCoefficientsUncertain(Measured $omegaI, Measured $omegaJ, Measured $zetaI, Measured $zetaJ): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omegaIC = Marshal::measured($ffi, 'rm_measured', $omegaI);
        $omegaJC = Marshal::measured($ffi, 'rm_measured', $omegaJ);
        $zetaIC = Marshal::measured($ffi, 'rm_measured', $zetaI);
        $zetaJC = Marshal::measured($ffi, 'rm_measured', $zetaJ);
        $outC = $ffi->new('rm_dynamics_rayleigh_coefficients_u_out');
        $status = $ffi->rm_dynamics_rayleigh_coefficients_u($omegaIC, $omegaJC, $zetaIC, $zetaJC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->a0), Marshal::uncertain($ffi, $outC->a1)];
    }

    /**
     * Uncertain rayleigh_coefficients. C function: `rm_dynamics_rayleigh_coefficients_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function rayleighCoefficientsPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'double', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 8);
        $status = $ffi->rm_dynamics_rayleigh_coefficients_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain rayleigh_coefficients. C function: `rm_dynamics_rayleigh_coefficients_f32_u`.
     * @return list<Uncertain>
     */
    public static function rayleighCoefficientsF32Uncertain(Measured $omegaI, Measured $omegaJ, Measured $zetaI, Measured $zetaJ): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omegaIC = Marshal::measured($ffi, 'rm_measured_f32', $omegaI);
        $omegaJC = Marshal::measured($ffi, 'rm_measured_f32', $omegaJ);
        $zetaIC = Marshal::measured($ffi, 'rm_measured_f32', $zetaI);
        $zetaJC = Marshal::measured($ffi, 'rm_measured_f32', $zetaJ);
        $outC = $ffi->new('rm_dynamics_rayleigh_coefficients_u_out_f32');
        $status = $ffi->rm_dynamics_rayleigh_coefficients_f32_u($omegaIC, $omegaJC, $zetaIC, $zetaJC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->a0), Marshal::uncertain($ffi, $outC->a1)];
    }

    /**
     * Uncertain rayleigh_coefficients. C function: `rm_dynamics_rayleigh_coefficients_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function rayleighCoefficientsF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'float', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 8);
        $status = $ffi->rm_dynamics_rayleigh_coefficients_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain rayleigh_ratio. C function: `rm_dynamics_rayleigh_ratio_u`.
     */
    public static function rayleighRatioUncertain(Measured $a0, Measured $a1, Measured $omega): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $a0C = Marshal::measured($ffi, 'rm_measured', $a0);
        $a1C = Marshal::measured($ffi, 'rm_measured', $a1);
        $omegaC = Marshal::measured($ffi, 'rm_measured', $omega);
        $outC = $ffi->new('rm_measured_out');
        $status = $ffi->rm_dynamics_rayleigh_ratio_u($a0C, $a1C, $omegaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain rayleigh_ratio. C function: `rm_dynamics_rayleigh_ratio_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function rayleighRatioPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 3);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 3);
        $corrC = Marshal::corr($ffi, 'double', $corr, 3);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 6);
        $status = $ffi->rm_dynamics_rayleigh_ratio_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 3, 2);
    }

    /**
     * Uncertain rayleigh_ratio. C function: `rm_dynamics_rayleigh_ratio_f32_u`.
     */
    public static function rayleighRatioF32Uncertain(Measured $a0, Measured $a1, Measured $omega): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $a0C = Marshal::measured($ffi, 'rm_measured_f32', $a0);
        $a1C = Marshal::measured($ffi, 'rm_measured_f32', $a1);
        $omegaC = Marshal::measured($ffi, 'rm_measured_f32', $omega);
        $outC = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_dynamics_rayleigh_ratio_f32_u($a0C, $a1C, $omegaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain rayleigh_ratio. C function: `rm_dynamics_rayleigh_ratio_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function rayleighRatioF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 3);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 3);
        $corrC = Marshal::corr($ffi, 'float', $corr, 3);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 6);
        $status = $ffi->rm_dynamics_rayleigh_ratio_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 3, 2);
    }

    /**
     * Uncertain zeta_from_decay. C function: `rm_dynamics_zeta_from_decay_u`.
     */
    public static function zetaFromDecayUncertain(Measured $uFirst, Measured $uLast, int $cycles): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $uFirstC = Marshal::measured($ffi, 'rm_measured', $uFirst);
        $uLastC = Marshal::measured($ffi, 'rm_measured', $uLast);
        $outC = $ffi->new('rm_measured_out');
        $status = $ffi->rm_dynamics_zeta_from_decay_u($uFirstC, $uLastC, $cycles, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain zeta_from_decay. C function: `rm_dynamics_zeta_from_decay_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function zetaFromDecayPropagate(array $value, array $stdDev, int $cycles, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'double', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 4);
        $status = $ffi->rm_dynamics_zeta_from_decay_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, $cycles, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain zeta_from_decay. C function: `rm_dynamics_zeta_from_decay_f32_u`.
     */
    public static function zetaFromDecayF32Uncertain(Measured $uFirst, Measured $uLast, int $cycles): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $uFirstC = Marshal::measured($ffi, 'rm_measured_f32', $uFirst);
        $uLastC = Marshal::measured($ffi, 'rm_measured_f32', $uLast);
        $outC = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_dynamics_zeta_from_decay_f32_u($uFirstC, $uLastC, $cycles, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain zeta_from_decay. C function: `rm_dynamics_zeta_from_decay_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function zetaFromDecayF32Propagate(array $value, array $stdDev, int $cycles, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'float', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 4);
        $status = $ffi->rm_dynamics_zeta_from_decay_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, $cycles, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain zeta_from_half_power. C function: `rm_dynamics_zeta_from_half_power_u`.
     */
    public static function zetaFromHalfPowerUncertain(Measured $f1, Measured $f2): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $f1C = Marshal::measured($ffi, 'rm_measured', $f1);
        $f2C = Marshal::measured($ffi, 'rm_measured', $f2);
        $outC = $ffi->new('rm_measured_out');
        $status = $ffi->rm_dynamics_zeta_from_half_power_u($f1C, $f2C, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain zeta_from_half_power. C function: `rm_dynamics_zeta_from_half_power_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function zetaFromHalfPowerPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'double', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 4);
        $status = $ffi->rm_dynamics_zeta_from_half_power_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain zeta_from_half_power. C function: `rm_dynamics_zeta_from_half_power_f32_u`.
     */
    public static function zetaFromHalfPowerF32Uncertain(Measured $f1, Measured $f2): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $f1C = Marshal::measured($ffi, 'rm_measured_f32', $f1);
        $f2C = Marshal::measured($ffi, 'rm_measured_f32', $f2);
        $outC = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_dynamics_zeta_from_half_power_f32_u($f1C, $f2C, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain zeta_from_half_power. C function: `rm_dynamics_zeta_from_half_power_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function zetaFromHalfPowerF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'float', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 4);
        $status = $ffi->rm_dynamics_zeta_from_half_power_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain cqc_correlation. C function: `rm_dynamics_cqc_correlation_u`.
     */
    public static function cqcCorrelationUncertain(Measured $beta, Measured $zeta): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $betaC = Marshal::measured($ffi, 'rm_measured', $beta);
        $zetaC = Marshal::measured($ffi, 'rm_measured', $zeta);
        $outC = $ffi->new('rm_measured_out');
        $status = $ffi->rm_dynamics_cqc_correlation_u($betaC, $zetaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain cqc_correlation. C function: `rm_dynamics_cqc_correlation_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function cqcCorrelationPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'double', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 4);
        $status = $ffi->rm_dynamics_cqc_correlation_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain cqc_correlation. C function: `rm_dynamics_cqc_correlation_f32_u`.
     */
    public static function cqcCorrelationF32Uncertain(Measured $beta, Measured $zeta): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $betaC = Marshal::measured($ffi, 'rm_measured_f32', $beta);
        $zetaC = Marshal::measured($ffi, 'rm_measured_f32', $zeta);
        $outC = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_dynamics_cqc_correlation_f32_u($betaC, $zetaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain cqc_correlation. C function: `rm_dynamics_cqc_correlation_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function cqcCorrelationF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'float', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 4);
        $status = $ffi->rm_dynamics_cqc_correlation_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain harmonic_response. C function: `rm_dynamics_harmonic_response_u`.
     * @return list<Uncertain>
     */
    public static function harmonicResponseUncertain(Measured $zeta, Measured $r): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $zetaC = Marshal::measured($ffi, 'rm_measured', $zeta);
        $rC = Marshal::measured($ffi, 'rm_measured', $r);
        $outC = $ffi->new('rm_dynamics_harmonic_response_u_out');
        $status = $ffi->rm_dynamics_harmonic_response_u($zetaC, $rC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->rd), Marshal::uncertain($ffi, $outC->phase), Marshal::uncertain($ffi, $outC->rv), Marshal::uncertain($ffi, $outC->ra), Marshal::uncertain($ffi, $outC->tr)];
    }

    /**
     * Uncertain harmonic_response. C function: `rm_dynamics_harmonic_response_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function harmonicResponsePropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'double', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'double', 5);
        $outStdDevC = Marshal::buf($ffi, 'double', 5);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 5);
        $gradC = Marshal::buf($ffi, 'double', 10);
        $status = $ffi->rm_dynamics_harmonic_response_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 5);
    }

    /**
     * Uncertain harmonic_response. C function: `rm_dynamics_harmonic_response_f32_u`.
     * @return list<Uncertain>
     */
    public static function harmonicResponseF32Uncertain(Measured $zeta, Measured $r): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $zetaC = Marshal::measured($ffi, 'rm_measured_f32', $zeta);
        $rC = Marshal::measured($ffi, 'rm_measured_f32', $r);
        $outC = $ffi->new('rm_dynamics_harmonic_response_u_out_f32');
        $status = $ffi->rm_dynamics_harmonic_response_f32_u($zetaC, $rC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->rd), Marshal::uncertain($ffi, $outC->phase), Marshal::uncertain($ffi, $outC->rv), Marshal::uncertain($ffi, $outC->ra), Marshal::uncertain($ffi, $outC->tr)];
    }

    /**
     * Uncertain harmonic_response. C function: `rm_dynamics_harmonic_response_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function harmonicResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'float', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'float', 5);
        $outStdDevC = Marshal::buf($ffi, 'float', 5);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 5);
        $gradC = Marshal::buf($ffi, 'float', 10);
        $status = $ffi->rm_dynamics_harmonic_response_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 5);
    }

    /**
     * Uncertain resonance_peak. C function: `rm_dynamics_resonance_peak_u`.
     * @return list<Uncertain>
     */
    public static function resonancePeakUncertain(Measured $zeta): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $zetaC = Marshal::measured($ffi, 'rm_measured', $zeta);
        $outC = $ffi->new('rm_dynamics_resonance_peak_u_out');
        $status = $ffi->rm_dynamics_resonance_peak_u($zetaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->ratio), Marshal::uncertain($ffi, $outC->amplification)];
    }

    /**
     * Uncertain resonance_peak. C function: `rm_dynamics_resonance_peak_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function resonancePeakPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 1);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 1);
        $corrC = Marshal::corr($ffi, 'double', $corr, 1);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 2);
        $status = $ffi->rm_dynamics_resonance_peak_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 1, 2);
    }

    /**
     * Uncertain resonance_peak. C function: `rm_dynamics_resonance_peak_f32_u`.
     * @return list<Uncertain>
     */
    public static function resonancePeakF32Uncertain(Measured $zeta): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $zetaC = Marshal::measured($ffi, 'rm_measured_f32', $zeta);
        $outC = $ffi->new('rm_dynamics_resonance_peak_u_out_f32');
        $status = $ffi->rm_dynamics_resonance_peak_f32_u($zetaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->ratio), Marshal::uncertain($ffi, $outC->amplification)];
    }

    /**
     * Uncertain resonance_peak. C function: `rm_dynamics_resonance_peak_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function resonancePeakF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 1);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 1);
        $corrC = Marshal::corr($ffi, 'float', $corr, 1);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 2);
        $status = $ffi->rm_dynamics_resonance_peak_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 1, 2);
    }

    /**
     * Uncertain free_response. C function: `rm_dynamics_free_response_u`.
     * @return list<Uncertain>
     */
    public static function freeResponseUncertain(MeasuredSdof $sys, Measured $u0, Measured $v0, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u', $sys);
        $u0C = Marshal::measured($ffi, 'rm_measured', $u0);
        $v0C = Marshal::measured($ffi, 'rm_measured', $v0);
        $tC = Marshal::measured($ffi, 'rm_measured', $t);
        $outC = $ffi->new('rm_dynamics_free_response_u_out');
        $status = $ffi->rm_dynamics_free_response_u(FFI::addr($sysC), $u0C, $v0C, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v), Marshal::uncertain($ffi, $outC->a)];
    }

    /**
     * Uncertain free_response. C function: `rm_dynamics_free_response_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function freeResponsePropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 5);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 5);
        $corrC = Marshal::corr($ffi, 'double', $corr, 5);
        $outValueC = Marshal::buf($ffi, 'double', 3);
        $outStdDevC = Marshal::buf($ffi, 'double', 3);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 3);
        $gradC = Marshal::buf($ffi, 'double', 15);
        $status = $ffi->rm_dynamics_free_response_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 5, 3);
    }

    /**
     * Uncertain free_response. C function: `rm_dynamics_free_response_f32_u`.
     * @return list<Uncertain>
     */
    public static function freeResponseF32Uncertain(MeasuredSdof $sys, Measured $u0, Measured $v0, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u_f32', $sys);
        $u0C = Marshal::measured($ffi, 'rm_measured_f32', $u0);
        $v0C = Marshal::measured($ffi, 'rm_measured_f32', $v0);
        $tC = Marshal::measured($ffi, 'rm_measured_f32', $t);
        $outC = $ffi->new('rm_dynamics_free_response_u_out_f32');
        $status = $ffi->rm_dynamics_free_response_f32_u(FFI::addr($sysC), $u0C, $v0C, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v), Marshal::uncertain($ffi, $outC->a)];
    }

    /**
     * Uncertain free_response. C function: `rm_dynamics_free_response_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function freeResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 5);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 5);
        $corrC = Marshal::corr($ffi, 'float', $corr, 5);
        $outValueC = Marshal::buf($ffi, 'float', 3);
        $outStdDevC = Marshal::buf($ffi, 'float', 3);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 3);
        $gradC = Marshal::buf($ffi, 'float', 15);
        $status = $ffi->rm_dynamics_free_response_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 5, 3);
    }

    /**
     * Uncertain step_response. C function: `rm_dynamics_step_response_u`.
     * @return list<Uncertain>
     */
    public static function stepResponseUncertain(MeasuredSdof $sys, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u', $sys);
        $tC = Marshal::measured($ffi, 'rm_measured', $t);
        $outC = $ffi->new('rm_dynamics_step_response_u_out');
        $status = $ffi->rm_dynamics_step_response_u(FFI::addr($sysC), $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain step_response. C function: `rm_dynamics_step_response_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function stepResponsePropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 3);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 3);
        $corrC = Marshal::corr($ffi, 'double', $corr, 3);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 6);
        $status = $ffi->rm_dynamics_step_response_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 3, 2);
    }

    /**
     * Uncertain step_response. C function: `rm_dynamics_step_response_f32_u`.
     * @return list<Uncertain>
     */
    public static function stepResponseF32Uncertain(MeasuredSdof $sys, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u_f32', $sys);
        $tC = Marshal::measured($ffi, 'rm_measured_f32', $t);
        $outC = $ffi->new('rm_dynamics_step_response_u_out_f32');
        $status = $ffi->rm_dynamics_step_response_f32_u(FFI::addr($sysC), $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain step_response. C function: `rm_dynamics_step_response_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function stepResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 3);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 3);
        $corrC = Marshal::corr($ffi, 'float', $corr, 3);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 6);
        $status = $ffi->rm_dynamics_step_response_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 3, 2);
    }

    /**
     * Uncertain rectangular_pulse_response. C function: `rm_dynamics_rectangular_pulse_response_u`.
     * @return list<Uncertain>
     */
    public static function rectangularPulseResponseUncertain(MeasuredSdof $sys, Measured $td, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u', $sys);
        $tdC = Marshal::measured($ffi, 'rm_measured', $td);
        $tC = Marshal::measured($ffi, 'rm_measured', $t);
        $outC = $ffi->new('rm_dynamics_rectangular_pulse_response_u_out');
        $status = $ffi->rm_dynamics_rectangular_pulse_response_u(FFI::addr($sysC), $tdC, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain rectangular_pulse_response. C function: `rm_dynamics_rectangular_pulse_response_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function rectangularPulseResponsePropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'double', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 8);
        $status = $ffi->rm_dynamics_rectangular_pulse_response_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain rectangular_pulse_response. C function: `rm_dynamics_rectangular_pulse_response_f32_u`.
     * @return list<Uncertain>
     */
    public static function rectangularPulseResponseF32Uncertain(MeasuredSdof $sys, Measured $td, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u_f32', $sys);
        $tdC = Marshal::measured($ffi, 'rm_measured_f32', $td);
        $tC = Marshal::measured($ffi, 'rm_measured_f32', $t);
        $outC = $ffi->new('rm_dynamics_rectangular_pulse_response_u_out_f32');
        $status = $ffi->rm_dynamics_rectangular_pulse_response_f32_u(FFI::addr($sysC), $tdC, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain rectangular_pulse_response. C function: `rm_dynamics_rectangular_pulse_response_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function rectangularPulseResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'float', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 8);
        $status = $ffi->rm_dynamics_rectangular_pulse_response_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain ramp_step_response. C function: `rm_dynamics_ramp_step_response_u`.
     * @return list<Uncertain>
     */
    public static function rampStepResponseUncertain(MeasuredSdof $sys, Measured $tr, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u', $sys);
        $trC = Marshal::measured($ffi, 'rm_measured', $tr);
        $tC = Marshal::measured($ffi, 'rm_measured', $t);
        $outC = $ffi->new('rm_dynamics_ramp_step_response_u_out');
        $status = $ffi->rm_dynamics_ramp_step_response_u(FFI::addr($sysC), $trC, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain ramp_step_response. C function: `rm_dynamics_ramp_step_response_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function rampStepResponsePropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'double', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 8);
        $status = $ffi->rm_dynamics_ramp_step_response_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain ramp_step_response. C function: `rm_dynamics_ramp_step_response_f32_u`.
     * @return list<Uncertain>
     */
    public static function rampStepResponseF32Uncertain(MeasuredSdof $sys, Measured $tr, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u_f32', $sys);
        $trC = Marshal::measured($ffi, 'rm_measured_f32', $tr);
        $tC = Marshal::measured($ffi, 'rm_measured_f32', $t);
        $outC = $ffi->new('rm_dynamics_ramp_step_response_u_out_f32');
        $status = $ffi->rm_dynamics_ramp_step_response_f32_u(FFI::addr($sysC), $trC, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain ramp_step_response. C function: `rm_dynamics_ramp_step_response_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function rampStepResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'float', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 8);
        $status = $ffi->rm_dynamics_ramp_step_response_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain half_sine_pulse_response. C function: `rm_dynamics_half_sine_pulse_response_u`.
     * @return list<Uncertain>
     */
    public static function halfSinePulseResponseUncertain(MeasuredSdof $sys, Measured $td, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u', $sys);
        $tdC = Marshal::measured($ffi, 'rm_measured', $td);
        $tC = Marshal::measured($ffi, 'rm_measured', $t);
        $outC = $ffi->new('rm_dynamics_half_sine_pulse_response_u_out');
        $status = $ffi->rm_dynamics_half_sine_pulse_response_u(FFI::addr($sysC), $tdC, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain half_sine_pulse_response. C function: `rm_dynamics_half_sine_pulse_response_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function halfSinePulseResponsePropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'double', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 8);
        $status = $ffi->rm_dynamics_half_sine_pulse_response_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain half_sine_pulse_response. C function: `rm_dynamics_half_sine_pulse_response_f32_u`.
     * @return list<Uncertain>
     */
    public static function halfSinePulseResponseF32Uncertain(MeasuredSdof $sys, Measured $td, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u_f32', $sys);
        $tdC = Marshal::measured($ffi, 'rm_measured_f32', $td);
        $tC = Marshal::measured($ffi, 'rm_measured_f32', $t);
        $outC = $ffi->new('rm_dynamics_half_sine_pulse_response_u_out_f32');
        $status = $ffi->rm_dynamics_half_sine_pulse_response_f32_u(FFI::addr($sysC), $tdC, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain half_sine_pulse_response. C function: `rm_dynamics_half_sine_pulse_response_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function halfSinePulseResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'float', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 8);
        $status = $ffi->rm_dynamics_half_sine_pulse_response_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain triangular_pulse_response. C function: `rm_dynamics_triangular_pulse_response_u`.
     * @return list<Uncertain>
     */
    public static function triangularPulseResponseUncertain(MeasuredSdof $sys, Measured $td, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u', $sys);
        $tdC = Marshal::measured($ffi, 'rm_measured', $td);
        $tC = Marshal::measured($ffi, 'rm_measured', $t);
        $outC = $ffi->new('rm_dynamics_triangular_pulse_response_u_out');
        $status = $ffi->rm_dynamics_triangular_pulse_response_u(FFI::addr($sysC), $tdC, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain triangular_pulse_response. C function: `rm_dynamics_triangular_pulse_response_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function triangularPulseResponsePropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'double', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 8);
        $status = $ffi->rm_dynamics_triangular_pulse_response_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain triangular_pulse_response. C function: `rm_dynamics_triangular_pulse_response_f32_u`.
     * @return list<Uncertain>
     */
    public static function triangularPulseResponseF32Uncertain(MeasuredSdof $sys, Measured $td, Measured $t): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u_f32', $sys);
        $tdC = Marshal::measured($ffi, 'rm_measured_f32', $td);
        $tC = Marshal::measured($ffi, 'rm_measured_f32', $t);
        $outC = $ffi->new('rm_dynamics_triangular_pulse_response_u_out_f32');
        $status = $ffi->rm_dynamics_triangular_pulse_response_f32_u(FFI::addr($sysC), $tdC, $tC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->u), Marshal::uncertain($ffi, $outC->v)];
    }

    /**
     * Uncertain triangular_pulse_response. C function: `rm_dynamics_triangular_pulse_response_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function triangularPulseResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 4);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 4);
        $corrC = Marshal::corr($ffi, 'float', $corr, 4);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 8);
        $status = $ffi->rm_dynamics_triangular_pulse_response_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 4, 2);
    }

    /**
     * Uncertain Sdof::new. C function: `rm_dynamics_sdof_new_u`.
     * @return list<Uncertain>
     */
    public static function sdofNewUncertain(Measured $omega, Measured $zeta): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omegaC = Marshal::measured($ffi, 'rm_measured', $omega);
        $zetaC = Marshal::measured($ffi, 'rm_measured', $zeta);
        $outC = $ffi->new('rm_dynamics_sdof_u_out');
        $status = $ffi->rm_dynamics_sdof_new_u($omegaC, $zetaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->omega), Marshal::uncertain($ffi, $outC->zeta)];
    }

    /**
     * Uncertain Sdof::new. C function: `rm_dynamics_sdof_new_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofNewPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'double', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 4);
        $status = $ffi->rm_dynamics_sdof_new_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain Sdof::new. C function: `rm_dynamics_sdof_new_f32_u`.
     * @return list<Uncertain>
     */
    public static function sdofNewF32Uncertain(Measured $omega, Measured $zeta): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $omegaC = Marshal::measured($ffi, 'rm_measured_f32', $omega);
        $zetaC = Marshal::measured($ffi, 'rm_measured_f32', $zeta);
        $outC = $ffi->new('rm_dynamics_sdof_u_out_f32');
        $status = $ffi->rm_dynamics_sdof_new_f32_u($omegaC, $zetaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->omega), Marshal::uncertain($ffi, $outC->zeta)];
    }

    /**
     * Uncertain Sdof::new. C function: `rm_dynamics_sdof_new_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofNewF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'float', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 4);
        $status = $ffi->rm_dynamics_sdof_new_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain Sdof::from_period. C function: `rm_dynamics_sdof_from_period_u`.
     * @return list<Uncertain>
     */
    public static function sdofFromPeriodUncertain(Measured $period, Measured $zeta): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $periodC = Marshal::measured($ffi, 'rm_measured', $period);
        $zetaC = Marshal::measured($ffi, 'rm_measured', $zeta);
        $outC = $ffi->new('rm_dynamics_sdof_u_out');
        $status = $ffi->rm_dynamics_sdof_from_period_u($periodC, $zetaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->omega), Marshal::uncertain($ffi, $outC->zeta)];
    }

    /**
     * Uncertain Sdof::from_period. C function: `rm_dynamics_sdof_from_period_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofFromPeriodPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'double', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 4);
        $status = $ffi->rm_dynamics_sdof_from_period_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain Sdof::from_period. C function: `rm_dynamics_sdof_from_period_f32_u`.
     * @return list<Uncertain>
     */
    public static function sdofFromPeriodF32Uncertain(Measured $period, Measured $zeta): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $periodC = Marshal::measured($ffi, 'rm_measured_f32', $period);
        $zetaC = Marshal::measured($ffi, 'rm_measured_f32', $zeta);
        $outC = $ffi->new('rm_dynamics_sdof_u_out_f32');
        $status = $ffi->rm_dynamics_sdof_from_period_f32_u($periodC, $zetaC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->omega), Marshal::uncertain($ffi, $outC->zeta)];
    }

    /**
     * Uncertain Sdof::from_period. C function: `rm_dynamics_sdof_from_period_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofFromPeriodF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'float', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 4);
        $status = $ffi->rm_dynamics_sdof_from_period_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain Sdof::from_mass_stiffness. C function: `rm_dynamics_sdof_from_mass_stiffness_u`.
     * @return list<Uncertain>
     */
    public static function sdofFromMassStiffnessUncertain(Measured $m, Measured $k, Measured $c): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::measured($ffi, 'rm_measured', $m);
        $kC = Marshal::measured($ffi, 'rm_measured', $k);
        $cC = Marshal::measured($ffi, 'rm_measured', $c);
        $outC = $ffi->new('rm_dynamics_sdof_u_out');
        $status = $ffi->rm_dynamics_sdof_from_mass_stiffness_u($mC, $kC, $cC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->omega), Marshal::uncertain($ffi, $outC->zeta)];
    }

    /**
     * Uncertain Sdof::from_mass_stiffness. C function: `rm_dynamics_sdof_from_mass_stiffness_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofFromMassStiffnessPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 3);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 3);
        $corrC = Marshal::corr($ffi, 'double', $corr, 3);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 6);
        $status = $ffi->rm_dynamics_sdof_from_mass_stiffness_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 3, 2);
    }

    /**
     * Uncertain Sdof::from_mass_stiffness. C function: `rm_dynamics_sdof_from_mass_stiffness_f32_u`.
     * @return list<Uncertain>
     */
    public static function sdofFromMassStiffnessF32Uncertain(Measured $m, Measured $k, Measured $c): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $mC = Marshal::measured($ffi, 'rm_measured_f32', $m);
        $kC = Marshal::measured($ffi, 'rm_measured_f32', $k);
        $cC = Marshal::measured($ffi, 'rm_measured_f32', $c);
        $outC = $ffi->new('rm_dynamics_sdof_u_out_f32');
        $status = $ffi->rm_dynamics_sdof_from_mass_stiffness_f32_u($mC, $kC, $cC, FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return [Marshal::uncertain($ffi, $outC->omega), Marshal::uncertain($ffi, $outC->zeta)];
    }

    /**
     * Uncertain Sdof::from_mass_stiffness. C function: `rm_dynamics_sdof_from_mass_stiffness_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofFromMassStiffnessF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 3);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 3);
        $corrC = Marshal::corr($ffi, 'float', $corr, 3);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 6);
        $status = $ffi->rm_dynamics_sdof_from_mass_stiffness_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 3, 2);
    }

    /**
     * Uncertain Sdof::period. C function: `rm_dynamics_sdof_period_u`.
     */
    public static function sdofPeriodUncertain(MeasuredSdof $sys): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u', $sys);
        $outC = $ffi->new('rm_measured_out');
        $status = $ffi->rm_dynamics_sdof_period_u(FFI::addr($sysC), FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain Sdof::period. C function: `rm_dynamics_sdof_period_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofPeriodPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'double', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 4);
        $status = $ffi->rm_dynamics_sdof_period_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain Sdof::period. C function: `rm_dynamics_sdof_period_f32_u`.
     */
    public static function sdofPeriodF32Uncertain(MeasuredSdof $sys): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u_f32', $sys);
        $outC = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_dynamics_sdof_period_f32_u(FFI::addr($sysC), FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain Sdof::period. C function: `rm_dynamics_sdof_period_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofPeriodF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'float', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 4);
        $status = $ffi->rm_dynamics_sdof_period_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain Sdof::damped_omega. C function: `rm_dynamics_sdof_damped_omega_u`.
     */
    public static function sdofDampedOmegaUncertain(MeasuredSdof $sys): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u', $sys);
        $outC = $ffi->new('rm_measured_out');
        $status = $ffi->rm_dynamics_sdof_damped_omega_u(FFI::addr($sysC), FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain Sdof::damped_omega. C function: `rm_dynamics_sdof_damped_omega_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofDampedOmegaPropagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'double', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'double', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'double', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'double', 2);
        $outStdDevC = Marshal::buf($ffi, 'double', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'double', 4);
        $status = $ffi->rm_dynamics_sdof_damped_omega_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'double', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }

    /**
     * Uncertain Sdof::damped_omega. C function: `rm_dynamics_sdof_damped_omega_f32_u`.
     */
    public static function sdofDampedOmegaF32Uncertain(MeasuredSdof $sys): Uncertain
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $sysC = Marshal::measuredSdof($ffi, 'rm_dynamics_sdof_u_f32', $sys);
        $outC = $ffi->new('rm_measured_out_f32');
        $status = $ffi->rm_dynamics_sdof_damped_omega_f32_u(FFI::addr($sysC), FFI::addr($outC), FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::uncertain($ffi, $outC);
    }

    /**
     * Uncertain Sdof::damped_omega. C function: `rm_dynamics_sdof_damped_omega_f32_propagate`.
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<list<float>>|null $corr
     * @return list<Uncertain>
     */
    public static function sdofDampedOmegaF32Propagate(array $value, array $stdDev, ?array $corr = null): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_dynamics_error_detail');
        $valueC = Marshal::in($ffi, 'float', $value, 'value', 2);
        $stdDevC = Marshal::in($ffi, 'float', $stdDev, 'std_dev', 2);
        $corrC = Marshal::corr($ffi, 'float', $corr, 2);
        $outValueC = Marshal::buf($ffi, 'float', 2);
        $outStdDevC = Marshal::buf($ffi, 'float', 2);
        $outNoteC = Marshal::buf($ffi, 'int32_t', 2);
        $gradC = Marshal::buf($ffi, 'float', 4);
        $status = $ffi->rm_dynamics_sdof_damped_omega_f32_propagate($valueC, $stdDevC, $corrC, $outValueC, $outStdDevC, $outNoteC, $gradC, FFI::addr($detail));
        Marshal::check($ffi, $status, $detail);
        return Marshal::propagated($ffi, 'float', [$outValueC, $outStdDevC, $outNoteC, $gradC], 2, 2);
    }
}
