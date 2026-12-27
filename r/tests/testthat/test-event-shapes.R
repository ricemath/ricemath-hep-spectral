# Given the event shape fixtures, when R calls the C library, then each result agrees and bad input is rejected.
library(hepspectral)

fixture_file <- Sys.getenv("HEP_SPECTRAL_EVENT_FIXTURES", "../../../tests/fixtures/event_shapes.tsv")
rows <- readLines(fixture_file)
rows <- rows[!startsWith(rows, "#") & !startsWith(rows, "function\t")]
numbers <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
triples <- function(v) matrix(v, ncol = 3, byrow = TRUE)

test_that("event shape fixtures are reproduced", {
  expect_gt(length(rows), 10)
  for (row in rows) {
    f <- strsplit(row, "\t", fixed = TRUE)[[1]]
    if (nzchar(f[3])) {
      a <- strsplit(f[2], ";", fixed = TRUE)[[1]]
      m <- triples(numbers(a[1]))
      if (f[1] == "event_isotropy") {
        expect_error(event_isotropy(m, as.integer(a[2])), class = "hepspectral_error")
      } else if (f[1] == "thrust") {
        expect_error(thrust(m), class = "hepspectral_error")
      } else {
        expect_error(sphericity(m), class = "hepspectral_error")
        expect_error(linear_tensor(m), class = "hepspectral_error")
      }
      next
    }
    want <- numbers(f[4])
    tol <- 1024 * .Machine$double.eps * as.numeric(f[5])
    if (f[1] == "event_isotropy") {
      a <- strsplit(f[2], ";", fixed = TRUE)[[1]]
      got <- event_isotropy(triples(numbers(a[1])), as.integer(a[2]))
    } else if (f[1] == "thrust") {
      t <- thrust(triples(numbers(f[2])))
      got <- t[c(1, 5, 9)]
    } else {
      m <- triples(numbers(f[2]))
      s <- sphericity(m)
      l <- linear_tensor(m)
      got <- c(s[1:2], l[1:2], s[3:5], l[3:5])
    }
    expect_length(got, length(want))
    expect_true(all(abs(got - want) <= tol), info = f[1])
  }
})

test_that("uncertainty forms keep the value bits and bad input is rejected", {
  m <- triples(c(1, 2, 3, -1, 0.5, 2, 0.2, -1, 1))
  sd <- matrix(0.01, nrow = 3, ncol = 3)
  expect_identical(thrust_u(m, sd)$value, thrust(m))
  expect_length(sphericity_u(m, sd)$std_dev, 2)
  expect_length(linear_tensor_u(m, sd)$std_dev, 2)
  expect_equal(event_isotropy_work_len(3), 6)
  expect_error(thrust(matrix(numeric(0), ncol = 3)), class = "hepspectral_error")
  expect_error(event_isotropy(m, 0), class = "hepspectral_error")
})
