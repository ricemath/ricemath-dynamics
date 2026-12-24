# The 16 functions added after the first R release, replayed against the reference files of tests/data/
# (read in place) at the bound of the Rust tests: |y - o| <= k * eps * scale. Rows with an expected
# error must raise an R error. One call is made for each distinct (function, case, args) and its
# result is reused for every index row.

nf_fixture_dir <- function() {
  env <- Sys.getenv("RICEMATH_FIXTURES")
  if (nzchar(env)) return(env)
  d <- normalizePath(getwd())
  for (i in 1:6) {
    cand <- file.path(d, "tests", "fixtures")
    if (file.exists(file.path(cand, "records.tsv"))) return(cand)
    d <- dirname(d)
  }
  ""
}
data_dir <- function() file.path(dirname(nf_fixture_dir()), "data")
num1 <- function(s) {
  s <- tolower(trimws(s))
  if (s == "nan") NaN else if (s == "inf") Inf else if (s == "-inf") -Inf else as.numeric(s)
}
nums <- function(s) {
  if (is.na(s) || s == "-" || s == "") return(numeric(0))
  vapply(strsplit(s, ",", fixed = TRUE)[[1]], num1, numeric(1), USE.NAMES = FALSE)
}
read_rows <- function(name, cols = 11L) {
  dir <- data_dir()
  skip_if(!file.exists(file.path(dir, name)), "reference data not found")
  lines <- readLines(file.path(dir, name))
  lines <- lines[!startsWith(lines, "#")][-1L]
  rows <- strsplit(lines, "\t", fixed = TRUE)
  if (cols == 10L) rows <- lapply(rows, function(f) c(f[1L], "-", f[-1L]))
  rows
}
records <- function() {
  lines <- readLines(file.path(nf_fixture_dir(), "records.tsv"))
  lines <- lines[!startsWith(lines, "#")]
  f <- strsplit(lines, "\t", fixed = TRUE)
  stats::setNames(lapply(f, function(x) nums(x[2L])), vapply(f, `[`, "", 1L))
}

# Replays rows (11 columns: function method case args record index error o scale k x). `call` gives the
# numeric vector of one row, or raises. Cases "short_*" are not replayed as errors: the R functions take
# no buffer and check the length of each argument themselves (see the invalid-input test below).
replay_rows <- function(rows, call, skip_err = character(0)) {
  eps <- .Machine$double.eps
  cache <- new.env()
  ok <- 0L
  bad <- 0L
  for (f in rows) {
    key <- paste(f[1L], f[3L], f[4L], f[5L])
    if (f[7L] != "-") {
      name <- sub("^[A-Za-z]+:", "", f[7L])
      if (name %in% skip_err || startsWith(f[3L], "short_")) next
      expect_error(call(f), info = paste(f[1L], f[3L], f[7L]))
      bad <- bad + 1L
      next
    }
    y <- cache[[key]]
    if (is.null(y)) {
      y <- call(f)
      cache[[key]] <- y
    }
    idx <- as.integer(f[6L]) + 1L
    o <- num1(f[8L])
    bound <- num1(f[10L]) * eps * num1(f[9L])
    expect_true(idx <= length(y) && abs(unname(y[idx]) - o) <= bound,
                info = paste(f[1L], f[3L], "index", f[6L], "y =", y[idx], "o =", o))
    ok <- ok + 1L
  }
  c(ok = ok, errors = bad)
}

test_that("half_sine and triangular pulse responses replay tests/data/pulse_shapes.tsv", {
  rows <- read_rows("pulse_shapes.tsv", 10L)
  eps <- .Machine$double.eps
  n <- 0L
  for (f in rows) {
    a <- nums(f[5L])
    fn <- get(f[1L])
    if (f[6L] != "-") {
      expect_error(fn(sdof_new(a[1], a[2]), a[3], a[4]), class = "ricemath_dynamics_error")
      next
    }
    y <- unname(fn(sdof_new(a[1], a[2]), a[3], a[4]))
    bound <- num1(f[10L]) * eps * num1(f[9L])
    expect_lte(abs(y[1L] - num1(f[7L])), bound)
    expect_lte(abs(y[2L] - num1(f[8L])), bound)
    n <- n + 1L
  }
  expect_gt(n, 20L)
})

test_that("damping matrices replay tests/data/damping_matrix.tsv", {
  rows <- read_rows("damping_matrix.tsv")
  r <- replay_rows(rows, function(f) {
    n <- as.integer(f[3L])
    a <- lapply(strsplit(f[4L], ";", fixed = TRUE)[[1L]], nums)
    switch(f[1L],
      rayleigh_damping_matrix = as.vector(rayleigh_damping_matrix(a[[1L]][1L], a[[1L]][2L], a[[2L]], a[[3L]], n)),
      modal_damping_matrix = as.vector(modal_damping_matrix(a[[2L]], a[[4L]], a[[5L]], a[[6L]], n)),
      modal_damping_ratios = modal_damping_ratios(a[[7L]], a[[4L]], a[[5L]], n))
  })
  expect_gt(r[["ok"]], 10L)
})

test_that("modal_force_frf and modal_ground_frf replay tests/data/modal_frf.tsv", {
  rows <- read_rows("modal_frf.tsv")
  r <- replay_rows(rows, function(f) {
    a <- nums(f[4L])
    n <- as.integer(a[1L])
    m <- max(n, 1L)
    e <- a[3L + seq_len(m)]
    phi <- a[3L + m + seq_len(m * m)]
    gamma <- a[3L + m + m * m + seq_len(m)]
    force <- a[3L + 2L * m + m * m + seq_len(m)]
    z <- if (f[1L] == "modal_force_frf") modal_force_frf(e, phi, a[2L], force, a[3L], n) else
      modal_ground_frf(e, phi, gamma, a[2L], a[3L], n)
    as.vector(rbind(Re(z), Im(z)))
  })
  expect_gt(r[["ok"]], 5L)
})

test_that("modal_time_history replays tests/data/modal_history.tsv", {
  rows <- read_rows("modal_history.tsv")
  rec <- records()
  r <- replay_rows(rows, function(f) {
    a <- nums(f[4L])
    m <- (1:15)[(1:15) * ((1:15) + 2) == length(a) - 5L]
    v <- a[-(1:5)]
    ag <- rec[[f[5L]]][seq_len(a[5L])]
    if (f[3L] == "nan_ag") ag[2L] <- NaN
    modal_time_history(v[seq_len(m)], v[m + seq_len(m * m)], v[m + m * m + seq_len(m)], a[3L],
                       ag, a[4L], a[2L], a[1L])
  })
  expect_gt(r[["ok"]], 20L)
})

test_that("newmark_bilinear replays tests/data/elastoplastic.tsv", {
  rows <- read_rows("elastoplastic.tsv")
  rows <- Filter(function(f) f[1L] == "newmark_bilinear", rows)
  r <- replay_rows(rows, function(f) {
    a <- nums(f[4L])
    as.vector(t(newmark_bilinear(sdof_new(a[1L], a[2L]), a[3L], a[4L], a[5L], a[-(1:5)])))
  })
  expect_gt(r[["ok"]], 100L)
})

test_that("newmark_mdof replays tests/data/newmark_mdof.tsv", {
  rows <- read_rows("newmark_mdof.tsv")
  r <- replay_rows(rows, function(f) {
    a <- nums(f[4L])
    n <- a[1L]
    parts <- split(a[-(1:10)], rep(1:6, a[5:10]))
    h <- newmark_mdof(parts[[1L]], parts[[2L]], parts[[3L]], a[2L], parts[[6L]], parts[[4L]], parts[[5L]], n)
    # the library order: per sample, u (n values), v (n values), a (n values)
    as.vector(t(cbind(h$u, h$v, h$a)))
  })
  expect_gt(r[["ok"]], 20L)
})

test_that("energy_history and input_energy_spectrum replay tests/data/energy.tsv", {
  rows <- read_rows("energy.tsv", 10L)
  rec <- records()
  r <- replay_rows(rows, function(f) {
    a <- nums(f[4L])
    ag <- rec[[f[5L]]][seq_len(if (f[1L] == "energy_history") a[4L] else a[3L])]
    if (f[3L] == "nan_ag") ag[2L] <- NaN
    if (f[1L] == "energy_history") {
      as.vector(t(energy_history(sdof_new(a[1L], a[2L]), a[3L], ag)))
    } else {
      as.vector(t(input_energy_spectrum(ag, a[2L], a[1L], a[-(1:3)])))
    }
  })
  expect_gt(r[["ok"]], 50L)
})

test_that("ductility functions replay tests/data/ductility.tsv", {
  rows <- read_rows("ductility.tsv")
  r <- replay_rows(rows, function(f) {
    a <- nums(f[4L])
    ag <- a[6:(length(a) - 1L)]
    switch(f[1L],
      constant_ductility_spectrum = as.vector(t(constant_ductility_spectrum(ag, a[5L], a[2L], a[3L], a[4L], a[1L]))),
      ductility_demand = ductility_demand(sdof_new(a[1L], a[2L]), a[length(a)], a[4L], a[5L], ag),
      yield_strength_for_ductility = yield_strength_for_ductility(sdof_new(a[1L], a[2L]), a[3L], a[4L], a[5L], ag))
  })
  expect_gt(r[["ok"]], 200L)
})

test_that("response_spectrum_total keeps the relation of the undamped total acceleration", {
  # Same property as tests/spectrum_total.rs: for zeta = 0 the total acceleration is the pseudo acceleration.
  ag <- c(0, 0.5, -0.25, 0.75, 0)
  tot <- response_spectrum_total(ag, 0.01, 0, 0.5)
  rs <- response_spectrum(ag, 0.01, 0, 0.5)
  expect_equal(unname(tot[1L, "sa_total"]), unname(rs[1L, "sa"]), tolerance = 1e-12)
  expect_equal(unname(tot[1L, "sd"]), unname(rs[1L, "sd"]), tolerance = 1e-12)
})

test_that("each new function raises an R error for an invalid input", {
  sys <- sdof_new(3, 0.05)
  bad <- function(expr) expect_error(expr, class = "ricemath_dynamics_error")
  bad(half_sine_pulse_response(sys, -1, 0.1))
  bad(triangular_pulse_response(sys, 0, 0.1))
  bad(rayleigh_damping_matrix(0.1, 0.01, matrix(NaN, 1, 1), matrix(1, 1, 1)))
  bad(modal_damping_matrix(matrix(1, 1, 1), matrix(1, 1, 1), -1, 0.02))
  bad(modal_damping_ratios(matrix(1, 1, 1), matrix(1, 1, 1), -1))
  bad(modal_force_frf(4, matrix(1, 1, 1), -0.1, 1, 1))
  bad(modal_ground_frf(4, matrix(1, 1, 1), 1, -0.1, 1))
  bad(modal_time_history(4, matrix(1, 1, 1), 1, 0.02, c(0, 1), -0.01, 0))
  bad(newmark_mdof(matrix(1, 1, 1), matrix(0, 1, 1), matrix(1, 1, 1), -0.01, c(0, 1), 0, 0))
  bad(newmark_bilinear(sys, -1, 0, 0.01, c(0, 1)))
  bad(energy_history(sys, -0.01, c(0, 1)))
  bad(input_energy_spectrum(c(0, 1), 0.01, 0.05, -1))
  bad(response_spectrum_total(c(0, 1), 0.01, 0.05, -1))
  bad(ductility_demand(sys, -1, 0, 0.01, c(0, 1)))
  bad(yield_strength_for_ductility(sys, 0.5, 0, 0.01, c(0, 1)))
  bad(constant_ductility_spectrum(c(0, 1), 0.01, 0.05, 0.5, 0, 1))
})
