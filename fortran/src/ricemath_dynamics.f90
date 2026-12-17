! Fortran interfaces of the C library in capi/, from capi/include/ricemath_dynamics.h.
module ricemath_dynamics
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_dynamics_sdof, rm_dynamics_sdof_f32, rm_dynamics_error_detail
  public :: rm_dynamics_error_kind, rm_dynamics_error_position
  integer, parameter, public :: RM_DYNAMICS_OK = 0, RM_DYNAMICS_INVALID_INPUT = 1, &
    RM_DYNAMICS_UNSTABLE = 2, RM_DYNAMICS_NOT_POSITIVE_DEFINITE = 3, &
    RM_DYNAMICS_NOT_CONVERGED = 4, RM_DYNAMICS_NULL_POINTER = 5, &
    RM_DYNAMICS_PANIC = 6, RM_DYNAMICS_UNKNOWN_ERROR = 7
  type, bind(c) :: rm_dynamics_sdof
    real(c_double) :: omega, zeta
  end type rm_dynamics_sdof
  type, bind(c) :: rm_dynamics_sdof_f32
    real(c_float) :: omega, zeta
  end type rm_dynamics_sdof_f32
  type, bind(c) :: rm_dynamics_error_detail
    integer(c_int32_t) :: code, set
    integer(c_int64_t) :: expected, found, index
    real(c_double) :: expected_value, found_value
    character(kind=c_char) :: field(32), reason(128)
  end type rm_dynamics_error_detail
  interface
    function rm_dynamics_newmark(sys, gamma, beta, dt, p, n, init, out, detail) &
        bind(c, name='rm_dynamics_newmark')
      import
      integer(c_int32_t) :: rm_dynamics_newmark
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: gamma
      real(c_double), value :: beta
      real(c_double), value :: dt
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: init(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_newmark
    function rm_dynamics_newmark_f32(sys, gamma, beta, dt, p, n, init, out, detail) &
        bind(c, name='rm_dynamics_newmark_f32')
      import
      integer(c_int32_t) :: rm_dynamics_newmark_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: gamma
      real(c_float), value :: beta
      real(c_float), value :: dt
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: init(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_newmark_f32
    function rm_dynamics_central_difference(sys, dt, p, n, init, out, detail) &
        bind(c, name='rm_dynamics_central_difference')
      import
      integer(c_int32_t) :: rm_dynamics_central_difference
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: dt
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: init(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_central_difference
    function rm_dynamics_central_difference_f32(sys, dt, p, n, init, out, detail) &
        bind(c, name='rm_dynamics_central_difference_f32')
      import
      integer(c_int32_t) :: rm_dynamics_central_difference_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: dt
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: init(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_central_difference_f32
    function rm_dynamics_piecewise_exact(sys, dt, p, n, init, out, detail) &
        bind(c, name='rm_dynamics_piecewise_exact')
      import
      integer(c_int32_t) :: rm_dynamics_piecewise_exact
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: dt
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: init(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_piecewise_exact
    function rm_dynamics_piecewise_exact_f32(sys, dt, p, n, init, out, detail) &
        bind(c, name='rm_dynamics_piecewise_exact_f32')
      import
      integer(c_int32_t) :: rm_dynamics_piecewise_exact_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: dt
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: init(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_piecewise_exact_f32
    function rm_dynamics_piecewise_peak(sys, dt, p, n, out, detail) &
        bind(c, name='rm_dynamics_piecewise_peak')
      import
      integer(c_int32_t) :: rm_dynamics_piecewise_peak
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: dt
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_piecewise_peak
    function rm_dynamics_piecewise_peak_f32(sys, dt, p, n, out, detail) &
        bind(c, name='rm_dynamics_piecewise_peak_f32')
      import
      integer(c_int32_t) :: rm_dynamics_piecewise_peak_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: dt
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_piecewise_peak_f32
    function rm_dynamics_response_spectrum(ag, ag_len, dt, zeta, periods, periods_len, out, detail) &
        bind(c, name='rm_dynamics_response_spectrum')
      import
      integer(c_int32_t) :: rm_dynamics_response_spectrum
      real(c_double), intent(in) :: ag(*)
      integer(c_size_t), value :: ag_len
      real(c_double), value :: dt
      real(c_double), value :: zeta
      real(c_double), intent(in) :: periods(*)
      integer(c_size_t), value :: periods_len
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_response_spectrum
    function rm_dynamics_response_spectrum_f32(ag, ag_len, dt, zeta, periods, periods_len, out, detail) &
        bind(c, name='rm_dynamics_response_spectrum_f32')
      import
      integer(c_int32_t) :: rm_dynamics_response_spectrum_f32
      real(c_float), intent(in) :: ag(*)
      integer(c_size_t), value :: ag_len
      real(c_float), value :: dt
      real(c_float), value :: zeta
      real(c_float), intent(in) :: periods(*)
      integer(c_size_t), value :: periods_len
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_response_spectrum_f32
    function rm_dynamics_modes(k, m, n, omega2, phi, work, detail) &
        bind(c, name='rm_dynamics_modes')
      import
      integer(c_int32_t) :: rm_dynamics_modes
      real(c_double), intent(in) :: k(*)
      real(c_double), intent(in) :: m(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: omega2(*)
      real(c_double), intent(inout) :: phi(*)
      real(c_double), intent(inout) :: work(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modes
    function rm_dynamics_modes_f32(k, m, n, omega2, phi, work, detail) &
        bind(c, name='rm_dynamics_modes_f32')
      import
      integer(c_int32_t) :: rm_dynamics_modes_f32
      real(c_float), intent(in) :: k(*)
      real(c_float), intent(in) :: m(*)
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: omega2(*)
      real(c_float), intent(inout) :: phi(*)
      real(c_float), intent(inout) :: work(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modes_f32
    function rm_dynamics_participation(m, n, phi, iota, out, detail) &
        bind(c, name='rm_dynamics_participation')
      import
      integer(c_int32_t) :: rm_dynamics_participation
      real(c_double), intent(in) :: m(*)
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: phi(*)
      real(c_double), intent(in) :: iota(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_participation
    function rm_dynamics_participation_f32(m, n, phi, iota, out, detail) &
        bind(c, name='rm_dynamics_participation_f32')
      import
      integer(c_int32_t) :: rm_dynamics_participation_f32
      real(c_float), intent(in) :: m(*)
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: phi(*)
      real(c_float), intent(in) :: iota(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_participation_f32
    function rm_dynamics_srss(r, n, out, detail) &
        bind(c, name='rm_dynamics_srss')
      import
      integer(c_int32_t) :: rm_dynamics_srss
      real(c_double), intent(in) :: r(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_srss
    function rm_dynamics_srss_f32(r, n, out, detail) &
        bind(c, name='rm_dynamics_srss_f32')
      import
      integer(c_int32_t) :: rm_dynamics_srss_f32
      real(c_float), intent(in) :: r(*)
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_srss_f32
    function rm_dynamics_cqc(r, r_len, omega, omega_len, zeta, out, detail) &
        bind(c, name='rm_dynamics_cqc')
      import
      integer(c_int32_t) :: rm_dynamics_cqc
      real(c_double), intent(in) :: r(*)
      integer(c_size_t), value :: r_len
      real(c_double), intent(in) :: omega(*)
      integer(c_size_t), value :: omega_len
      real(c_double), value :: zeta
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_cqc
    function rm_dynamics_cqc_f32(r, r_len, omega, omega_len, zeta, out, detail) &
        bind(c, name='rm_dynamics_cqc_f32')
      import
      integer(c_int32_t) :: rm_dynamics_cqc_f32
      real(c_float), intent(in) :: r(*)
      integer(c_size_t), value :: r_len
      real(c_float), intent(in) :: omega(*)
      integer(c_size_t), value :: omega_len
      real(c_float), value :: zeta
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_cqc_f32
    function rm_dynamics_sdof_new(omega, zeta, out, detail) &
        bind(c, name='rm_dynamics_sdof_new')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_new
      real(c_double), value :: omega
      real(c_double), value :: zeta
      type(rm_dynamics_sdof), intent(inout) :: out
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_new
    function rm_dynamics_sdof_new_f32(omega, zeta, out, detail) &
        bind(c, name='rm_dynamics_sdof_new_f32')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_new_f32
      real(c_float), value :: omega
      real(c_float), value :: zeta
      type(rm_dynamics_sdof_f32), intent(inout) :: out
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_new_f32
    function rm_dynamics_sdof_from_period(period, zeta, out, detail) &
        bind(c, name='rm_dynamics_sdof_from_period')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_from_period
      real(c_double), value :: period
      real(c_double), value :: zeta
      type(rm_dynamics_sdof), intent(inout) :: out
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_from_period
    function rm_dynamics_sdof_from_period_f32(period, zeta, out, detail) &
        bind(c, name='rm_dynamics_sdof_from_period_f32')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_from_period_f32
      real(c_float), value :: period
      real(c_float), value :: zeta
      type(rm_dynamics_sdof_f32), intent(inout) :: out
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_from_period_f32
    function rm_dynamics_sdof_from_mass_stiffness(m, k, c, out, detail) &
        bind(c, name='rm_dynamics_sdof_from_mass_stiffness')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_from_mass_stiffness
      real(c_double), value :: m
      real(c_double), value :: k
      real(c_double), value :: c
      type(rm_dynamics_sdof), intent(inout) :: out
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_from_mass_stiffness
    function rm_dynamics_sdof_from_mass_stiffness_f32(m, k, c, out, detail) &
        bind(c, name='rm_dynamics_sdof_from_mass_stiffness_f32')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_from_mass_stiffness_f32
      real(c_float), value :: m
      real(c_float), value :: k
      real(c_float), value :: c
      type(rm_dynamics_sdof_f32), intent(inout) :: out
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_from_mass_stiffness_f32
    function rm_dynamics_harmonic_response(zeta, r, out, detail) &
        bind(c, name='rm_dynamics_harmonic_response')
      import
      integer(c_int32_t) :: rm_dynamics_harmonic_response
      real(c_double), value :: zeta
      real(c_double), value :: r
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_harmonic_response
    function rm_dynamics_harmonic_response_f32(zeta, r, out, detail) &
        bind(c, name='rm_dynamics_harmonic_response_f32')
      import
      integer(c_int32_t) :: rm_dynamics_harmonic_response_f32
      real(c_float), value :: zeta
      real(c_float), value :: r
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_harmonic_response_f32
    function rm_dynamics_resonance_peak(zeta, out, detail) &
        bind(c, name='rm_dynamics_resonance_peak')
      import
      integer(c_int32_t) :: rm_dynamics_resonance_peak
      real(c_double), value :: zeta
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_resonance_peak
    function rm_dynamics_resonance_peak_f32(zeta, out, detail) &
        bind(c, name='rm_dynamics_resonance_peak_f32')
      import
      integer(c_int32_t) :: rm_dynamics_resonance_peak_f32
      real(c_float), value :: zeta
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_resonance_peak_f32
    function rm_dynamics_rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j, out, detail) &
        bind(c, name='rm_dynamics_rayleigh_coefficients')
      import
      integer(c_int32_t) :: rm_dynamics_rayleigh_coefficients
      real(c_double), value :: omega_i
      real(c_double), value :: omega_j
      real(c_double), value :: zeta_i
      real(c_double), value :: zeta_j
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_rayleigh_coefficients
    function rm_dynamics_rayleigh_coefficients_f32(omega_i, omega_j, zeta_i, zeta_j, out, detail) &
        bind(c, name='rm_dynamics_rayleigh_coefficients_f32')
      import
      integer(c_int32_t) :: rm_dynamics_rayleigh_coefficients_f32
      real(c_float), value :: omega_i
      real(c_float), value :: omega_j
      real(c_float), value :: zeta_i
      real(c_float), value :: zeta_j
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_rayleigh_coefficients_f32
    function rm_dynamics_rayleigh_ratio(a0, a1, omega, out, detail) &
        bind(c, name='rm_dynamics_rayleigh_ratio')
      import
      integer(c_int32_t) :: rm_dynamics_rayleigh_ratio
      real(c_double), value :: a0
      real(c_double), value :: a1
      real(c_double), value :: omega
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_rayleigh_ratio
    function rm_dynamics_rayleigh_ratio_f32(a0, a1, omega, out, detail) &
        bind(c, name='rm_dynamics_rayleigh_ratio_f32')
      import
      integer(c_int32_t) :: rm_dynamics_rayleigh_ratio_f32
      real(c_float), value :: a0
      real(c_float), value :: a1
      real(c_float), value :: omega
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_rayleigh_ratio_f32
    function rm_dynamics_zeta_from_decay(u_first, u_last, cycles, out, detail) &
        bind(c, name='rm_dynamics_zeta_from_decay')
      import
      integer(c_int32_t) :: rm_dynamics_zeta_from_decay
      real(c_double), value :: u_first
      real(c_double), value :: u_last
      integer(c_int32_t), value :: cycles
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_zeta_from_decay
    function rm_dynamics_zeta_from_decay_f32(u_first, u_last, cycles, out, detail) &
        bind(c, name='rm_dynamics_zeta_from_decay_f32')
      import
      integer(c_int32_t) :: rm_dynamics_zeta_from_decay_f32
      real(c_float), value :: u_first
      real(c_float), value :: u_last
      integer(c_int32_t), value :: cycles
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_zeta_from_decay_f32
    function rm_dynamics_zeta_from_half_power(f1, f2, out, detail) &
        bind(c, name='rm_dynamics_zeta_from_half_power')
      import
      integer(c_int32_t) :: rm_dynamics_zeta_from_half_power
      real(c_double), value :: f1
      real(c_double), value :: f2
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_zeta_from_half_power
    function rm_dynamics_zeta_from_half_power_f32(f1, f2, out, detail) &
        bind(c, name='rm_dynamics_zeta_from_half_power_f32')
      import
      integer(c_int32_t) :: rm_dynamics_zeta_from_half_power_f32
      real(c_float), value :: f1
      real(c_float), value :: f2
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_zeta_from_half_power_f32
    function rm_dynamics_cqc_correlation(beta, zeta, out, detail) &
        bind(c, name='rm_dynamics_cqc_correlation')
      import
      integer(c_int32_t) :: rm_dynamics_cqc_correlation
      real(c_double), value :: beta
      real(c_double), value :: zeta
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_cqc_correlation
    function rm_dynamics_cqc_correlation_f32(beta, zeta, out, detail) &
        bind(c, name='rm_dynamics_cqc_correlation_f32')
      import
      integer(c_int32_t) :: rm_dynamics_cqc_correlation_f32
      real(c_float), value :: beta
      real(c_float), value :: zeta
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_cqc_correlation_f32
    function rm_dynamics_sdof_period(sys, out, detail) &
        bind(c, name='rm_dynamics_sdof_period')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_period
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_period
    function rm_dynamics_sdof_period_f32(sys, out, detail) &
        bind(c, name='rm_dynamics_sdof_period_f32')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_period_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_period_f32
    function rm_dynamics_sdof_damped_omega(sys, out, detail) &
        bind(c, name='rm_dynamics_sdof_damped_omega')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_damped_omega
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_damped_omega
    function rm_dynamics_sdof_damped_omega_f32(sys, out, detail) &
        bind(c, name='rm_dynamics_sdof_damped_omega_f32')
      import
      integer(c_int32_t) :: rm_dynamics_sdof_damped_omega_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_sdof_damped_omega_f32
    function rm_dynamics_free_response(sys, u0, v0, t, out, detail) &
        bind(c, name='rm_dynamics_free_response')
      import
      integer(c_int32_t) :: rm_dynamics_free_response
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: u0
      real(c_double), value :: v0
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_free_response
    function rm_dynamics_free_response_f32(sys, u0, v0, t, out, detail) &
        bind(c, name='rm_dynamics_free_response_f32')
      import
      integer(c_int32_t) :: rm_dynamics_free_response_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: u0
      real(c_float), value :: v0
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_free_response_f32
    function rm_dynamics_step_response(sys, t, out, detail) &
        bind(c, name='rm_dynamics_step_response')
      import
      integer(c_int32_t) :: rm_dynamics_step_response
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_step_response
    function rm_dynamics_step_response_f32(sys, t, out, detail) &
        bind(c, name='rm_dynamics_step_response_f32')
      import
      integer(c_int32_t) :: rm_dynamics_step_response_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_step_response_f32
    function rm_dynamics_rectangular_pulse_response(sys, td, t, out, detail) &
        bind(c, name='rm_dynamics_rectangular_pulse_response')
      import
      integer(c_int32_t) :: rm_dynamics_rectangular_pulse_response
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: td
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_rectangular_pulse_response
    function rm_dynamics_rectangular_pulse_response_f32(sys, td, t, out, detail) &
        bind(c, name='rm_dynamics_rectangular_pulse_response_f32')
      import
      integer(c_int32_t) :: rm_dynamics_rectangular_pulse_response_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: td
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_rectangular_pulse_response_f32
    function rm_dynamics_ramp_step_response(sys, tr, t, out, detail) &
        bind(c, name='rm_dynamics_ramp_step_response')
      import
      integer(c_int32_t) :: rm_dynamics_ramp_step_response
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: tr
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_ramp_step_response
    function rm_dynamics_ramp_step_response_f32(sys, tr, t, out, detail) &
        bind(c, name='rm_dynamics_ramp_step_response_f32')
      import
      integer(c_int32_t) :: rm_dynamics_ramp_step_response_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: tr
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_ramp_step_response_f32
    function rm_dynamics_rayleigh_damping_matrix(a0, a1, m, k, n, c, detail) &
        bind(c, name='rm_dynamics_rayleigh_damping_matrix')
      import
      integer(c_int32_t) :: rm_dynamics_rayleigh_damping_matrix
      real(c_double), value :: a0
      real(c_double), value :: a1
      real(c_double), intent(in) :: m(*)
      real(c_double), intent(in) :: k(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: c(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_rayleigh_damping_matrix
    function rm_dynamics_rayleigh_damping_matrix_f32(a0, a1, m, k, n, c, detail) &
        bind(c, name='rm_dynamics_rayleigh_damping_matrix_f32')
      import
      integer(c_int32_t) :: rm_dynamics_rayleigh_damping_matrix_f32
      real(c_float), value :: a0
      real(c_float), value :: a1
      real(c_float), intent(in) :: m(*)
      real(c_float), intent(in) :: k(*)
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: c(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_rayleigh_damping_matrix_f32
    function rm_dynamics_modal_damping_matrix(m, phi, omega2, zeta, n, work, c, detail) &
        bind(c, name='rm_dynamics_modal_damping_matrix')
      import
      integer(c_int32_t) :: rm_dynamics_modal_damping_matrix
      real(c_double), intent(in) :: m(*)
      real(c_double), intent(in) :: phi(*)
      real(c_double), intent(in) :: omega2(*)
      real(c_double), intent(in) :: zeta(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: work(*)
      real(c_double), intent(inout) :: c(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_damping_matrix
    function rm_dynamics_modal_damping_matrix_f32(m, phi, omega2, zeta, n, work, c, detail) &
        bind(c, name='rm_dynamics_modal_damping_matrix_f32')
      import
      integer(c_int32_t) :: rm_dynamics_modal_damping_matrix_f32
      real(c_float), intent(in) :: m(*)
      real(c_float), intent(in) :: phi(*)
      real(c_float), intent(in) :: omega2(*)
      real(c_float), intent(in) :: zeta(*)
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: work(*)
      real(c_float), intent(inout) :: c(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_damping_matrix_f32
    function rm_dynamics_modal_damping_ratios(c, phi, omega2, n, zeta, detail) &
        bind(c, name='rm_dynamics_modal_damping_ratios')
      import
      integer(c_int32_t) :: rm_dynamics_modal_damping_ratios
      real(c_double), intent(in) :: c(*)
      real(c_double), intent(in) :: phi(*)
      real(c_double), intent(in) :: omega2(*)
      integer(c_size_t), value :: n
      real(c_double), intent(inout) :: zeta(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_damping_ratios
    function rm_dynamics_modal_damping_ratios_f32(c, phi, omega2, n, zeta, detail) &
        bind(c, name='rm_dynamics_modal_damping_ratios_f32')
      import
      integer(c_int32_t) :: rm_dynamics_modal_damping_ratios_f32
      real(c_float), intent(in) :: c(*)
      real(c_float), intent(in) :: phi(*)
      real(c_float), intent(in) :: omega2(*)
      integer(c_size_t), value :: n
      real(c_float), intent(inout) :: zeta(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_damping_ratios_f32
    function rm_dynamics_newmark_bilinear(sys, yield_force, hardening, dt, p, samples, out, detail) &
        bind(c, name='rm_dynamics_newmark_bilinear')
      import
      integer(c_int32_t) :: rm_dynamics_newmark_bilinear
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: yield_force
      real(c_double), value :: hardening
      real(c_double), value :: dt
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: samples
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_newmark_bilinear
    function rm_dynamics_newmark_bilinear_f32(sys, yield_force, hardening, dt, p, samples, out, detail) &
        bind(c, name='rm_dynamics_newmark_bilinear_f32')
      import
      integer(c_int32_t) :: rm_dynamics_newmark_bilinear_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: yield_force
      real(c_float), value :: hardening
      real(c_float), value :: dt
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: samples
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_newmark_bilinear_f32
    function rm_dynamics_newmark_mdof(m, c, k, n, dt, p, p_len, u0, v0, work, out, detail) &
        bind(c, name='rm_dynamics_newmark_mdof')
      import
      integer(c_int32_t) :: rm_dynamics_newmark_mdof
      real(c_double), intent(in) :: m(*)
      real(c_double), intent(in) :: c(*)
      real(c_double), intent(in) :: k(*)
      integer(c_size_t), value :: n
      real(c_double), value :: dt
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_double), intent(in) :: u0(*)
      real(c_double), intent(in) :: v0(*)
      real(c_double), intent(inout) :: work(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_newmark_mdof
    function rm_dynamics_newmark_mdof_f32(m, c, k, n, dt, p, p_len, u0, v0, work, out, detail) &
        bind(c, name='rm_dynamics_newmark_mdof_f32')
      import
      integer(c_int32_t) :: rm_dynamics_newmark_mdof_f32
      real(c_float), intent(in) :: m(*)
      real(c_float), intent(in) :: c(*)
      real(c_float), intent(in) :: k(*)
      integer(c_size_t), value :: n
      real(c_float), value :: dt
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_float), intent(in) :: u0(*)
      real(c_float), intent(in) :: v0(*)
      real(c_float), intent(inout) :: work(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_newmark_mdof_f32
    function rm_dynamics_energy_history(sys, dt, ag, samples, out, detail) &
        bind(c, name='rm_dynamics_energy_history')
      import
      integer(c_int32_t) :: rm_dynamics_energy_history
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: dt
      real(c_double), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_energy_history
    function rm_dynamics_energy_history_f32(sys, dt, ag, samples, out, detail) &
        bind(c, name='rm_dynamics_energy_history_f32')
      import
      integer(c_int32_t) :: rm_dynamics_energy_history_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: dt
      real(c_float), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_energy_history_f32
    function rm_dynamics_input_energy_spectrum(ag, samples, dt, zeta, periods, periods_len, out, detail) &
        bind(c, name='rm_dynamics_input_energy_spectrum')
      import
      integer(c_int32_t) :: rm_dynamics_input_energy_spectrum
      real(c_double), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_double), value :: dt
      real(c_double), value :: zeta
      real(c_double), intent(in) :: periods(*)
      integer(c_size_t), value :: periods_len
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_input_energy_spectrum
    function rm_dynamics_input_energy_spectrum_f32(ag, samples, dt, zeta, periods, periods_len, out, detail) &
        bind(c, name='rm_dynamics_input_energy_spectrum_f32')
      import
      integer(c_int32_t) :: rm_dynamics_input_energy_spectrum_f32
      real(c_float), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_float), value :: dt
      real(c_float), value :: zeta
      real(c_float), intent(in) :: periods(*)
      integer(c_size_t), value :: periods_len
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_input_energy_spectrum_f32
    function rm_dynamics_modal_time_history(omega2, phi, n, gamma, zeta, ag, samples, dt, dof, work, out, detail) &
        bind(c, name='rm_dynamics_modal_time_history')
      import
      integer(c_int32_t) :: rm_dynamics_modal_time_history
      real(c_double), intent(in) :: omega2(*)
      real(c_double), intent(in) :: phi(*)
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: gamma(*)
      real(c_double), value :: zeta
      real(c_double), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_double), value :: dt
      integer(c_size_t), value :: dof
      real(c_double), intent(inout) :: work(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_time_history
    function rm_dynamics_modal_time_history_f32(omega2, phi, n, gamma, zeta, ag, samples, dt, dof, work, out, detail) &
        bind(c, name='rm_dynamics_modal_time_history_f32')
      import
      integer(c_int32_t) :: rm_dynamics_modal_time_history_f32
      real(c_float), intent(in) :: omega2(*)
      real(c_float), intent(in) :: phi(*)
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: gamma(*)
      real(c_float), value :: zeta
      real(c_float), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_float), value :: dt
      integer(c_size_t), value :: dof
      real(c_float), intent(inout) :: work(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_time_history_f32
    function rm_dynamics_modal_force_frf(omega2, phi, n, zeta, force, w, out, detail) &
        bind(c, name='rm_dynamics_modal_force_frf')
      import
      integer(c_int32_t) :: rm_dynamics_modal_force_frf
      real(c_double), intent(in) :: omega2(*)
      real(c_double), intent(in) :: phi(*)
      integer(c_size_t), value :: n
      real(c_double), value :: zeta
      real(c_double), intent(in) :: force(*)
      real(c_double), value :: w
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_force_frf
    function rm_dynamics_modal_force_frf_f32(omega2, phi, n, zeta, force, w, out, detail) &
        bind(c, name='rm_dynamics_modal_force_frf_f32')
      import
      integer(c_int32_t) :: rm_dynamics_modal_force_frf_f32
      real(c_float), intent(in) :: omega2(*)
      real(c_float), intent(in) :: phi(*)
      integer(c_size_t), value :: n
      real(c_float), value :: zeta
      real(c_float), intent(in) :: force(*)
      real(c_float), value :: w
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_force_frf_f32
    function rm_dynamics_modal_ground_frf(omega2, phi, n, gamma, zeta, w, out, detail) &
        bind(c, name='rm_dynamics_modal_ground_frf')
      import
      integer(c_int32_t) :: rm_dynamics_modal_ground_frf
      real(c_double), intent(in) :: omega2(*)
      real(c_double), intent(in) :: phi(*)
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: gamma(*)
      real(c_double), value :: zeta
      real(c_double), value :: w
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_ground_frf
    function rm_dynamics_modal_ground_frf_f32(omega2, phi, n, gamma, zeta, w, out, detail) &
        bind(c, name='rm_dynamics_modal_ground_frf_f32')
      import
      integer(c_int32_t) :: rm_dynamics_modal_ground_frf_f32
      real(c_float), intent(in) :: omega2(*)
      real(c_float), intent(in) :: phi(*)
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: gamma(*)
      real(c_float), value :: zeta
      real(c_float), value :: w
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_modal_ground_frf_f32
    function rm_dynamics_response_spectrum_total(ag, samples, dt, zeta, periods, periods_len, work, out, detail) &
        bind(c, name='rm_dynamics_response_spectrum_total')
      import
      integer(c_int32_t) :: rm_dynamics_response_spectrum_total
      real(c_double), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_double), value :: dt
      real(c_double), value :: zeta
      real(c_double), intent(in) :: periods(*)
      integer(c_size_t), value :: periods_len
      real(c_double), intent(inout) :: work(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_response_spectrum_total
    function rm_dynamics_response_spectrum_total_f32(ag, samples, dt, zeta, periods, periods_len, work, out, detail) &
        bind(c, name='rm_dynamics_response_spectrum_total_f32')
      import
      integer(c_int32_t) :: rm_dynamics_response_spectrum_total_f32
      real(c_float), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_float), value :: dt
      real(c_float), value :: zeta
      real(c_float), intent(in) :: periods(*)
      integer(c_size_t), value :: periods_len
      real(c_float), intent(inout) :: work(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_response_spectrum_total_f32
    function rm_dynamics_ductility_demand(sys, yield_force, hardening, dt, ag, samples, work, out, detail) &
        bind(c, name='rm_dynamics_ductility_demand')
      import
      integer(c_int32_t) :: rm_dynamics_ductility_demand
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: yield_force
      real(c_double), value :: hardening
      real(c_double), value :: dt
      real(c_double), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_double), intent(inout) :: work(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_ductility_demand
    function rm_dynamics_ductility_demand_f32(sys, yield_force, hardening, dt, ag, samples, work, out, detail) &
        bind(c, name='rm_dynamics_ductility_demand_f32')
      import
      integer(c_int32_t) :: rm_dynamics_ductility_demand_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: yield_force
      real(c_float), value :: hardening
      real(c_float), value :: dt
      real(c_float), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_float), intent(inout) :: work(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_ductility_demand_f32
    function rm_dynamics_yield_strength_for_ductility(sys, mu, hardening, dt, ag, samples, work, out, detail) &
        bind(c, name='rm_dynamics_yield_strength_for_ductility')
      import
      integer(c_int32_t) :: rm_dynamics_yield_strength_for_ductility
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: mu
      real(c_double), value :: hardening
      real(c_double), value :: dt
      real(c_double), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_double), intent(inout) :: work(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_yield_strength_for_ductility
    function rm_dynamics_yield_strength_for_ductility_f32(sys, mu, hardening, dt, ag, samples, work, out, detail) &
        bind(c, name='rm_dynamics_yield_strength_for_ductility_f32')
      import
      integer(c_int32_t) :: rm_dynamics_yield_strength_for_ductility_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: mu
      real(c_float), value :: hardening
      real(c_float), value :: dt
      real(c_float), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_float), intent(inout) :: work(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_yield_strength_for_ductility_f32
    function rm_dynamics_constant_ductility_spectrum(ag, samples, dt, zeta, mu, hardening, periods, periods_len, work, out, detail) &
        bind(c, name='rm_dynamics_constant_ductility_spectrum')
      import
      integer(c_int32_t) :: rm_dynamics_constant_ductility_spectrum
      real(c_double), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_double), value :: dt
      real(c_double), value :: zeta
      real(c_double), value :: mu
      real(c_double), value :: hardening
      real(c_double), intent(in) :: periods(*)
      integer(c_size_t), value :: periods_len
      real(c_double), intent(inout) :: work(*)
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_constant_ductility_spectrum
    function rm_dynamics_constant_ductility_spectrum_f32(ag, samples, dt, zeta, mu, hardening, periods, periods_len, work, out, detail) &
        bind(c, name='rm_dynamics_constant_ductility_spectrum_f32')
      import
      integer(c_int32_t) :: rm_dynamics_constant_ductility_spectrum_f32
      real(c_float), intent(in) :: ag(*)
      integer(c_size_t), value :: samples
      real(c_float), value :: dt
      real(c_float), value :: zeta
      real(c_float), value :: mu
      real(c_float), value :: hardening
      real(c_float), intent(in) :: periods(*)
      integer(c_size_t), value :: periods_len
      real(c_float), intent(inout) :: work(*)
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_constant_ductility_spectrum_f32
    function rm_dynamics_half_sine_pulse_response(sys, td, t, out, detail) &
        bind(c, name='rm_dynamics_half_sine_pulse_response')
      import
      integer(c_int32_t) :: rm_dynamics_half_sine_pulse_response
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: td
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_half_sine_pulse_response
    function rm_dynamics_half_sine_pulse_response_f32(sys, td, t, out, detail) &
        bind(c, name='rm_dynamics_half_sine_pulse_response_f32')
      import
      integer(c_int32_t) :: rm_dynamics_half_sine_pulse_response_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: td
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_half_sine_pulse_response_f32
    function rm_dynamics_triangular_pulse_response(sys, td, t, out, detail) &
        bind(c, name='rm_dynamics_triangular_pulse_response')
      import
      integer(c_int32_t) :: rm_dynamics_triangular_pulse_response
      type(rm_dynamics_sdof), intent(in) :: sys
      real(c_double), value :: td
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_triangular_pulse_response
    function rm_dynamics_triangular_pulse_response_f32(sys, td, t, out, detail) &
        bind(c, name='rm_dynamics_triangular_pulse_response_f32')
      import
      integer(c_int32_t) :: rm_dynamics_triangular_pulse_response_f32
      type(rm_dynamics_sdof_f32), intent(in) :: sys
      real(c_float), value :: td
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(c_ptr), value :: detail
    end function rm_dynamics_triangular_pulse_response_f32
    function rm_dynamics_modes_work_len(n) &
        bind(c, name='rm_dynamics_modes_work_len')
      import
      integer(c_size_t) :: rm_dynamics_modes_work_len
      integer(c_size_t), value :: n
    end function rm_dynamics_modes_work_len
    function rm_dynamics_newmark_mdof_work_len(n) &
        bind(c, name='rm_dynamics_newmark_mdof_work_len')
      import
      integer(c_size_t) :: rm_dynamics_newmark_mdof_work_len
      integer(c_size_t), value :: n
    end function rm_dynamics_newmark_mdof_work_len
    function rm_dynamics_error_kind(code) &
        bind(c, name='rm_dynamics_error_kind')
      import
      integer(c_int32_t) :: rm_dynamics_error_kind
      integer(c_int32_t), value :: code
    end function rm_dynamics_error_kind
  end interface
  public :: rm_dynamics_newmark, rm_dynamics_newmark_f32
  public :: rm_dynamics_central_difference, rm_dynamics_central_difference_f32
  public :: rm_dynamics_piecewise_exact, rm_dynamics_piecewise_exact_f32
  public :: rm_dynamics_piecewise_peak, rm_dynamics_piecewise_peak_f32
  public :: rm_dynamics_response_spectrum, rm_dynamics_response_spectrum_f32
  public :: rm_dynamics_modes, rm_dynamics_modes_f32
  public :: rm_dynamics_participation, rm_dynamics_participation_f32
  public :: rm_dynamics_srss, rm_dynamics_srss_f32
  public :: rm_dynamics_cqc, rm_dynamics_cqc_f32
  public :: rm_dynamics_sdof_new, rm_dynamics_sdof_new_f32
  public :: rm_dynamics_sdof_from_period, rm_dynamics_sdof_from_period_f32
  public :: rm_dynamics_sdof_from_mass_stiffness, rm_dynamics_sdof_from_mass_stiffness_f32
  public :: rm_dynamics_harmonic_response, rm_dynamics_harmonic_response_f32
  public :: rm_dynamics_resonance_peak, rm_dynamics_resonance_peak_f32
  public :: rm_dynamics_rayleigh_coefficients, rm_dynamics_rayleigh_coefficients_f32
  public :: rm_dynamics_rayleigh_ratio, rm_dynamics_rayleigh_ratio_f32
  public :: rm_dynamics_zeta_from_decay, rm_dynamics_zeta_from_decay_f32
  public :: rm_dynamics_zeta_from_half_power, rm_dynamics_zeta_from_half_power_f32
  public :: rm_dynamics_cqc_correlation, rm_dynamics_cqc_correlation_f32
  public :: rm_dynamics_sdof_period, rm_dynamics_sdof_period_f32
  public :: rm_dynamics_sdof_damped_omega, rm_dynamics_sdof_damped_omega_f32
  public :: rm_dynamics_free_response, rm_dynamics_free_response_f32
  public :: rm_dynamics_step_response, rm_dynamics_step_response_f32
  public :: rm_dynamics_rectangular_pulse_response, rm_dynamics_rectangular_pulse_response_f32
  public :: rm_dynamics_ramp_step_response, rm_dynamics_ramp_step_response_f32
  public :: rm_dynamics_rayleigh_damping_matrix, rm_dynamics_rayleigh_damping_matrix_f32
  public :: rm_dynamics_modal_damping_matrix, rm_dynamics_modal_damping_matrix_f32
  public :: rm_dynamics_modal_damping_ratios, rm_dynamics_modal_damping_ratios_f32
  public :: rm_dynamics_newmark_bilinear, rm_dynamics_newmark_bilinear_f32
  public :: rm_dynamics_newmark_mdof, rm_dynamics_newmark_mdof_f32
  public :: rm_dynamics_energy_history, rm_dynamics_energy_history_f32
  public :: rm_dynamics_input_energy_spectrum, rm_dynamics_input_energy_spectrum_f32
  public :: rm_dynamics_modal_time_history, rm_dynamics_modal_time_history_f32
  public :: rm_dynamics_modal_force_frf, rm_dynamics_modal_force_frf_f32
  public :: rm_dynamics_modal_ground_frf, rm_dynamics_modal_ground_frf_f32
  public :: rm_dynamics_response_spectrum_total, rm_dynamics_response_spectrum_total_f32
  public :: rm_dynamics_ductility_demand, rm_dynamics_ductility_demand_f32
  public :: rm_dynamics_yield_strength_for_ductility, rm_dynamics_yield_strength_for_ductility_f32
  public :: rm_dynamics_constant_ductility_spectrum, rm_dynamics_constant_ductility_spectrum_f32
  public :: rm_dynamics_half_sine_pulse_response, rm_dynamics_half_sine_pulse_response_f32
  public :: rm_dynamics_triangular_pulse_response, rm_dynamics_triangular_pulse_response_f32
  public :: rm_dynamics_modes_work_len, rm_dynamics_newmark_mdof_work_len
  public :: rm_dynamics_error_kind
contains
  pure integer function rm_dynamics_error_kind(status)
    integer(c_int32_t), intent(in) :: status
    rm_dynamics_error_kind = iand(status, 255_c_int32_t)
  end function rm_dynamics_error_kind
  pure integer function rm_dynamics_error_position(status)
    integer(c_int32_t), intent(in) :: status
    rm_dynamics_error_position = status / 256 - 1
  end function rm_dynamics_error_position
end module ricemath_dynamics
