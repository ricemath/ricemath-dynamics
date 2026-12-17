# Replay of the cases of the repository fixtures (tests/fixtures/cases.tsv, f64 rows) through the
# R functions. A row passes when |y - o| <= k * eps * scale, or when the expected error kind is raised.
# The folder comes from RICEMATH_FIXTURES, else it is searched upward from the working directory.

fixture_dir <- function() {
  env <- Sys.getenv("RICEMATH_FIXTURES")
  if (nzchar(env)) return(env)
  d <- normalizePath(getwd())
  for (i in 1:6) {
    cand <- file.path(d, "tests", "fixtures")
    if (file.exists(file.path(cand, "cases.tsv"))) return(cand)
    d <- dirname(d)
  }
  ""
}

fnum <- function(s) {
  s <- tolower(trimws(s))
  if (s == "nan") return(NaN)
  if (s == "inf") return(Inf)
  if (s == "-inf") return(-Inf)
  as.numeric(s)
}
flist <- function(s) {
  if (is.na(s) || s == "-" || s == "") return(numeric(0))
  vapply(strsplit(s, ",", fixed = TRUE)[[1]], fnum, numeric(1), USE.NAMES = FALSE)
}

load_fixtures <- function() {
  dir <- fixture_dir()
  skip_if(!nzchar(dir), "fixtures folder not found")
  recs <- utils::read.delim(file.path(dir, "records.tsv"), comment.char = "#", colClasses = "character")
  records <- stats::setNames(lapply(recs[[2]], flist), recs[[1]])
  cases <- utils::read.delim(file.path(dir, "cases.tsv"), comment.char = "#", colClasses = "character")
  list(records = records, cases = cases)
}

# The value vector of one row, or an error.
run_case <- function(fn, a, rec) {
  n <- function(i) as.integer(a[i])
  rn <- function(i) if (is.na(a[i]) || a[i] < 0 || a[i] > length(rec)) rec else rec[seq_len(a[i])]
  quad <- function(s) c(unclass(s), sdof_period(s), sdof_damped_omega(s))
  switch(fn,
    "sdof mks" = quad(sdof_from_mass_stiffness(a[1], a[2], a[3])),
    "sdof period" = quad(sdof_from_period(a[1], a[2])),
    free_response = free_response(sdof_new(a[1], a[2]), a[3], a[4], a[5]),
    step_response = step_response(sdof_new(a[1], a[2]), a[3]),
    rectangular_pulse_response = rectangular_pulse_response(sdof_new(a[1], a[2]), a[3], a[4]),
    ramp_step_response = ramp_step_response(sdof_new(a[1], a[2]), a[3], a[4]),
    harmonic_response = harmonic_response(a[1], a[2]),
    resonance_peak = resonance_peak(a[1]),
    newmark = as.vector(t(newmark(sdof_new(a[1], a[2]), a[3], a[4], a[5], rn(8), c(a[6], a[7])))),
    central_difference = as.vector(t(central_difference(sdof_new(a[1], a[2]), a[3], rn(6), c(a[4], a[5])))),
    piecewise_exact = as.vector(t(piecewise_exact(sdof_new(a[1], a[2]), a[3], rn(6), c(a[4], a[5])))),
    piecewise_peak = piecewise_peak(sdof_new(a[1], a[2]), a[3], rn(4)),
    response_spectrum = as.vector(t(response_spectrum(rn(3), a[1], a[2], a[4]))),
    rayleigh_coefficients = rayleigh_coefficients(a[1], a[2], a[3], a[4]),
    rayleigh_ratio = rayleigh_ratio(a[1], a[2], a[3]),
    zeta_from_decay = zeta_from_decay(a[1], a[2], a[3]),
    zeta_from_half_power = zeta_from_half_power(a[1], a[2]),
    modes = {
      k <- a[1] + 0
      nn <- n(1) * n(1)
      r <- modes(a[2:(1 + nn)], a[(2 + nn):(1 + 2 * nn)], a[1])
      c(r$omega2, as.vector(r$phi))
    },
    participation = {
      nn <- n(1) * n(1)
      participation(a[2:(1 + nn)], a[(2 + nn):(1 + nn + n(1))], a[(2 + nn + n(1)):length(a)], a[1])
    },
    srss = srss(a),
    cqc_correlation = cqc_correlation(a[1], a[2]),
    cqc = cqc(a[3:(2 + n(2))], a[(3 + n(2)):length(a)], a[1]),
    stop("no replay for ", fn)
  )
}

kind_of <- function(e) c(InvalidInput = "invalid_input", Unstable = "unstable",
                         NotPositiveDefinite = "not_positive_definite", NotConverged = "not_converged")[[sub(":.*", "", e)]]

test_that("every row of the fixture cases replays through the C library", {
  fx <- load_fixtures()
  cases <- fx$cases
  cases <- cases[!(cases$case %in% c("short_out", "short_work")) & cases$function. != "" , , drop = FALSE]
  expect_gt(nrow(cases), 1000)
  eps <- .Machine$double.eps
  rows_ok <- 0L
  err_ok <- 0L
  for (i in seq_len(nrow(cases))) {
    r <- cases[i, ]
    fn <- if (r$function. == "sdof") paste("sdof", r$method) else r$function.
    a <- flist(r$args)
    rec <- if (r$record == "-") numeric(0) else fx$records[[r$record]]
    at <- paste(r$function., r$method, r$case, "index", r$index)
    if (r$error != "-") {
      e <- tryCatch(run_case(fn, a, rec), error = function(e) e)
      expect_true(inherits(e, "ricemath_dynamics_error"), info = at)
      if (inherits(e, "ricemath_dynamics_error")) expect_equal(e$kind, kind_of(r$error), info = at)
      err_ok <- err_ok + 1L
    } else {
      y <- run_case(fn, a, rec)
      idx <- as.integer(r$index) + 1L
      o <- fnum(r$o)
      bound <- fnum(r$k) * eps * fnum(r$scale)
      expect_true(idx <= length(y) && abs(unname(y[idx]) - o) <= bound, info = paste(at, "y =", y[idx], "o =", o))
      rows_ok <- rows_ok + 1L
    }
  }
  expect_gt(rows_ok, 1000)
  expect_gt(err_ok, 50)
})
