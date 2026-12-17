# R functions over the .Call wrappers. A failure of the C library becomes an R error of class
# "ricemath_dynamics_error"; the process never stops.

.num <- function(x) as.double(x)

.check <- function(x, call = sys.call(-1L)) {
  if (inherits(x, "ricemath_dynamics_failure")) {
    msg <- if (nzchar(x$field)) paste0(x$kind, " (", x$field, "): ", x$reason) else paste0(x$kind, ": ", x$reason)
    stop(structure(class = c("ricemath_dynamics_error", "error", "condition"),
                   list(message = msg, call = call, code = x$code, kind = x$kind, field = x$field)))
  }
  x
}

.sys <- function(sys) {
  if (!is.numeric(sys) || length(sys) != 2L) {
    stop("sys must come from sdof_new(), sdof_from_period() or sdof_from_mass_stiffness()", call. = FALSE)
  }
  as.double(unclass(sys))
}

.make_sys <- function(v) structure(c(omega = v[1L], zeta = v[2L]), class = "ricemath_sdof")

#' @export
print.ricemath_sdof <- function(x, ...) {
  cat(sprintf("system: omega = %g, zeta = %g\n", x[["omega"]], x[["zeta"]]))
  invisible(x)
}

.u <- function(x, n) {
  if (length(x) != n) stop(sprintf("%d value(s) needed", n), call. = FALSE)
  .num(x)
}
.named <- function(x, nm) stats::setNames(x, nm)

sdof_new <- function(omega, zeta) .make_sys(.check(.Call(C_sdof_new, .num(c(omega, zeta)))))
sdof_from_period <- function(period, zeta) .make_sys(.check(.Call(C_sdof_from_period, .num(c(period, zeta)))))
sdof_from_mass_stiffness <- function(m, k, c) {
  .make_sys(.check(.Call(C_sdof_from_mass_stiffness, .num(base::c(m, k, c)))))
}
sdof_period <- function(sys) .check(.Call(C_sdof_period, .sys(sys)))
sdof_damped_omega <- function(sys) .check(.Call(C_sdof_damped_omega, .sys(sys)))

free_response <- function(sys, u0, v0, t) {
  .named(.check(.Call(C_free_response, c(.sys(sys), .u(u0, 1L), .u(v0, 1L), .u(t, 1L)))), c("u", "v", "a"))
}
step_response <- function(sys, t) {
  .named(.check(.Call(C_step_response, c(.sys(sys), .u(t, 1L)))), c("u", "v"))
}
rectangular_pulse_response <- function(sys, td, t) {
  .named(.check(.Call(C_rectangular_pulse_response, c(.sys(sys), .u(td, 1L), .u(t, 1L)))), c("u", "v"))
}
ramp_step_response <- function(sys, tr, t) {
  .named(.check(.Call(C_ramp_step_response, c(.sys(sys), .u(tr, 1L), .u(t, 1L)))), c("u", "v"))
}
harmonic_response <- function(zeta, r) .check(.Call(C_harmonic_response, c(.u(zeta, 1L), .u(r, 1L))))
resonance_peak <- function(zeta) .check(.Call(C_resonance_peak, .u(zeta, 1L)))

.history <- function(v) matrix(v, ncol = 3L, byrow = TRUE, dimnames = list(NULL, c("u", "v", "a")))
.init <- function(init) {
  if (length(init) != 2L) stop("init must be c(u0, v0)", call. = FALSE)
  .num(init)
}
piecewise_exact <- function(sys, dt, p, init = c(0, 0)) {
  .history(.check(.Call(C_piecewise_exact, .sys(sys), numeric(0), .u(dt, 1L), .init(init), .num(p))))
}
central_difference <- function(sys, dt, p, init = c(0, 0)) {
  .history(.check(.Call(C_central_difference, .sys(sys), numeric(0), .u(dt, 1L), .init(init), .num(p))))
}
newmark <- function(sys, gamma, beta, dt, p, init = c(0, 0)) {
  .history(.check(.Call(C_newmark, .sys(sys), c(.u(gamma, 1L), .u(beta, 1L)), .u(dt, 1L), .init(init), .num(p))))
}
piecewise_peak <- function(sys, dt, p) .check(.Call(C_piecewise_peak, .sys(sys), .u(dt, 1L), .num(p)))

response_spectrum <- function(ag, dt, zeta, periods) {
  v <- .check(.Call(C_response_spectrum, .num(ag), .u(dt, 1L), .u(zeta, 1L), .num(periods)))
  matrix(v, ncol = 3L, byrow = TRUE, dimnames = list(NULL, c("sd", "sv", "sa")))
}

rayleigh_coefficients <- function(omega_i, omega_j, zeta_i, zeta_j) {
  .named(.check(.Call(C_rayleigh_coefficients, .num(c(omega_i, omega_j, zeta_i, zeta_j)))), c("a0", "a1"))
}
rayleigh_ratio <- function(a0, a1, omega) .check(.Call(C_rayleigh_ratio, .num(c(a0, a1, omega))))
zeta_from_decay <- function(u_first, u_last, cycles) {
  .check(.Call(C_zeta_from_decay, .u(u_first, 1L), .u(u_last, 1L), .u(cycles, 1L)))
}
zeta_from_half_power <- function(f1, f2) .check(.Call(C_zeta_from_half_power, .num(c(f1, f2))))

modes_work_len <- function(n) .Call(C_modes_work_len, .u(n, 1L))
modes <- function(k, m, n = nrow(k)) {
  v <- .check(.Call(C_modes, .num(k), .num(m), .u(n, 1L)))
  list(omega2 = v[seq_len(n)], phi = matrix(v[n + seq_len(n * n)], n, n))
}
participation <- function(m, phi, iota, n = length(iota)) {
  .named(.check(.Call(C_participation, .num(m), .num(phi), .num(iota), .u(n, 1L))), c("gamma", "mass"))
}
srss <- function(r) .check(.Call(C_srss, .num(r)))
cqc_correlation <- function(beta, zeta) .check(.Call(C_cqc_correlation, .num(c(beta, zeta))))
cqc <- function(r, omega, zeta) .check(.Call(C_cqc, .num(r), .num(omega), .u(zeta, 1L)))
library_version <- function() .Call(C_version)
