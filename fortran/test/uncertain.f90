! Replays tests/data/uncertain_reference.tsv through the generic interfaces of
! ricemath_dynamics_uncertain, and checks plain bits, near_limit, errors and the correlation matrix.
program uncertain
  use, intrinsic :: iso_c_binding

  use ricemath_dynamics_uncertain
  implicit none
  character(len=*), parameter :: path = "../tests/data/uncertain_reference.tsv"
  character(len=4096) :: line
  integer :: u, ios, rows, bad
  rows = 0; bad = 0
  open (newunit=u, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) stop 2
  do
    read (u, "(A)", iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == "#") cycle
    call row(line)
  end do
  close (u)
  call extra()
  print "(A,I0,A,I0,A)", "fortran uncertain: ", rows, " rows, ", bad, " differences"
  if (bad > 0 .or. rows < 30) stop 1
contains
  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      bad = bad + 1
      print *, "FAIL: ", what
    end if
  end subroutine check

  logical function close_to(a, b)
    real(c_double), intent(in) :: a, b
    close_to = abs(a - b) <= 1.0e-9_c_double * abs(b) + 1.0e-12_c_double
  end function close_to

  subroutine fields(s, f, nf)
    character(len=*), intent(in) :: s
    character(len=512), intent(out) :: f(6)
    integer, intent(out) :: nf
    integer :: i, st
    f = ""; nf = 1; st = 1
    do i = 1, len_trim(s)
      if (s(i:i) == achar(9)) then
        f(nf) = s(st:i - 1); nf = nf + 1; st = i + 1
        if (nf > 6) return
      end if
    end do
    f(nf) = s(st:len_trim(s))
  end subroutine fields

  subroutine numbers(s, x, n)
    character(len=*), intent(in) :: s
    real(c_double), intent(out) :: x(8)
    integer, intent(out) :: n
    integer :: i, st
    x = 0; n = 0; st = 1
    do i = 1, len_trim(s) + 1
      if (i == len_trim(s) + 1 .or. s(min(i, len(s)):min(i, len(s))) == ",") then
        n = n + 1
        read (s(st:i - 1), *) x(n)
        st = i + 1
      end if
    end do
  end subroutine numbers

  subroutine row(text)
    character(len=*), intent(in) :: text
    character(len=512) :: f(6)
    integer :: nf, n, k, idx, i, st
    real(c_double) :: x(8), s(8), g(8), pv, var, rg
    real(c_double) :: plain5(5), grad(8, 5)
    type(measured_out) :: o(5)
    type(measured) :: m(8)
    type(rm_dynamics_sdof) :: sys
    type(measured_sdof) :: ms
    character(len=64) :: name
    call fields(text, f, nf)
    if (nf < 5) return
    name = trim(f(1))
    read (f(2), *) idx
    call numbers(f(3), x, n)
    call numbers(f(5), g, k)
    do i = 1, n
      s(i) = 1.0e-7_c_double * real(i, c_double)
      m(i) = measured(x(i), s(i))
    end do
    ms = measured_sdof(m(1), m(2))
    plain5 = 0; grad = 0; st = 0
    select case (trim(name))
    case ("rayleigh_coefficients")
      st = rm_dynamics_rayleigh_coefficients(x(1), x(2), x(3), x(4), plain5, c_null_ptr)
      call check(rm_dynamics_rayleigh_coefficients(m(1), m(2), m(3), m(4), o(1:2), grad=grad(1:4, 1:2)) == 0, name)
    case ("rayleigh_ratio")
      st = rm_dynamics_rayleigh_ratio(x(1), x(2), x(3), plain5, c_null_ptr)
      call check(rm_dynamics_rayleigh_ratio(m(1), m(2), m(3), o(1:1), grad=grad(1:3, 1:1)) == 0, name)
    case ("zeta_from_decay_3")
      st = rm_dynamics_zeta_from_decay(x(1), x(2), 3_c_int32_t, plain5, c_null_ptr)
      call check(rm_dynamics_zeta_from_decay(m(1), m(2), 3_c_int32_t, o(1:1), grad=grad(1:2, 1:1)) == 0, name)
    case ("zeta_from_half_power")
      st = rm_dynamics_zeta_from_half_power(x(1), x(2), plain5, c_null_ptr)
      call check(rm_dynamics_zeta_from_half_power(m(1), m(2), o(1:1), grad=grad(1:2, 1:1)) == 0, name)
    case ("cqc_correlation")
      st = rm_dynamics_cqc_correlation(x(1), x(2), plain5, c_null_ptr)
      call check(rm_dynamics_cqc_correlation(m(1), m(2), o(1:1), grad=grad(1:2, 1:1)) == 0, name)
    case ("harmonic_response")
      st = rm_dynamics_harmonic_response(x(1), x(2), plain5, c_null_ptr)
      call check(rm_dynamics_harmonic_response(m(1), m(2), o(1:5), grad=grad(1:2, 1:5)) == 0, name)
    case ("resonance_peak")
      st = rm_dynamics_resonance_peak(x(1), plain5, c_null_ptr)
      call check(rm_dynamics_resonance_peak(m(1), o(1:2), grad=grad(1:1, 1:2)) == 0, name)
    case ("sdof_new")
      st = rm_dynamics_sdof_new(x(1), x(2), sys, c_null_ptr)
      plain5(1:2) = [sys%omega, sys%zeta]
      call check(rm_dynamics_sdof_new(m(1), m(2), o(1:2), grad=grad(1:2, 1:2)) == 0, name)
    case ("sdof_from_period")
      st = rm_dynamics_sdof_from_period(x(1), x(2), sys, c_null_ptr)
      plain5(1:2) = [sys%omega, sys%zeta]
      call check(rm_dynamics_sdof_from_period(m(1), m(2), o(1:2), grad=grad(1:2, 1:2)) == 0, name)
    case ("sdof_from_mass_stiffness")
      st = rm_dynamics_sdof_from_mass_stiffness(x(1), x(2), x(3), sys, c_null_ptr)
      plain5(1:2) = [sys%omega, sys%zeta]
      call check(rm_dynamics_sdof_from_mass_stiffness(m(1), m(2), m(3), o(1:2), grad=grad(1:3, 1:2)) == 0, name)
    case ("sdof_period")
      sys = rm_dynamics_sdof(x(1), x(2))
      st = rm_dynamics_sdof_period(sys, plain5, c_null_ptr)
      call check(rm_dynamics_sdof_period(ms, o(1:1), grad=grad(1:2, 1:1)) == 0, name)
    case ("sdof_damped_omega")
      sys = rm_dynamics_sdof(x(1), x(2))
      st = rm_dynamics_sdof_damped_omega(sys, plain5, c_null_ptr)
      if (x(2) == 1.0_c_double) then
        call check(rm_dynamics_sdof_damped_omega(ms, o(1:1)) == RM_DYNAMICS_UNAVAILABLE, name)
        rows = rows + 1
        return
      end if
      call check(rm_dynamics_sdof_damped_omega(ms, o(1:1), grad=grad(1:2, 1:1)) == 0, name)
    case default
      return
    end select
    rows = rows + 1
    call check(st == 0, name)
    pv = plain5(idx + 1)
    call check(transfer(o(idx + 1)%value, 0_c_int64_t) == transfer(pv, 0_c_int64_t), trim(name) // " bits")
    call check(close_to(pv, 0.0_c_double + tsv_value(f(4))), trim(name) // " value")
    var = 0
    do i = 1, n
      call check(close_to(grad(i, idx + 1), g(i)), trim(name) // " gradient")
      var = var + g(i)**2 * s(i)**2
    end do
    rg = sqrt(var)
    call check(close_to(o(idx + 1)%std_dev, rg), trim(name) // " std_dev")
    call check(o(idx + 1)%note == 0, trim(name) // " note")
  end subroutine row

  real(c_double) function tsv_value(s)
    character(len=*), intent(in) :: s
    read (s, *) tsv_value
  end function tsv_value

  subroutine extra()
    type(measured_out) :: o(1), o5(5)
    type(rm_dynamics_error_detail), target :: d
    real(c_double) :: plain(1), corr(3, 3), g(3, 1)
    integer(c_int32_t) :: st
    ! near_limit: omega 0.001 +/- 2 std_dev leaves omega > 0; status 0, result valid, input 3 named
    st = rm_dynamics_rayleigh_ratio(measured(0.5_c_double, 0.0_c_double), measured(0.002_c_double, 0.0_c_double), &
      measured(0.001_c_double, 0.01_c_double), o)
    call check(st == 0, "near_limit status")
    call check(o(1)%note == 1 + 256 * 3, "near_limit note")
    call check(index(measured_note_text(o(1)%note), "near_limit") == 1, "near_limit text")
    call check(index(measured_note_text(0_c_int32_t), "nothing") == 1, "no note text")
    st = rm_dynamics_rayleigh_ratio(0.5_c_double, 0.002_c_double, 0.001_c_double, plain, c_null_ptr)
    call check(transfer(plain(1), 0_c_int64_t) == transfer(o(1)%value, 0_c_int64_t), "near_limit value bits")
    ! exact inputs
    st = rm_dynamics_rayleigh_ratio(measured(0.5_c_double, 0.0_c_double), measured(0.002_c_double, 0.0_c_double), &
      measured(10.0_c_double, 0.0_c_double), o)
    call check(st == 0 .and. o(1)%std_dev == 0 .and. o(1)%note == 0, "exact inputs")
    ! bad std_dev names std_dev
    st = rm_dynamics_rayleigh_ratio(measured(0.5_c_double, -1.0_c_double), measured(0.002_c_double, 0.0_c_double), &
      measured(10.0_c_double, 0.0_c_double), o, detail=d)
    call check(rm_dynamics_error_kind(st) == RM_DYNAMICS_BAD_STD_DEV, "bad std_dev status")
    call check(d%field(1) == "a" .and. d%field(2) == "0" .and. d%field(3) == c_null_char, "bad std_dev field")
    ! nominal outside range is an error as in the plain call
    st = rm_dynamics_rayleigh_ratio(measured(0.5_c_double, 0.0_c_double), measured(0.002_c_double, 0.0_c_double), &
      measured(-1.0_c_double, 0.0_c_double), o)
    call check(rm_dynamics_error_kind(st) == RM_DYNAMICS_INVALID_INPUT, "nominal outside range")
    ! correlation: a0 and a1 fully correlated adds the cross term; identity gives the smaller value
    corr = 0; corr(1, 1) = 1; corr(2, 2) = 1; corr(3, 3) = 1; corr(1, 2) = 1; corr(2, 1) = 1
    st = rm_dynamics_rayleigh_ratio(measured(0.5_c_double, 0.01_c_double), measured(0.002_c_double, 0.0005_c_double), &
      measured(10.0_c_double, 0.0_c_double), o, corr=corr, grad=g)
    call check(st == 0, "correlation status")
    call check(close_to(o(1)%std_dev, abs(g(1, 1) * 0.01_c_double + g(2, 1) * 0.0005_c_double)), "correlation std_dev")
    st = rm_dynamics_harmonic_response(measured(0.7_c_double, 0.0_c_double), measured(1.0_c_double, 0.0_c_double), o5)
    call check(st == 0, "harmonic exact status")
  end subroutine extra
end program uncertain
