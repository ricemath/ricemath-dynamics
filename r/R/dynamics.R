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

# Functions added in 2026-12. A matrix is passed in the order of the library, as modes() does; the
# results are matrices in the same order. A history has one row per sample.
half_sine_pulse_response <- function(sys, td, t) {
  .named(.check(.Call(C_half_sine_pulse_response, c(.sys(sys), .u(td, 1L), .u(t, 1L)))), c("u", "v"))
}
triangular_pulse_response <- function(sys, td, t) {
  .named(.check(.Call(C_triangular_pulse_response, c(.sys(sys), .u(td, 1L), .u(t, 1L)))), c("u", "v"))
}
rayleigh_damping_matrix <- function(a0, a1, m, k, n = nrow(m)) {
  matrix(.check(.Call(C_rayleigh_damping_matrix, .u(a0, 1L), .u(a1, 1L), .num(m), .num(k), .u(n, 1L))), n, n)
}
modal_damping_matrix <- function(m, phi, omega2, zeta, n = length(omega2)) {
  matrix(.check(.Call(C_modal_damping_matrix, .num(m), .num(phi), .num(omega2), .num(zeta), .u(n, 1L))), n, n)
}
modal_damping_ratios <- function(c, phi, omega2, n = length(omega2)) {
  .check(.Call(C_modal_damping_ratios, .num(c), .num(phi), .num(omega2), .u(n, 1L)))
}
.pairs <- function(v) {
  z <- complex(real = v[c(TRUE, FALSE)], imaginary = v[c(FALSE, TRUE)])
  z
}
modal_force_frf <- function(omega2, phi, zeta, force, w, n = length(omega2)) {
  .pairs(.check(.Call(C_modal_force_frf, .num(omega2), .num(phi), .u(n, 1L), .u(zeta, 1L), .num(force), .u(w, 1L))))
}
modal_ground_frf <- function(omega2, phi, gamma, zeta, w, n = length(omega2)) {
  .pairs(.check(.Call(C_modal_ground_frf, .num(omega2), .num(phi), .u(n, 1L), .num(gamma), .u(zeta, 1L), .u(w, 1L))))
}
modal_time_history <- function(omega2, phi, gamma, zeta, ag, dt, dof, n = length(omega2)) {
  .check(.Call(C_modal_time_history, .num(omega2), .num(phi), .u(n, 1L), .num(gamma), .u(zeta, 1L), .num(ag),
               .u(dt, 1L), .u(dof, 1L)))
}
newmark_mdof <- function(m, c, k, dt, p, u0, v0, n = length(u0)) {
  v <- .check(.Call(C_newmark_mdof, .num(m), .num(c), .num(k), .u(n, 1L), .u(dt, 1L), .num(p), .num(u0), .num(v0)))
  a <- array(v, c(n, 3L, length(v) %/% (3L * n)))
  rows <- function(i) t(a[, i, ])
  list(u = matrix(rows(1L), ncol = n), v = matrix(rows(2L), ncol = n), a = matrix(rows(3L), ncol = n))
}
newmark_bilinear <- function(sys, yield_force, hardening, dt, p) {
  matrix(.check(.Call(C_newmark_bilinear, .sys(sys), .u(yield_force, 1L), .u(hardening, 1L), .u(dt, 1L), .num(p))),
         ncol = 4L, byrow = TRUE, dimnames = list(NULL, c("u", "v", "a", "plastic")))
}
energy_history <- function(sys, dt, ag) {
  matrix(.check(.Call(C_energy_history, .sys(sys), .u(dt, 1L), .num(ag))),
         ncol = 4L, byrow = TRUE, dimnames = list(NULL, c("kinetic", "strain", "damping", "input")))
}
input_energy_spectrum <- function(ag, dt, zeta, periods) {
  matrix(.check(.Call(C_input_energy_spectrum, .num(ag), .u(dt, 1L), .u(zeta, 1L), .num(periods))),
         ncol = 2L, byrow = TRUE, dimnames = list(NULL, c("max_input", "equivalent_velocity")))
}
response_spectrum_total <- function(ag, dt, zeta, periods) {
  matrix(.check(.Call(C_response_spectrum_total, .num(ag), .u(dt, 1L), .u(zeta, 1L), .num(periods))),
         ncol = 2L, byrow = TRUE, dimnames = list(NULL, c("sd", "sa_total")))
}
ductility_demand <- function(sys, yield_force, hardening, dt, ag) {
  .check(.Call(C_ductility_demand, .sys(sys), .u(yield_force, 1L), .u(hardening, 1L), .u(dt, 1L), .num(ag)))
}
yield_strength_for_ductility <- function(sys, mu, hardening, dt, ag) {
  .check(.Call(C_yield_strength_for_ductility, .sys(sys), .u(mu, 1L), .u(hardening, 1L), .u(dt, 1L), .num(ag)))
}
constant_ductility_spectrum <- function(ag, dt, zeta, mu, hardening, periods) {
  matrix(.check(.Call(C_constant_ductility_spectrum, .num(ag), .u(dt, 1L), .u(zeta, 1L), .u(mu, 1L),
                      .u(hardening, 1L), .num(periods))),
         ncol = 3L, byrow = TRUE, dimnames = list(NULL, c("yield_force", "sd", "ductility")))
}
