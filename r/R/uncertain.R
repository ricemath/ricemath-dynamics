# Numbers with an uncertainty, under the same function names.
#
# An argument of the S3 class "uncertain" is accepted in place of a number. The package does not
# import an uncertainty package; it knows only the class name and the accessors nominal() and
# std_dev() (found from the calling environment), and it uses the operators of the class. An optional
# covariance(x, y) function, when it exists, gives the correlation of two inputs.
# A plain call takes the plain function and does not change.

.unc_spec <- list(
  sdof_new = list(c("omega", "zeta"), c("omega", "zeta")),
  sdof_from_period = list(c("period", "zeta"), c("omega", "zeta")),
  sdof_from_mass_stiffness = list(c("m", "k", "c"), c("omega", "zeta")),
  sdof_period = list("sys", NULL),
  sdof_damped_omega = list("sys", NULL),
  free_response = list(c("sys", "u0", "v0", "t"), c("u", "v", "a")),
  step_response = list(c("sys", "t"), c("u", "v")),
  rectangular_pulse_response = list(c("sys", "td", "t"), c("u", "v")),
  ramp_step_response = list(c("sys", "tr", "t"), c("u", "v")),
  half_sine_pulse_response = list(c("sys", "td", "t"), c("u", "v")),
  triangular_pulse_response = list(c("sys", "td", "t"), c("u", "v")),
  harmonic_response = list(c("zeta", "r"), c("rd", "phase", "rv", "ra", "tr")),
  resonance_peak = list("zeta", c("ratio", "amplification")),
  rayleigh_coefficients = list(c("omega_i", "omega_j", "zeta_i", "zeta_j"), c("a0", "a1")),
  rayleigh_ratio = list(c("a0", "a1", "omega"), NULL),
  zeta_from_half_power = list(c("f1", "f2"), NULL),
  cqc_correlation = list(c("beta", "zeta"), NULL),
  zeta_from_decay = list(c("u_first", "u_last"), NULL)
)

.is_u <- function(x) inherits(x, c("uncertain", "ricemath_sdof_u"))
.any_u <- function(args) {
  for (x in args) if (.is_u(x)) return(TRUE)
  FALSE
}
.accessor <- function(name, env) {
  f <- get0(name, envir = env, mode = "function", inherits = TRUE)
  if (is.null(f)) stop(sprintf("an object of class 'uncertain' needs the function %s()", name), call. = FALSE)
  f
}

.u_inputs <- function(names, args) {
  out <- list()
  for (n in names) {
    x <- args[[n]]
    if (n == "sys") {
      if (is.list(x)) {
        out <- c(out, list(x$omega, x$zeta))
      } else {
        out <- c(out, list(x[["omega"]], x[["zeta"]]))
      }
    } else {
      out <- c(out, list(x))
    }
  }
  out
}

.u_corr <- function(xs, s, env) {
  covariance <- get0("covariance", envir = env, mode = "function", inherits = TRUE)
  n <- length(xs)
  if (is.null(covariance) || n < 2L) return(NULL)
  m <- diag(n)
  for (i in seq_len(n - 1L)) for (j in (i + 1L):n) {
    if (s[i] > 0 && s[j] > 0 && .is_u(xs[[i]]) && .is_u(xs[[j]])) {
      m[i, j] <- m[j, i] <- as.double(covariance(xs[[i]], xs[[j]])) / (s[i] * s[j])
    }
  }
  if (all(m == diag(n))) NULL else m
}

# The operators of the caller's class are found from the calling environment, as the class may be
# defined there and not in a package: the sum is evaluated with that environment as its parent.
.lin_term <- function(res, g, x, v, env) {
  eval(quote(res + g * (x - v)), list(res = res, g = g, x = x, v = v), env)
}

.u_call <- function(name, args, env) {
  spec <- .unc_spec[[name]]
  flat <- if (identical(spec[[1L]], "sys")) c("omega", "zeta") else unlist(lapply(spec[[1L]], function(n) {
    if (n == "sys") c("omega", "zeta") else n
  }))
  xs <- .u_inputs(spec[[1L]], args)
  nominal <- .accessor("nominal", env)
  std_dev <- .accessor("std_dev", env)
  val <- vapply(xs, function(x) if (.is_u(x)) as.double(nominal(x)) else as.double(x), 0)
  sd <- vapply(xs, function(x) if (.is_u(x)) as.double(std_dev(x)) else 0, 0)
  r <- .check(.Call(C_propagate, name, val, sd, .u_corr(xs, sd, env), if (is.null(args$cycles)) 1 else .num(args$cycles)),
              call = NULL)
  nout <- length(r$value)
  grad <- matrix(r$grad, nrow = nout, ncol = length(xs), byrow = TRUE)
  fields <- if (is.null(spec[[2L]])) name else spec[[2L]]
  out <- vector("list", nout)
  unavailable <- list()
  warned <- character()
  for (k in seq_len(nout)) {
    kind <- bitwAnd(r$note[k], 255L)
    if (kind == 2L) {
      out[[k]] <- NA_real_
      unavailable[[fields[k]]] <- "no correct std_dev here (a jump); see the notes of the library"
      next
    }
    if (kind == 1L) warned <- union(warned, flat[bitwShiftR(r$note[k], 8L)])
    res <- r$value[k]
    for (i in seq_along(xs)) if (.is_u(xs[[i]])) res <- .lin_term(res, grad[k, i], xs[[i]], val[i], env)
    out[[k]] <- res
  }
  for (w in warned) {
    warning(structure(class = c("ricemath_dynamics_near_limit", "warning", "condition"),
                      list(message = sprintf("%s: %s is near a limit (within 2 std_dev); the result is valid", name, w),
                           call = NULL, input = w)))
  }
  if (is.null(spec[[2L]]) ) return(out[[1L]])
  names(out) <- fields
  structure(out, unavailable = unavailable,
            class = if (name %in% c("sdof_new", "sdof_from_period", "sdof_from_mass_stiffness")) {
              c("ricemath_sdof_u", "ricemath_uncertain_result")
            } else {
              "ricemath_uncertain_result"
            })
}

#' @export
print.ricemath_uncertain_result <- function(x, ...) {
  u <- attr(x, "unavailable")
  for (n in names(x)) {
    cat(n, ":\n", sep = "")
    print(x[[n]])
    if (!is.null(u[[n]])) cat("  unavailable: ", u[[n]], "\n", sep = "")
  }
  invisible(x)
}

.unc_dispatch <- function(name, plain, fmls, env, caller) {
  a <- mget(fmls, env)
  if (.any_u(a)) .u_call(name, a, caller) else do.call(plain, a)
}
.make_unc <- function(name, plain) {
  fmls <- names(formals(plain))
  f <- function() NULL
  formals(f) <- formals(plain)
  body(f) <- substitute(
    .unc_dispatch(NAME, PLAIN, FMLS, environment(), parent.frame()),
    list(FMLS = fmls, NAME = name, PLAIN = plain))
  environment(f) <- environment(plain)
  f
}
for (.n in names(.unc_spec)) assign(.n, .make_unc(.n, get(.n)), envir = environment())
rm(.n)
