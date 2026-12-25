! One complete call: make a system, read its period, then trigger and read an error.
program first_call
  use, intrinsic :: iso_c_binding
  use ricemath_dynamics
  implicit none
  type(rm_dynamics_sdof) :: sys
  type(rm_dynamics_error_detail), target :: detail
  real(c_double) :: period(1)
  character(len=128) :: reason
  integer :: n
  integer(c_int32_t) :: st
  st = rm_dynamics_sdof_new(6.283185307179586_c_double, 0.05_c_double, sys, c_loc(detail))
  print "(A,I0)", "status: ", st
  st = rm_dynamics_sdof_period(sys, period, c_loc(detail))
  print "(A,I0,A,F8.4)", "status: ", st, "  period: ", period(1)
  st = rm_dynamics_sdof_new(-1.0_c_double, 0.05_c_double, sys, c_loc(detail))
  print "(A,I0,A,I0)", "status: ", st, "  kind: ", rm_dynamics_error_kind(st)
  reason = transfer(detail%reason, reason)
  n = index(reason, c_null_char) - 1
  print "(A,A)", "reason: ", reason(1:n)
end program first_call
