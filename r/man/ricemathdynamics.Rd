\name{ricemathdynamics}
\alias{ricemathdynamics}
\alias{sdof_new}
\alias{sdof_from_period}
\alias{sdof_from_mass_stiffness}
\alias{sdof_period}
\alias{sdof_damped_omega}
\alias{free_response}
\alias{step_response}
\alias{rectangular_pulse_response}
\alias{ramp_step_response}
\alias{half_sine_pulse_response}
\alias{triangular_pulse_response}
\alias{rayleigh_damping_matrix}
\alias{modal_damping_matrix}
\alias{modal_damping_ratios}
\alias{modal_force_frf}
\alias{modal_ground_frf}
\alias{modal_time_history}
\alias{newmark_mdof}
\alias{newmark_bilinear}
\alias{energy_history}
\alias{input_energy_spectrum}
\alias{response_spectrum_total}
\alias{ductility_demand}
\alias{yield_strength_for_ductility}
\alias{constant_ductility_spectrum}
\alias{harmonic_response}
\alias{resonance_peak}
\alias{piecewise_exact}
\alias{piecewise_peak}
\alias{newmark}
\alias{central_difference}
\alias{response_spectrum}
\alias{rayleigh_coefficients}
\alias{rayleigh_ratio}
\alias{zeta_from_decay}
\alias{zeta_from_half_power}
\alias{modes_work_len}
\alias{modes}
\alias{participation}
\alias{srss}
\alias{cqc_correlation}
\alias{cqc}
\alias{library_version}
\title{Structural dynamics functions}
\description{
Responses of a one-mass system, and mode combination for many-mass systems.
Use one consistent unit system; angles are in radians. A rejected input stops
with an error of class \code{ricemath_dynamics_error}.
}
\usage{
sdof_new(omega, zeta)
sdof_from_period(period, zeta)
sdof_from_mass_stiffness(m, k, c)
sdof_period(sys)
sdof_damped_omega(sys)
free_response(sys, u0, v0, t)
step_response(sys, t)
rectangular_pulse_response(sys, td, t)
ramp_step_response(sys, tr, t)
harmonic_response(zeta, r)
resonance_peak(zeta)
piecewise_exact(sys, dt, p, init = c(0, 0))
piecewise_peak(sys, dt, p)
newmark(sys, gamma, beta, dt, p, init = c(0, 0))
central_difference(sys, dt, p, init = c(0, 0))
response_spectrum(ag, dt, zeta, periods)
rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)
rayleigh_ratio(a0, a1, omega)
zeta_from_decay(u_first, u_last, cycles)
zeta_from_half_power(f1, f2)
modes_work_len(n)
modes(k, m, n = nrow(k))
participation(m, phi, iota, n = length(iota))
srss(r)
cqc_correlation(beta, zeta)
cqc(r, omega, zeta)
half_sine_pulse_response(sys, td, t)
triangular_pulse_response(sys, td, t)
rayleigh_damping_matrix(a0, a1, m, k, n = nrow(m))
modal_damping_matrix(m, phi, omega2, zeta, n = length(omega2))
modal_damping_ratios(c, phi, omega2, n = length(omega2))
modal_force_frf(omega2, phi, zeta, force, w, n = length(omega2))
modal_ground_frf(omega2, phi, gamma, zeta, w, n = length(omega2))
modal_time_history(omega2, phi, gamma, zeta, ag, dt, dof, n = length(omega2))
newmark_mdof(m, c, k, dt, p, u0, v0, n = length(u0))
newmark_bilinear(sys, yield_force, hardening, dt, p)
energy_history(sys, dt, ag)
input_energy_spectrum(ag, dt, zeta, periods)
response_spectrum_total(ag, dt, zeta, periods)
ductility_demand(sys, yield_force, hardening, dt, ag)
yield_strength_for_ductility(sys, mu, hardening, dt, ag)
constant_ductility_spectrum(ag, dt, zeta, mu, hardening, periods)
library_version()
}
\arguments{
\item{sys}{a system made by \code{sdof_new}, \code{sdof_from_period} or \code{sdof_from_mass_stiffness}.}
\item{omega, omega2, zeta, period, m, k, c, u0, v0, t, td, tr, r, dt, p, init, gamma, beta, ag, periods, a0, a1, omega_i, omega_j, zeta_i, zeta_j, u_first, u_last, cycles, f1, f2, n, phi, iota, w, force, dof, yield_force, hardening, mu}{numbers or vectors, as described on the user page of this package.}
}
\value{
A number, a named vector, a matrix of history rows, or a list, as described on the user page.
}
\examples{
sys <- sdof_new(2 * pi, 0.05)
free_response(sys, 1, 0, 0.5)
}
