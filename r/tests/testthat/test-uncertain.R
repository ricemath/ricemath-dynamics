# A small test class with the attributes and operators of an uncertain number; no network.
# Linear: a nominal value and noise terms by tag.
.U <- function(nominal, terms = list()) structure(list(nominal = nominal, terms = terms), class = "uncertain")
U <- function(nominal, sd, tag) .U(nominal, stats::setNames(list(sd), tag))
nominal <- function(x) x$nominal
std_dev <- function(x) sqrt(sum(unlist(x$terms)^2))
covariance <- function(x, y) {
  k <- intersect(names(x$terms), names(y$terms))
  sum(unlist(x$terms[k]) * unlist(y$terms[k]))
}
.coef <- function(x, k) if (is.null(x$terms[[k]])) 0 else x$terms[[k]]
.lin <- function(a, b, fb) {
  a <- if (inherits(a, "uncertain")) a else .U(a)
  b <- if (inherits(b, "uncertain")) b else .U(b)
  keys <- union(names(a$terms), names(b$terms))
  terms <- stats::setNames(lapply(keys, function(k) .coef(a, k) + fb * .coef(b, k)), keys)
  .U(a$nominal + fb * b$nominal, terms)
}
Ops.uncertain <- function(e1, e2) {
  switch(.Generic,
    "+" = .lin(e1, e2, 1),
    "-" = .lin(e1, e2, -1),
    "*" = if (inherits(e1, "uncertain")) {
      .U(e1$nominal * e2, lapply(e1$terms, function(t) t * e2))
    } else {
      .U(e2$nominal * e1, lapply(e2$terms, function(t) t * e1))
    },
    stop("unsupported"))
}

test_that("a plain call does not change and needs no uncertainty class", {
  expect_equal(unname(rayleigh_ratio(0.5, 0.002, 10)), 0.035)
  expect_true(unname(resonance_peak(0.05))[2L] > 0)
})

test_that("the value has the plain bits and the std_dev follows the gradient", {
  r <- rayleigh_ratio(U(0.5, 0.01, "a"), U(0.002, 1e-4, "b"), U(10, 0.1, "w"))
  expect_identical(nominal(r), rayleigh_ratio(0.5, 0.002, 10))
  g <- c(0.05, 5, -0.0015)
  expect_equal(std_dev(r), sqrt(sum((g * c(0.01, 1e-4, 0.1))^2)), tolerance = 1e-12)
})

test_that("one input used in two calls keeps the correlation", {
  z <- U(0.05, 0.01, "z")
  a <- resonance_peak(z)$amplification
  b <- resonance_peak(z)$amplification
  expect_equal(std_dev(a - b), 0, tolerance = 1e-12)
  expect_gt(std_dev(a - resonance_peak(U(0.05, 0.01, "z2"))$amplification), 0)
})

test_that("near_limit warns and names the input; a bad std_dev is an error", {
  w <- tryCatch(resonance_peak(U(0.01, 0.006, "z")), warning = function(w) w)
  expect_s3_class(w, "ricemath_dynamics_near_limit")
  expect_match(conditionMessage(w), "zeta")
  e <- tryCatch(rayleigh_ratio(U(0.5, NaN, "a"), 0.002, 10), error = function(e) e)
  expect_s3_class(e, "ricemath_dynamics_error")
  expect_match(conditionMessage(e), "a0")
})

test_that("a system with uncertain fields gives uncertain fields", {
  sys <- sdof_new(U(6, 0.01, "w"), U(0.05, 0.002, "z"))
  r <- step_response(sys, 0.3)
  expect_gt(std_dev(r$u), 0)
  expect_equal(length(attr(r, "unavailable")), 0L)
})
