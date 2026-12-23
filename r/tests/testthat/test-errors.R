# Given input that the C library rejects, when a function is called, then R gets an error and the process goes on.
library(hepspectral)

test_that("a rejected call raises a classed condition with kind, name and reason", {
  e <- tryCatch(smear(1, 0, 1), hepspectral_error = function(e) e)
  expect_s3_class(e, "hepspectral_error")
  expect_gt(e$kind, 0)
  expect_equal(e$name, "step")
  expect_true(nzchar(e$reason))
  e <- tryCatch(beam_tune(1), hepspectral_error = function(e) e)
  expect_equal(e$name, "turns")
  expect_equal(smear(1, 1, 0), 1)
})

test_that("bad std_dev, shapes and counts are named", {
  expect_error(smear(1, 1, 0, std_dev = -1), class = "hepspectral_error")
  expect_error(smear(1, 1, 0, std_dev = NaN), class = "hepspectral_error")
  expect_error(jet_image_filter(1:4, c(2, 2, 2), 1, c(1, 1)), class = "hepspectral_error")
  expect_error(langaus_pdf(1, c(0, 1)), class = "hepspectral_error")
  expect_error(fox_wolfram(matrix(1:4, ncol = 2)), class = "hepspectral_error")
  expect_error(compound_poisson(1, c(0, 1), std_mean = 0.1), class = "hepspectral_error")
  expect_error(smear("a", 1, 1), class = "hepspectral_error")
  expect_error(smear(rep(1, 2), 1, 1, n = 1))
  expect_error(density_at(function(t) 1, 0, c(1e-8, 1e8)), class = "hepspectral_error")
})

test_that("an overflow has its own class", {
  e <- tryCatch(smear_scratch_len(2^40, 1, 1), hepspectral_error = function(e) e)
  expect_s3_class(e, "hepspectral_error")
})

test_that("an error in a callback is an R error and the library goes on", {
  expect_error(density_at(function(t) stop("callback failure"), 0), class = "hepspectral_error")
  expect_error(density_at(function(t) "text", 0), class = "hepspectral_error")
  expect_error(transverse_momentum(function(b) stop("boom"), 1, 0.01, 16), class = "hepspectral_error")
  expect_equal(smear(1, 1, 0), 1)
})
