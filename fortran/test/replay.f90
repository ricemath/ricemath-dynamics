! Replays the f64 cases of tests/fixtures/cases.tsv through the Fortran binding, and checks errors.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_dynamics
  implicit none
  character(len=*), parameter :: path = "../tests/fixtures/cases.tsv"
  character(len=4096) :: line
  character(len=256) :: f(12)
  integer :: u, ios, nrow, nbad, nerr, nok
  nrow = 0; nbad = 0; nerr = 0; nok = 0
  open (newunit=u, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    print *, "cannot open ", path
    stop 2
  end if
  do
    read (u, "(A)", iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == "#") cycle
    call split(line, f)
    call run_row(f)
  end do
  close (u)
  call version_check()
  call extra_checks()
  print "(A,I0,A,I0,A,I0,A,I0,A)", "fortran replay: ", nrow, " rows, ", nok, " values agree, ", nerr, &
    " errors seen, ", nbad, " differences"
  if (nbad > 0 .or. nok < 100 .or. nerr < 5) stop 1
contains
  ! Given the C version, when read through the binding, then it matches package metadata.
  subroutine version_check()
    character(kind=c_char), pointer :: ch
    type(c_ptr) :: ptr
    character(len=256) :: metadata
    integer :: unit, status, j, first, last
    ptr = rm_dynamics_version()
    if (.not. c_associated(ptr)) stop 1
    open(newunit=unit, file="fpm.toml", status="old", action="read")
    do
      read(unit, "(A)", iostat=status) metadata
      if (status /= 0) stop 1
      if (index(metadata, 'version = "') == 1) exit
    end do
    close(unit)
    first = index(metadata, '"') + 1
    last = index(metadata(first:), '"') + first - 2
    do j = first, last + 1
      call c_f_pointer(ptr, ch)
      if (j <= last) then
        if (ch /= metadata(j:j)) stop 1
      else
        if (ch /= c_null_char) stop 1
      end if
      ptr = transfer(transfer(ptr, 0_c_intptr_t) + 1_c_intptr_t, ptr)
    end do
  end subroutine version_check
  subroutine split(s, parts)
    character(len=*), intent(in) :: s
    character(len=256), intent(out) :: parts(12)
    integer :: i, start, k
    parts = ""
    k = 1; start = 1
    do i = 1, len_trim(s)
      if (s(i:i) == achar(9)) then
        parts(k) = s(start:i - 1); k = k + 1; start = i + 1
        if (k > 12) return
      end if
    end do
    if (k <= 12) parts(k) = s(start:len_trim(s))
  end subroutine split

  subroutine run_row(c)
    character(len=256), intent(in) :: c(12)
    type(rm_dynamics_sdof) :: sys
    real(c_double) :: a(8), o, scale, k, y, out5(5), out3(3), out2(2), eps
    integer(c_int32_t) :: st
    integer :: idx, ios2
    character(len=32) :: fn
    fn = trim(c(1))
    eps = epsilon(1.0_c_double)
    a = 0
    if (trim(c(5)) /= "-" .and. len_trim(c(5)) > 0) return
    select case (trim(fn))
    case ("sdof", "free_response", "step_response", "harmonic_response", "resonance_peak", &
          "rayleigh_coefficients", "zeta_from_decay", "zeta_from_half_power", "rayleigh_ratio", &
          "rectangular_pulse_response", "ramp_step_response", "cqc_correlation")
    case default
      return
    end select
    if (trim(fn) == "sdof" .and. trim(c(2)) /= "mks") return
    nrow = nrow + 1
    read (c(4), *, iostat=ios2) a(1:nargs(trim(fn)))
    if (ios2 /= 0) then
      nbad = nbad + 1; print *, "bad args ", trim(c(4)); return
    end if
    read (c(6), *) idx
    st = call_fn(trim(fn), a, idx, y, sys)
    if (trim(c(7)) /= "-") then
      nerr = nerr + 1
      if (st == 0 .or. rm_dynamics_error_kind(st) < 1) then
        nbad = nbad + 1; print *, "error expected: ", trim(fn), " ", trim(c(3))
      end if
      return
    end if
    read (c(8), *) o; read (c(9), *) scale; read (c(10), *) k
    if (st /= 0) then
      nbad = nbad + 1; print *, "unexpected status ", st, trim(fn), " ", trim(c(3)); return
    end if
    nok = nok + 1
    if (abs(y - o) > k * eps * scale) then
      nbad = nbad + 1
      print *, "difference: ", trim(fn), " ", trim(c(3)), y, o
    end if
    ! keep the unused locals quiet
    out5 = 0; out3 = 0; out2 = 0
  end subroutine run_row

  integer function nargs(fn)
    character(len=*), intent(in) :: fn
    select case (fn)
    case ("sdof"); nargs = 3
    case ("free_response"); nargs = 5
    case ("step_response"); nargs = 3
    case ("harmonic_response", "zeta_from_half_power", "cqc_correlation"); nargs = 2
    case ("resonance_peak"); nargs = 1
    case ("rayleigh_coefficients"); nargs = 4
    case ("zeta_from_decay", "rayleigh_ratio"); nargs = 3
    case ("rectangular_pulse_response", "ramp_step_response"); nargs = 4
    case default; nargs = 0
    end select
  end function nargs

  integer(c_int32_t) function call_fn(fn, a, idx, y, sys) result(st)
    character(len=*), intent(in) :: fn
    real(c_double), intent(in) :: a(8)
    integer, intent(in) :: idx
    real(c_double), intent(out) :: y
    type(rm_dynamics_sdof), intent(inout) :: sys
    real(c_double) :: r5(5), r3(3), r2(2), r1(1)
    integer(c_int32_t) :: s2
    y = 0
    select case (fn)
    case ("sdof")
      st = rm_dynamics_sdof_from_mass_stiffness(a(1), a(2), a(3), sys, c_null_ptr)
      if (st /= 0) return
      select case (idx)
      case (0); y = sys%omega
      case (1); y = sys%zeta
      case (2)
        st = rm_dynamics_sdof_period(sys, r1, c_null_ptr); y = r1(1)
      case default
        st = rm_dynamics_sdof_damped_omega(sys, r1, c_null_ptr); y = r1(1)
      end select
    case ("free_response")
      st = rm_dynamics_sdof_new(a(1), a(2), sys, c_null_ptr)
      if (st /= 0) return
      st = rm_dynamics_free_response(sys, a(3), a(4), a(5), r3, c_null_ptr)
      if (st == 0) y = r3(idx + 1)
    case ("step_response")
      st = rm_dynamics_sdof_new(a(1), a(2), sys, c_null_ptr)
      if (st /= 0) return
      st = rm_dynamics_step_response(sys, a(3), r2, c_null_ptr)
      if (st == 0) y = r2(idx + 1)
    case ("rectangular_pulse_response")
      st = rm_dynamics_sdof_new(a(1), a(2), sys, c_null_ptr)
      if (st /= 0) return
      st = rm_dynamics_rectangular_pulse_response(sys, a(3), a(4), r2, c_null_ptr)
      if (st == 0) y = r2(idx + 1)
    case ("ramp_step_response")
      st = rm_dynamics_sdof_new(a(1), a(2), sys, c_null_ptr)
      if (st /= 0) return
      st = rm_dynamics_ramp_step_response(sys, a(3), a(4), r2, c_null_ptr)
      if (st == 0) y = r2(idx + 1)
    case ("harmonic_response")
      st = rm_dynamics_harmonic_response(a(1), a(2), r5, c_null_ptr)
      if (st == 0) y = r5(idx + 1)
    case ("resonance_peak")
      st = rm_dynamics_resonance_peak(a(1), r2, c_null_ptr)
      if (st == 0) y = r2(idx + 1)
    case ("rayleigh_coefficients")
      st = rm_dynamics_rayleigh_coefficients(a(1), a(2), a(3), a(4), r2, c_null_ptr)
      if (st == 0) y = r2(idx + 1)
    case ("zeta_from_decay")
      st = rm_dynamics_zeta_from_decay(a(1), a(2), int(a(3), c_int32_t), r1, c_null_ptr)
      if (st == 0) y = r1(1)
    case ("zeta_from_half_power")
      st = rm_dynamics_zeta_from_half_power(a(1), a(2), r1, c_null_ptr)
      if (st == 0) y = r1(1)
    case ("rayleigh_ratio")
      st = rm_dynamics_rayleigh_ratio(a(1), a(2), a(3), r1, c_null_ptr)
      if (st == 0) y = r1(1)
    case ("cqc_correlation")
      st = rm_dynamics_cqc_correlation(a(1), a(2), r1, c_null_ptr)
      if (st == 0) y = r1(1)
    case default
      st = -1
    end select
    s2 = st
  end function call_fn

  subroutine extra_checks()
    ! Given bad input, when called with detail, then status and detail name the argument and the process goes on.
    type(rm_dynamics_error_detail), target :: d
    type(rm_dynamics_sdof) :: sys
    real(c_double) :: srss_out(1), r(3)
    integer(c_int32_t) :: st
    st = rm_dynamics_sdof_new(-1.0_c_double, 0.1_c_double, sys, c_loc(d))
    if (rm_dynamics_error_kind(st) /= RM_DYNAMICS_INVALID_INPUT .or. rm_dynamics_error_position(st) /= 0 &
        .or. d%code /= st) then
      nbad = nbad + 1; print *, "detail check failed ", st, d%code
    end if
    ! Given a list with one value, when srss runs, then the answer is the magnitude.
    r = [3.0_c_double, 4.0_c_double, 0.0_c_double]
    st = rm_dynamics_srss(r, 2_c_size_t, srss_out, c_null_ptr)
    if (st /= 0 .or. abs(srss_out(1) - 5.0_c_double) > 1.0e-14_c_double) then
      nbad = nbad + 1; print *, "srss check failed ", st, srss_out(1)
    end if
    ! Given an empty list, when srss runs, then an error comes back and the program continues.
    st = rm_dynamics_srss(r, 0_c_size_t, srss_out, c_null_ptr)
    if (st == 0) then
      nbad = nbad + 1; print *, "empty srss must fail"
    end if
  end subroutine extra_checks
end program replay
