# Given the generated fixtures of the repository, when R calls the C library, then each result agrees.
library(hepspectral)

fixture_file <- Sys.getenv("HEP_SPECTRAL_FIXTURES", "../../../tests/fixtures/values.tsv")
rows <- readLines(fixture_file)
rows <- rows[!startsWith(rows, "#") & !startsWith(rows, "function\t")]
numbers <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])

phi_for <- function(law) {
  switch(law,
    normal = function(t) complex(real = exp(-t * t / 2)),
    cauchy = function(t) complex(real = exp(-t)),
    laplace = function(t) complex(real = 1 / (1 + t * t)),
    function(t) complex(
      real = (1 - 3 * t * t) / (1 + t * t)^3,
      imaginary = (3 * t - t^3) / (1 + t * t)^3
    )
  )
}

evaluate <- function(name, a, want, scale) {
  tol <- 512 * .Machine$double.eps * scale
  if (name == "fox_wolfram") {
    got <- fox_wolfram(matrix(numbers(a[1]), ncol = 3, byrow = TRUE), moments = length(want))
  } else if (name == "smear") {
    got <- smear(numbers(a[3]), as.numeric(a[1]), as.numeric(a[2]))
  } else if (name == "langaus") {
    p <- c(0, 1, as.numeric(a[2]))
    got <- c(langaus_pdf(as.numeric(a[1]), p), langaus_cdf(as.numeric(a[1]), p))
  } else if (name == "compound_poisson") {
    got <- compound_poisson(as.numeric(a[1]), numbers(a[2]), n = length(want))
    other <- compound_poisson_panjer(as.numeric(a[1]), numbers(a[2]), n = length(want))
    expect_true(all(abs(other - want) <= tol))
  } else if (name == "wiener_deconvolve") {
    got <- do.call(wiener_deconvolve, lapply(a, numbers))
  } else if (name == "jet_image_filter") {
    got <- jet_image_filter(numbers(a[3]), c(as.integer(a[1]), as.integer(a[2])), numbers(a[6]),
                            c(as.integer(a[4]), as.integer(a[5])))
  } else if (name == "optimal_filter") {
    r <- do.call(optimal_filter, lapply(a, numbers))
    expect_true(all(r$variances > 0))
    got <- c(r$amplitude_weights, r$time_weights)
  } else if (name == "beam_tune") {
    turns <- cos(2 * pi * (want[1] * (seq_len(as.integer(a[1])) - 1) + as.numeric(a[2])))
    got <- beam_tune(turns)
    tol <- 1e-6 * scale
  } else if (name == "transverse_momentum") {
    f <- if (a[1] == "gauss") function(b) exp(-b * b / 2) else function(b) 1 / ((1 + b * b) * sqrt(1 + b * b))
    got <- unname(transverse_momentum(f, as.numeric(a[2]), 0.001, 4096)["value"])
    tol <- 1e-10 * scale
  } else if (name == "characteristic_inversion") {
    tol <- if (a[1] %in% c("normal", "cauchy")) 1e-10 else 1e-7
    lim <- c(tol, 1e8, 200000)
    phi <- phi_for(a[1])
    got <- c(density_at(phi, as.numeric(a[2]), lim)[["value"]],
             distribution_at(phi, as.numeric(a[2]), lim)[["value"]])
    tol <- tol * scale
  } else {
    stop("unhandled fixture ", name)
  }
  list(got = unname(got), tol = tol)
}

test_that("every fixture row is reproduced", {
  expect_gt(length(rows), 50)
  for (row in rows) {
    f <- strsplit(row, "\t", fixed = TRUE)[[1]]
    if (nzchar(f[3])) {
      # A row with an error kind must be rejected.
      expect_error(evaluate(f[1], strsplit(f[2], ";", fixed = TRUE)[[1]], numeric(4), 1),
                   class = "hepspectral_error", info = f[1])
      next
    }
    want <- numbers(f[4])
    res <- evaluate(f[1], strsplit(f[2], ";", fixed = TRUE)[[1]], want, as.numeric(f[5]))
    expect_length(res$got, length(want))
    expect_true(all(abs(res$got - want) <= res$tol), info = paste(f[1], substr(f[2], 1, 40)))
  }
})
