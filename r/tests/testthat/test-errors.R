# Input that the C library rejects gives an R error. The process goes on.

test_that("a rejected number gives an error of class ricemath_dynamics_error", {
  e <- tryCatch(sdof_new(-1, 0.05), error = function(e) e)
  expect_s3_class(e, "ricemath_dynamics_error")
  expect_equal(e$kind, "invalid_input")
  expect_match(conditionMessage(e), "invalid_input")
  expect_error(free_response(sdof_new(6, 0.05), NaN, 0, 1), class = "ricemath_dynamics_error")
  expect_error(newmark(sdof_new(6, 0.05), 0.5, 0.25, 0, c(1, 2, 3)), class = "ricemath_dynamics_error")
})

test_that("empty, missing and odd input does not stop the process", {
  sys <- sdof_new(6, 0.05)
  expect_error(newmark(sys, 0.5, 0.25, 0.01, numeric(0)), class = "ricemath_dynamics_error")
  expect_error(srss(numeric(0)), class = "ricemath_dynamics_error")
  expect_error(cqc(c(1, 2), c(3), 0.05), class = "ricemath_dynamics_error")
  expect_error(modes(numeric(0), numeric(0), 0), class = "ricemath_dynamics_error")
  expect_error(response_spectrum(c(0, 1), 0.01, 0.05, numeric(0)), class = "ricemath_dynamics_error")
  expect_error(zeta_from_decay(1, 0.5, -1))
  expect_error(zeta_from_decay(1, 0.5, 1.5))
  expect_error(free_response("x", 0, 0, 1))
  expect_error(free_response(sys, c(1, 2), 0, 1))
  expect_error(modes_work_len(NA))
})

test_that("a good call still works after errors", {
  expect_equal(unname(unclass(sdof_new(2, 0))), c(2, 0))
  expect_true(is.character(library_version()))
})
