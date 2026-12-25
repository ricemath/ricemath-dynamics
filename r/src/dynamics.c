/* .Call wrappers of the C library of capi/. Each wrapper checks its inputs, calls the C
   library and returns a numeric vector, or a failure list that the R code turns into an error. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_dynamics.h"
#include "ricemath_dynamics_uncertain.h"

static SEXP failure(int32_t code, const rm_dynamics_error_detail *d) {
  SEXP out = PROTECT(allocVector(VECSXP, 4));
  SEXP names = PROTECT(allocVector(STRSXP, 4));
  const char *nm[4] = {"code", "kind", "field", "reason"};
  for (int i = 0; i < 4; i++) SET_STRING_ELT(names, i, mkChar(nm[i]));
  SET_VECTOR_ELT(out, 0, ScalarInteger((int)code));
  SET_VECTOR_ELT(out, 1, mkString(rm_dynamics_error_kind_name(code & 255)));
  SET_VECTOR_ELT(out, 2, mkString(d->field));
  SET_VECTOR_ELT(out, 3, mkString(d->reason));
  setAttrib(out, R_NamesSymbol, names);
  setAttrib(out, R_ClassSymbol, mkString("ricemath_dynamics_failure"));
  UNPROTECT(2);
  return out;
}

static SEXP finish(int32_t code, const rm_dynamics_error_detail *d, const double *v, R_xlen_t n) {
  if (code != 0) return failure(code, d);
  SEXP out = PROTECT(allocVector(REALSXP, n));
  if (n > 0) memcpy(REAL(out), v, (size_t)n * sizeof(double));
  UNPROTECT(1);
  return out;
}

static double num(SEXP x, R_xlen_t i) {
  if (TYPEOF(x) != REALSXP || XLENGTH(x) <= i) error("a number is needed");
  return REAL(x)[i];
}

/* A count from R: a whole number in range, else an R error (the library is not called). */
static size_t count(SEXP x) {
  double v = (TYPEOF(x) == REALSXP && XLENGTH(x) == 1) ? REAL(x)[0] : -1.0;
  if (!(v >= 0.0 && v <= 4294967295.0) || v != (double)(size_t)v) error("a count must be a whole number of 0 or more");
  return (size_t)v;
}

static const double *vec(SEXP x, R_xlen_t *n) {
  if (TYPEOF(x) != REALSXP) error("a numeric vector is needed");
  *n = XLENGTH(x);
  return REAL(x);
}

static double *work(size_t n) { return (double *)R_alloc(n > 0 ? n : 1, sizeof(double)); }

static size_t mul(size_t a, size_t b) {
  if (b != 0 && a > ((size_t)1 << 40) / b) error("the size is too large");
  return a * b;
}

#define SCALARS(NAME, NIN, NOUT, SETUP, CALL, POST) \
  SEXP r_##NAME(SEXP x) { \
    if (TYPEOF(x) != REALSXP || XLENGTH(x) != NIN) error("%d numbers are needed", NIN); \
    const double *a = REAL(x); double out[NOUT] = {0}; \
    rm_dynamics_error_detail d; memset(&d, 0, sizeof d); \
    SETUP int32_t c = CALL; POST \
    return finish(c, &d, out, NOUT); }
#define SYS rm_dynamics_sdof s = {a[0], a[1]};
#define NEWSYS rm_dynamics_sdof s = {0, 0};
#define SYSOUT out[0] = s.omega; out[1] = s.zeta;
#define NOSYS
#define NOPOST

SCALARS(sdof_new, 2, 2, NEWSYS, rm_dynamics_sdof_new(a[0], a[1], &s, &d), SYSOUT)
SCALARS(sdof_from_period, 2, 2, NEWSYS, rm_dynamics_sdof_from_period(a[0], a[1], &s, &d), SYSOUT)
SCALARS(sdof_from_mass_stiffness, 3, 2, NEWSYS, rm_dynamics_sdof_from_mass_stiffness(a[0], a[1], a[2], &s, &d), SYSOUT)
SCALARS(sdof_period, 2, 1, SYS, rm_dynamics_sdof_period(&s, out, &d), NOPOST)
SCALARS(sdof_damped_omega, 2, 1, SYS, rm_dynamics_sdof_damped_omega(&s, out, &d), NOPOST)
SCALARS(free_response, 5, 3, SYS, rm_dynamics_free_response(&s, a[2], a[3], a[4], out, &d), NOPOST)
SCALARS(step_response, 3, 2, SYS, rm_dynamics_step_response(&s, a[2], out, &d), NOPOST)
SCALARS(rectangular_pulse_response, 4, 2, SYS, rm_dynamics_rectangular_pulse_response(&s, a[2], a[3], out, &d), NOPOST)
SCALARS(ramp_step_response, 4, 2, SYS, rm_dynamics_ramp_step_response(&s, a[2], a[3], out, &d), NOPOST)
SCALARS(harmonic_response, 2, 5, NOSYS, rm_dynamics_harmonic_response(a[0], a[1], out, &d), NOPOST)
SCALARS(resonance_peak, 1, 2, NOSYS, rm_dynamics_resonance_peak(a[0], out, &d), NOPOST)
SCALARS(rayleigh_coefficients, 4, 2, NOSYS, rm_dynamics_rayleigh_coefficients(a[0], a[1], a[2], a[3], out, &d), NOPOST)
SCALARS(rayleigh_ratio, 3, 1, NOSYS, rm_dynamics_rayleigh_ratio(a[0], a[1], a[2], out, &d), NOPOST)
SCALARS(zeta_from_half_power, 2, 1, NOSYS, rm_dynamics_zeta_from_half_power(a[0], a[1], out, &d), NOPOST)
SCALARS(cqc_correlation, 2, 1, NOSYS, rm_dynamics_cqc_correlation(a[0], a[1], out, &d), NOPOST)
SCALARS(half_sine_pulse_response, 4, 2, SYS, rm_dynamics_half_sine_pulse_response(&s, a[2], a[3], out, &d), NOPOST)
SCALARS(triangular_pulse_response, 4, 2, SYS, rm_dynamics_triangular_pulse_response(&s, a[2], a[3], out, &d), NOPOST)

SEXP r_zeta_from_decay(SEXP u_first, SEXP u_last, SEXP cycles) {
  double out[1] = {0};
  rm_dynamics_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_dynamics_zeta_from_decay(num(u_first, 0), num(u_last, 0), (uint32_t)count(cycles), out, &d);
  return finish(c, &d, out, 1);
}

SEXP r_srss(SEXP r) {
  R_xlen_t n;
  const double *p = vec(r, &n);
  double out[1] = {0};
  rm_dynamics_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_dynamics_srss(p, (size_t)n, out, &d);
  return finish(c, &d, out, 1);
}

SEXP r_cqc(SEXP r, SEXP omega, SEXP zeta) {
  R_xlen_t nr, no;
  const double *pr = vec(r, &nr), *po = vec(omega, &no);
  double out[1] = {0};
  rm_dynamics_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_dynamics_cqc(pr, (size_t)nr, po, (size_t)no, num(zeta, 0), out, &d);
  return finish(c, &d, out, 1);
}

SEXP r_participation(SEXP m, SEXP phi, SEXP iota, SEXP n) {
  R_xlen_t a, b, e;
  const double *pm = vec(m, &a), *pp = vec(phi, &b), *pi = vec(iota, &e);
  double out[2] = {0, 0};
  rm_dynamics_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_dynamics_participation(pm, count(n), pp, pi, out, &d);
  return finish(c, &d, out, 2);
}

SEXP r_modes_work_len(SEXP n) { return ScalarReal((double)rm_dynamics_modes_work_len(count(n))); }

/* Result: omega2 (n values) then phi (n n values, in the order of the library). */
SEXP r_modes(SEXP k, SEXP m, SEXP nn) {
  R_xlen_t a, b;
  const double *pk = vec(k, &a), *pm = vec(m, &b);
  size_t n = count(nn), nsq = mul(n, n);
  double *res = work(n + nsq), *w = work(rm_dynamics_modes_work_len(n));
  rm_dynamics_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_dynamics_modes(pk, pm, n, res, res + n, w, &d);
  return finish(c, &d, res, (R_xlen_t)(n + nsq));
}

#define HISTORY(NAME, CHECK, CALL) \
  SEXP r_##NAME(SEXP sys, SEXP extra, SEXP dt, SEXP init, SEXP p) { \
    R_xlen_t np, ni, ne; \
    const double *pp = vec(p, &np), *pi = vec(init, &ni), *pe = vec(extra, &ne); \
    if (XLENGTH(sys) != 2) error("sys must have 2 numbers"); \
    if (ni != 2) error("init must have 2 numbers"); \
    CHECK \
    rm_dynamics_sdof s = {num(sys, 0), num(sys, 1)}; \
    double h = num(dt, 0); \
    size_t rows = mul((size_t)np, 3); \
    double *out = work(rows); \
    rm_dynamics_error_detail d; \
    memset(&d, 0, sizeof d); \
    int32_t c = CALL; \
    return finish(c, &d, out, (R_xlen_t)rows); }
#define NEEDS2 if (ne != 2) error("gamma and beta are needed");
#define NOEXTRA (void)pe;

HISTORY(newmark, NEEDS2, rm_dynamics_newmark(&s, pe[0], pe[1], h, pp, (size_t)np, pi, out, &d))
HISTORY(central_difference, NOEXTRA, rm_dynamics_central_difference(&s, h, pp, (size_t)np, pi, out, &d))
HISTORY(piecewise_exact, NOEXTRA, rm_dynamics_piecewise_exact(&s, h, pp, (size_t)np, pi, out, &d))

SEXP r_piecewise_peak(SEXP sys, SEXP dt, SEXP p) {
  R_xlen_t np;
  const double *pp = vec(p, &np);
  if (TYPEOF(sys) != REALSXP || XLENGTH(sys) != 2) error("sys must have 2 numbers");
  rm_dynamics_sdof s = {num(sys, 0), num(sys, 1)};
  double out[1] = {0};
  rm_dynamics_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_dynamics_piecewise_peak(&s, num(dt, 0), pp, (size_t)np, out, &d);
  return finish(c, &d, out, 1);
}

SEXP r_response_spectrum(SEXP ag, SEXP dt, SEXP zeta, SEXP periods) {
  R_xlen_t na, nq;
  const double *pa = vec(ag, &na), *pq = vec(periods, &nq);
  size_t rows = mul((size_t)nq, 3);
  double *out = work(rows);
  rm_dynamics_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t c = rm_dynamics_response_spectrum(pa, (size_t)na, num(dt, 0), num(zeta, 0), pq, (size_t)nq, out, &d);
  return finish(c, &d, out, (R_xlen_t)rows);
}

/* Functions of 2026-12: a vector argument, one result vector. A length that does not match is an R
   error; the library checks the values. */
static size_t side(R_xlen_t len, size_t n, const char *what) {
  if ((size_t)len != mul(n, n)) error("%s needs n by n values", what);
  return n;
}
static void need(R_xlen_t len, size_t n, const char *what) {
  if ((size_t)len != n) error("%s needs %d values", what, (int)n);
}

SEXP r_rayleigh_damping_matrix(SEXP a0, SEXP a1, SEXP m, SEXP k, SEXP nn) {
  R_xlen_t lm, lk;
  const double *pm = vec(m, &lm), *pk = vec(k, &lk);
  size_t n = count(nn);
  side(lm, n, "m"); side(lk, n, "k");
  double *c = work(mul(n, n));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_rayleigh_damping_matrix(num(a0, 0), num(a1, 0), pm, pk, n, c, &d);
  return finish(r, &d, c, (R_xlen_t)mul(n, n));
}

SEXP r_modal_damping_matrix(SEXP m, SEXP phi, SEXP omega2, SEXP zeta, SEXP nn) {
  R_xlen_t lm, lp, lo, lz;
  const double *pm = vec(m, &lm), *pp = vec(phi, &lp), *po = vec(omega2, &lo), *pz = vec(zeta, &lz);
  size_t n = count(nn);
  side(lm, n, "m"); side(lp, n, "phi"); need(lo, n, "omega2"); need(lz, n, "zeta");
  double *w = work(mul(n, n)), *c = work(mul(n, n));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_modal_damping_matrix(pm, pp, po, pz, n, w, c, &d);
  return finish(r, &d, c, (R_xlen_t)mul(n, n));
}

SEXP r_modal_damping_ratios(SEXP c, SEXP phi, SEXP omega2, SEXP nn) {
  R_xlen_t lc, lp, lo;
  const double *pc = vec(c, &lc), *pp = vec(phi, &lp), *po = vec(omega2, &lo);
  size_t n = count(nn);
  side(lc, n, "c"); side(lp, n, "phi"); need(lo, n, "omega2");
  double *z = work(n);
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_modal_damping_ratios(pc, pp, po, n, z, &d);
  return finish(r, &d, z, (R_xlen_t)n);
}

/* The frequency response of a modal basis: n pairs [real, imaginary]. */
SEXP r_modal_force_frf(SEXP omega2, SEXP phi, SEXP nn, SEXP zeta, SEXP force, SEXP w) {
  R_xlen_t lo, lp, lf;
  const double *po = vec(omega2, &lo), *pp = vec(phi, &lp), *pf = vec(force, &lf);
  size_t n = count(nn);
  need(lo, n, "omega2"); side(lp, n, "phi"); need(lf, n, "force");
  double *out = work(mul(n, 2));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_modal_force_frf(po, pp, n, num(zeta, 0), pf, num(w, 0), out, &d);
  return finish(r, &d, out, (R_xlen_t)mul(n, 2));
}

SEXP r_modal_ground_frf(SEXP omega2, SEXP phi, SEXP nn, SEXP gamma, SEXP zeta, SEXP w) {
  R_xlen_t lo, lp, lg;
  const double *po = vec(omega2, &lo), *pp = vec(phi, &lp), *pg = vec(gamma, &lg);
  size_t n = count(nn);
  need(lo, n, "omega2"); side(lp, n, "phi"); need(lg, n, "gamma");
  double *out = work(mul(n, 2));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_modal_ground_frf(po, pp, n, pg, num(zeta, 0), num(w, 0), out, &d);
  return finish(r, &d, out, (R_xlen_t)mul(n, 2));
}

SEXP r_modal_time_history(SEXP omega2, SEXP phi, SEXP nn, SEXP gamma, SEXP zeta, SEXP ag, SEXP dt, SEXP dof) {
  R_xlen_t lo, lp, lg, la;
  const double *po = vec(omega2, &lo), *pp = vec(phi, &lp), *pg = vec(gamma, &lg), *pa = vec(ag, &la);
  size_t n = count(nn);
  need(lo, n, "omega2"); side(lp, n, "phi"); need(lg, n, "gamma");
  double *w = work(mul((size_t)la, 3)), *out = work((size_t)la);
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_modal_time_history(po, pp, n, pg, num(zeta, 0), pa, (size_t)la, num(dt, 0), count(dof), w, out, &d);
  return finish(r, &d, out, la);
}

SEXP r_newmark_mdof(SEXP m, SEXP c, SEXP k, SEXP nn, SEXP dt, SEXP p, SEXP u0, SEXP v0) {
  R_xlen_t lm, lc, lk, lp, l0, lv;
  const double *pm = vec(m, &lm), *pc = vec(c, &lc), *pk = vec(k, &lk), *pp = vec(p, &lp);
  const double *p0 = vec(u0, &l0), *pv = vec(v0, &lv);
  size_t n = count(nn);
  side(lm, n, "m"); side(lc, n, "c"); side(lk, n, "k"); need(l0, n, "u0"); need(lv, n, "v0");
  double *w = work(rm_dynamics_newmark_mdof_work_len(n)), *out = work(mul((size_t)lp, 3));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_newmark_mdof(pm, pc, pk, n, num(dt, 0), pp, (size_t)lp, p0, pv, w, out, &d);
  return finish(r, &d, out, (R_xlen_t)mul((size_t)lp, 3));
}

SEXP r_newmark_bilinear(SEXP sys, SEXP fy, SEXP h, SEXP dt, SEXP p) {
  R_xlen_t np;
  const double *pp = vec(p, &np);
  if (TYPEOF(sys) != REALSXP || XLENGTH(sys) != 2) error("sys must have 2 numbers");
  rm_dynamics_sdof s = {num(sys, 0), num(sys, 1)};
  double *out = work(mul((size_t)np, 4));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_newmark_bilinear(&s, num(fy, 0), num(h, 0), num(dt, 0), pp, (size_t)np, out, &d);
  return finish(r, &d, out, (R_xlen_t)mul((size_t)np, 4));
}

SEXP r_energy_history(SEXP sys, SEXP dt, SEXP ag) {
  R_xlen_t na;
  const double *pa = vec(ag, &na);
  if (TYPEOF(sys) != REALSXP || XLENGTH(sys) != 2) error("sys must have 2 numbers");
  rm_dynamics_sdof s = {num(sys, 0), num(sys, 1)};
  double *out = work(mul((size_t)na, 4));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_energy_history(&s, num(dt, 0), pa, (size_t)na, out, &d);
  return finish(r, &d, out, (R_xlen_t)mul((size_t)na, 4));
}

SEXP r_input_energy_spectrum(SEXP ag, SEXP dt, SEXP zeta, SEXP periods) {
  R_xlen_t na, nq;
  const double *pa = vec(ag, &na), *pq = vec(periods, &nq);
  double *out = work(mul((size_t)nq, 2));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_input_energy_spectrum(pa, (size_t)na, num(dt, 0), num(zeta, 0), pq, (size_t)nq, out, &d);
  return finish(r, &d, out, (R_xlen_t)mul((size_t)nq, 2));
}

SEXP r_response_spectrum_total(SEXP ag, SEXP dt, SEXP zeta, SEXP periods) {
  R_xlen_t na, nq;
  const double *pa = vec(ag, &na), *pq = vec(periods, &nq);
  double *w = work(mul((size_t)na, 3)), *out = work(mul((size_t)nq, 2));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_response_spectrum_total(pa, (size_t)na, num(dt, 0), num(zeta, 0), pq, (size_t)nq, w, out, &d);
  return finish(r, &d, out, (R_xlen_t)mul((size_t)nq, 2));
}

/* ductility_demand (which = 0: second number is the yield force) and yield_strength_for_ductility
   (which = 1: second number is the ductility). */
static SEXP ductility_one(int which, SEXP sys, SEXP x, SEXP h, SEXP dt, SEXP ag) {
  R_xlen_t na;
  const double *pa = vec(ag, &na);
  if (TYPEOF(sys) != REALSXP || XLENGTH(sys) != 2) error("sys must have 2 numbers");
  rm_dynamics_sdof s = {num(sys, 0), num(sys, 1)};
  double *w = work(mul((size_t)na, 4)), out[1] = {0};
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = which == 0
    ? rm_dynamics_ductility_demand(&s, num(x, 0), num(h, 0), num(dt, 0), pa, (size_t)na, w, out, &d)
    : rm_dynamics_yield_strength_for_ductility(&s, num(x, 0), num(h, 0), num(dt, 0), pa, (size_t)na, w, out, &d);
  return finish(r, &d, out, 1);
}
SEXP r_ductility_demand(SEXP sys, SEXP fy, SEXP h, SEXP dt, SEXP ag) { return ductility_one(0, sys, fy, h, dt, ag); }
SEXP r_yield_strength_for_ductility(SEXP sys, SEXP mu, SEXP h, SEXP dt, SEXP ag) {
  return ductility_one(1, sys, mu, h, dt, ag);
}

SEXP r_constant_ductility_spectrum(SEXP ag, SEXP dt, SEXP zeta, SEXP mu, SEXP h, SEXP periods) {
  R_xlen_t na, nq;
  const double *pa = vec(ag, &na), *pq = vec(periods, &nq);
  double *w = work(mul((size_t)na, 4)), *out = work(mul((size_t)nq, 3));
  rm_dynamics_error_detail d; memset(&d, 0, sizeof d);
  int32_t r = rm_dynamics_constant_ductility_spectrum(pa, (size_t)na, num(dt, 0), num(zeta, 0), num(mu, 0), num(h, 0),
                                                      pq, (size_t)nq, w, out, &d);
  return finish(r, &d, out, (R_xlen_t)mul((size_t)nq, 3));
}

/* Numbers with an uncertainty: the _propagate functions of the C library, by name. Result: a list
   of value, std_dev, note (one number each for each output) and grad (row-major, outputs by inputs). */
typedef void (*any_fn)(void);
typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *,
                           rm_dynamics_error_detail *);
typedef int32_t (*prop_cycles_fn)(const double *, const double *, const double *, double *, double *, int32_t *,
                                  double *, uint32_t, rm_dynamics_error_detail *);
#define PROP(f, nin, nout) {#f, (any_fn)&rm_dynamics_##f##_propagate, nin, nout, 0}
static const struct { const char *name; any_fn fn; int nin, nout, cycles; } props[] = {
  PROP(sdof_new, 2, 2), PROP(sdof_from_period, 2, 2), PROP(sdof_from_mass_stiffness, 3, 2),
  PROP(sdof_period, 2, 1), PROP(sdof_damped_omega, 2, 1), PROP(free_response, 5, 3),
  PROP(step_response, 3, 2), PROP(rectangular_pulse_response, 4, 2), PROP(ramp_step_response, 4, 2),
  PROP(harmonic_response, 2, 5), PROP(resonance_peak, 1, 2), PROP(rayleigh_coefficients, 4, 2),
  PROP(rayleigh_ratio, 3, 1), PROP(half_sine_pulse_response, 4, 2), PROP(triangular_pulse_response, 4, 2), PROP(zeta_from_half_power, 2, 1), PROP(cqc_correlation, 2, 1),
  {"zeta_from_decay", (any_fn)&rm_dynamics_zeta_from_decay_propagate, 2, 1, 1}, {NULL, NULL, 0, 0, 0}};

SEXP r_propagate(SEXP name, SEXP value, SEXP std_dev, SEXP corr, SEXP cycles) {
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) error("a function name is needed");
  const char *nm = CHAR(STRING_ELT(name, 0));
  int k = 0;
  while (props[k].name != NULL && strcmp(props[k].name, nm) != 0) k++;
  if (props[k].name == NULL) error("no uncertain form of %s", nm);
  int nin = props[k].nin, nout = props[k].nout;
  if (TYPEOF(value) != REALSXP || XLENGTH(value) != nin || TYPEOF(std_dev) != REALSXP || XLENGTH(std_dev) != nin)
    error("%d values and %d std_dev are needed", nin, nin);
  const double *pc = NULL;
  if (corr != R_NilValue) {
    if (TYPEOF(corr) != REALSXP || XLENGTH(corr) != (R_xlen_t)nin * nin) error("corr must be an n by n matrix");
    pc = REAL(corr);
  }
  double ov[5] = {0}, os[5] = {0}, og[32] = {0};
  int32_t on[5] = {0};
  rm_dynamics_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t c;
  if (props[k].cycles) {
    c = ((prop_cycles_fn)props[k].fn)(REAL(value), REAL(std_dev), pc, ov, os, on, og, (uint32_t)count(cycles), &d);
  } else {
    c = ((prop_fn)props[k].fn)(REAL(value), REAL(std_dev), pc, ov, os, on, og, &d);
  }
  if (c != 0) return failure(c, &d);
  SEXP out = PROTECT(allocVector(VECSXP, 4));
  SEXP names = PROTECT(allocVector(STRSXP, 4));
  const char *nms[4] = {"value", "std_dev", "note", "grad"};
  for (int i = 0; i < 4; i++) SET_STRING_ELT(names, i, mkChar(nms[i]));
  SEXP v = PROTECT(allocVector(REALSXP, nout)), s = PROTECT(allocVector(REALSXP, nout));
  SEXP n = PROTECT(allocVector(INTSXP, nout)), g = PROTECT(allocVector(REALSXP, (R_xlen_t)nout * nin));
  memcpy(REAL(v), ov, (size_t)nout * sizeof(double));
  memcpy(REAL(s), os, (size_t)nout * sizeof(double));
  memcpy(INTEGER(n), on, (size_t)nout * sizeof(int32_t));
  memcpy(REAL(g), og, (size_t)nout * nin * sizeof(double));
  SET_VECTOR_ELT(out, 0, v);
  SET_VECTOR_ELT(out, 1, s);
  SET_VECTOR_ELT(out, 2, n);
  SET_VECTOR_ELT(out, 3, g);
  setAttrib(out, R_NamesSymbol, names);
  UNPROTECT(6);
  return out;
}

SEXP r_version(void) { return mkString(rm_dynamics_version()); }

#define E1(f, n) {#f, (DL_FUNC)&r_##f, n}
static const R_CallMethodDef calls[] = {
  E1(sdof_new, 1), E1(sdof_from_period, 1), E1(sdof_from_mass_stiffness, 1), E1(sdof_period, 1),
  E1(sdof_damped_omega, 1), E1(free_response, 1), E1(step_response, 1), E1(rectangular_pulse_response, 1),
  E1(ramp_step_response, 1), E1(harmonic_response, 1), E1(resonance_peak, 1), E1(rayleigh_coefficients, 1),
  E1(rayleigh_ratio, 1), E1(zeta_from_half_power, 1), E1(cqc_correlation, 1), E1(zeta_from_decay, 3),
  E1(srss, 1), E1(cqc, 3), E1(participation, 4), E1(modes_work_len, 1), E1(modes, 3),
  E1(newmark, 5), E1(central_difference, 5), E1(piecewise_exact, 5), E1(piecewise_peak, 3),
  E1(response_spectrum, 4), E1(half_sine_pulse_response, 1), E1(triangular_pulse_response, 1),
  E1(rayleigh_damping_matrix, 5), E1(modal_damping_matrix, 5), E1(modal_damping_ratios, 4), E1(modal_force_frf, 6),
  E1(modal_ground_frf, 6), E1(modal_time_history, 8), E1(newmark_mdof, 8), E1(newmark_bilinear, 5),
  E1(energy_history, 3), E1(input_energy_spectrum, 4), E1(response_spectrum_total, 4), E1(ductility_demand, 5),
  E1(yield_strength_for_ductility, 5), E1(constant_ductility_spectrum, 6), E1(propagate, 5), E1(version, 0), {NULL, NULL, 0}};

void R_init_ricemathdynamics(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
