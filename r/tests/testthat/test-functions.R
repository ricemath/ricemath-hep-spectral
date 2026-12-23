# Given each function of the header (also the _u ones), when R calls it, then the result is as the C library gives it.
library(hepspectral)

x <- c(1, 2, 3, 2)
turns <- rep(c(1, 0, -1, 0), 8)

test_that("the value of the std_dev form has the same bits as the plain form", {
  pairs <- list(
    list(smear(x, 1, 0.5), smear(x, 1, 0.5, std_dev = 0.1)$value),
    list(smear_kernel(x, c(0.25, 0.5, 0.25)), smear_kernel_u(x, 0.1, c(0.25, 0.5, 0.25))$value),
    list(wiener_deconvolve(x, c(1, 0, 0, 0), rep(0.1, 4), rep(1, 4)),
         wiener_deconvolve_u(x, c(1, 0, 0, 0), rep(0.1, 4), rep(1, 4), 0.1)$value),
    list(jet_image_filter(x, c(2, 2), 1, c(1, 1)), jet_image_filter_u(x, 0.1, c(2, 2), 1, c(1, 1))$value),
    list(fox_wolfram(rbind(c(1, 0, 0), c(0, 1, 0))), fox_wolfram_u(rbind(c(1, 0, 0), c(0, 1, 0)), 0.1)$value),
    list(beam_tune(turns), beam_tune_u(turns, 0.01)$value),
    list(langaus_pdf(1, c(0, 1, 0.5)), langaus_pdf_u(1, c(0, 1, 0.5), 0.1)$value),
    list(langaus_cdf(1, c(0, 1, 0.5)), langaus_cdf_u(1, c(0, 1, 0.5), 0.1)$value),
    list(apply_filter(x, rep(1, 4), rep(0.25, 4)), apply_filter_u(x, rep(1, 4), rep(0.25, 4), 0.1)$value),
    list(compound_poisson(1, c(0, 1), n = 5), compound_poisson_u(1, c(0, 1), 0.1, 0.1, n = 5)$value)
  )
  for (p in pairs) expect_identical(p[[1]], p[[2]])
})

test_that("zero input errors give zero output errors", {
  expect_equal(smear_u(x, 0, 1, 0.5)$std_dev, rep(0, 4))
  expect_equal(fox_wolfram_u(rbind(c(1, 0, 0)), 0, moments = 2)$std_dev, c(0, 0))
  expect_equal(apply_filter_u(2, 1, 0.5, 0)$std_dev, c(amplitude = 0, time = 0))
  expect_equal(beam_tune_u(c(1, 0, -1, 0), 0)$std_dev, 0)
})

test_that("small cases have the documented results", {
  expect_equal(smear(1, 1, 0), 1)
  expect_equal(smear_kernel(1, 1), 1)
  expect_equal(smear_scratch_len(100, 0.25, 1), 4 * 256)
  expect_equal(smear_kernel_scratch_len(100, 5), 4 * 128)
  expect_gt(compound_poisson_scratch_len(10, 3), 0)
  expect_equal(unname(apply_filter(2, 1, 0.5)), c(2, 1))
  expect_equal(fox_wolfram(rbind(c(1, 0, 0)), moments = 2), c(1, 1))
  expect_equal(wiener_deconvolve(2, 1, 0, 1), 2)
  expect_equal(jet_image_filter(2, c(1, 1), 1, c(1, 1)), 2)
  expect_equal(distribution_at(function(t) complex(real = exp(-t)), 0)[["value"]], 0.5, tolerance = 1e-6)
  expect_gt(transverse_momentum(function(b) exp(-b * b / 2), 1, 0.01, 128)[["value"]], 0)
  expect_true(is.finite(langaus_mode(c(0, 1, 0.5))))
  expect_length(optimal_filter(c(1, 0), c(0, 1), c(1, 0, 0, 1)), 3)
  expect_equal(length(compound_poisson(1, c(0, 1), n = 3)), 3)
})

test_that("a std_dev with a non-zero value gives an error larger than zero", {
  expect_true(all(smear_u(x, 0.2, 1, 0.5)$std_dev > 0))
  expect_true(langaus_pdf_u(1, c(0, 1, 0.5), c(0.1, 0.1, 0.1))$std_dev > 0)
})
