# R interface of the f64 C library. Each function copies its inputs, calls C and returns R values.

.limit <- 2^26

.fail <- function(kind, name, reason, call = NULL) {
  classes <- c("hepspectral_error", if (kind == 3L) "hepspectral_overflow_error", "error", "condition")
  stop(structure(
    class = classes,
    list(message = paste0(name, ": ", reason), call = call, kind = kind, name = name, reason = reason)
  ))
}

# A C wrapper returns list(kind, name, reason) when the library rejects the call.
.check <- function(res) {
  if (is.list(res) && identical(names(res), c("kind", "name", "reason"))) {
    if (res$kind == -1L) {
      res$reason <- paste0(res$reason, ": ", trimws(geterrmessage()))
    }
    if (res$kind < 0L) res$kind <- 1L
    .fail(res$kind, res$name, res$reason)
  }
  res
}

.vec <- function(x, name) {
  if (!is.numeric(x) && !is.logical(x)) .fail(1L, name, "must be a numeric vector")
  if (length(x) > .limit) .fail(3L, name, "has too many elements")
  as.double(x)
}

.sd <- function(x) {
  v <- .vec(x, "std_dev")
  if (length(v) == 0L || any(!is.finite(v) | v < 0)) {
    .fail(1L, "std_dev", "must be finite and not negative, and not empty")
  }
  v
}

.num <- function(x, name) {
  if (!is.numeric(x) || length(x) != 1L) .fail(1L, name, "must be one number")
  as.double(x)
}

.count <- function(x, name) {
  v <- .num(x, name)
  if (is.na(v) || v < 0 || v != floor(v) || v > .limit) {
    .fail(1L, name, "must be a whole number that is not negative")
  }
  v
}

.shape <- function(x, name) {
  if (length(x) != 2L) .fail(2L, name, "must have two dimensions")
  c(.count(x[[1]], name), .count(x[[2]], name))
}

.triples <- function(x, name, deviation = FALSE) {
  if (is.numeric(x) && length(x) == 1L && deviation) x <- c(x, x, x)
  if (is.numeric(x) && is.null(dim(x))) x <- matrix(x, nrow = 1L)
  if (!is.numeric(x) || length(dim(x)) != 2L || ncol(x) != 3L) {
    .fail(2L, name, "each vector must have three components")
  }
  if (nrow(x) * 3 > .limit) .fail(3L, name, "has too many elements")
  v <- as.double(as.vector(t(x)))
  if (deviation && (length(v) == 0L || any(!is.finite(v) | v < 0))) {
    .fail(1L, name, "must be finite and not negative, and not empty")
  }
  v
}

.wrap <- function(res) list(value = res[[1]], std_dev = res[[2]])

smear_scratch_len <- function(n, step, resolution) {
  .check(.Call(C_hs_smear_scratch_len, .count(n, "n"), .num(step, "step"), .num(resolution, "resolution")))
}

smear_kernel_scratch_len <- function(n, kernel_len) {
  .check(.Call(C_hs_smear_kernel_scratch_len, .count(n, "n"), .count(kernel_len, "kernel_len")))
}

compound_poisson_scratch_len <- function(n, single_len) {
  .check(.Call(C_hs_cp_scratch_len, .count(n, "n"), .count(single_len, "single_len")))
}

smear <- function(density, step, resolution, std_dev = NULL) {
  d <- .vec(density, "density")
  step <- .num(step, "step")
  resolution <- .num(resolution, "resolution")
  scr <- smear_scratch_len(length(d), step, resolution)
  if (is.null(std_dev)) return(.check(.Call(C_hs_smear, d, step, resolution, scr)))
  .wrap(.check(.Call(C_hs_smear_u, d, .sd(std_dev), step, resolution, scr)))
}

smear_u <- function(density, std_dev, step, resolution) smear(density, step, resolution, std_dev)

smear_kernel <- function(density, kernel, std_dev = NULL) {
  d <- .vec(density, "density")
  k <- .vec(kernel, "kernel")
  scr <- smear_kernel_scratch_len(length(d), length(k))
  if (is.null(std_dev)) return(.check(.Call(C_hs_smear_kernel, d, k, scr)))
  .wrap(.check(.Call(C_hs_smear_kernel_u, d, .sd(std_dev), k, scr)))
}

smear_kernel_u <- function(density, std_dev, kernel) smear_kernel(density, kernel, std_dev)

.langaus <- function(which, x, parameters, std_dev) {
  p <- .vec(parameters, "parameters")
  if (is.null(std_dev)) return(.check(.Call(C_hs_langaus, which, .num(x, "x"), p, NULL)))
  s <- .vec(std_dev, "std_dev")
  if (length(s) == 1L) s <- rep(s, 3L)
  if (length(s) == 0L || any(!is.finite(s) | s < 0)) {
    .fail(1L, "std_dev", "must be finite and not negative, and not empty")
  }
  .wrap(.check(.Call(C_hs_langaus, which, .num(x, "x"), p, s)))
}

langaus_pdf <- function(x, parameters, std_dev = NULL) .langaus(0L, x, parameters, std_dev)
langaus_cdf <- function(x, parameters, std_dev = NULL) .langaus(1L, x, parameters, std_dev)
langaus_pdf_u <- function(x, parameters, std_dev) langaus_pdf(x, parameters, std_dev)
langaus_cdf_u <- function(x, parameters, std_dev) langaus_cdf(x, parameters, std_dev)
langaus_mode <- function(parameters) .check(.Call(C_hs_langaus_mode, .vec(parameters, "parameters")))

fox_wolfram <- function(momenta, moments = 7L, std_dev = NULL) {
  m <- .triples(momenta, "momenta")
  n <- .count(moments, "moments")
  if (is.null(std_dev)) return(.check(.Call(C_hs_fox_wolfram, m, n)))
  .wrap(.check(.Call(C_hs_fox_wolfram_u, m, .triples(std_dev, "std_dev", TRUE), n)))
}

fox_wolfram_u <- function(momenta, std_dev, moments = 7L) fox_wolfram(momenta, moments, std_dev)

jet_image_filter <- function(image, shape, kernel, kernel_shape, std_dev = NULL) {
  im <- .vec(image, "image")
  sh <- .shape(shape, "shape")
  k <- .vec(kernel, "kernel")
  ks <- .shape(kernel_shape, "kernel_shape")
  if (is.null(std_dev)) return(.check(.Call(C_hs_jet, im, sh, k, ks)))
  .wrap(.check(.Call(C_hs_jet_u, im, .sd(std_dev), sh, k, ks)))
}

jet_image_filter_u <- function(image, std_dev, shape, kernel, kernel_shape) {
  jet_image_filter(image, shape, kernel, kernel_shape, std_dev)
}

compound_poisson <- function(mean, single, n = 40L, std_dev = NULL, std_mean = 0) {
  mean <- .num(mean, "mean")
  s <- .vec(single, "single")
  n <- .count(n, "n")
  if (is.null(std_dev)) {
    if (!identical(as.double(std_mean), 0)) .fail(1L, "std_dev", "provide std_dev when std_mean is nonzero")
    scr <- compound_poisson_scratch_len(n, length(s))
    return(.check(.Call(C_hs_cp, mean, s, n, scr)))
  }
  sm <- .num(std_mean, "std_mean")
  if (!is.finite(sm) || sm < 0) .fail(1L, "std_mean", "must be finite and not negative")
  scr <- compound_poisson_scratch_len(n, length(s))
  .wrap(.check(.Call(C_hs_cp_u, mean, s, sm, .sd(std_dev), n, scr)))
}

compound_poisson_panjer <- function(mean, single, n = 40L) {
  .check(.Call(C_hs_cp_panjer, .num(mean, "mean"), .vec(single, "single"), .count(n, "n")))
}

compound_poisson_u <- function(mean, single, std_mean, std_single, n = 40L) {
  compound_poisson(mean, single, n, std_single, std_mean)
}

wiener_deconvolve <- function(data, response, noise_power, signal_power, std_dev = NULL) {
  d <- .vec(data, "data")
  r <- .vec(response, "response")
  np <- .vec(noise_power, "noise_power")
  sp <- .vec(signal_power, "signal_power")
  if (is.null(std_dev)) return(.check(.Call(C_hs_wiener, d, r, np, sp)))
  .wrap(.check(.Call(C_hs_wiener_u, d, r, np, sp, .sd(std_dev))))
}

wiener_deconvolve_u <- function(data, response, noise_power, signal_power, std_dev) {
  wiener_deconvolve(data, response, noise_power, signal_power, std_dev)
}

optimal_filter <- function(pulse, slope, covariance) {
  r <- .check(.Call(C_hs_optimal_filter, .vec(pulse, "pulse"), .vec(slope, "slope"),
                    .vec(covariance, "covariance")))
  names(r) <- c("amplitude_weights", "time_weights", "variances")
  names(r$variances) <- c("amplitude", "time")
  r
}

apply_filter <- function(samples, amplitude_weights, time_weights, std_dev = NULL) {
  s <- .vec(samples, "samples")
  aw <- .vec(amplitude_weights, "amplitude_weights")
  tw <- .vec(time_weights, "time_weights")
  if (is.null(std_dev)) {
    r <- .check(.Call(C_hs_apply_filter, s, aw, tw))
    return(c(amplitude = r[[1]], time = r[[2]]))
  }
  r <- .check(.Call(C_hs_apply_filter_u, s, aw, tw, .sd(std_dev)))
  names(r[[1]]) <- names(r[[2]]) <- c("amplitude", "time")
  .wrap(r)
}

apply_filter_u <- function(samples, amplitude_weights, time_weights, std_dev) {
  apply_filter(samples, amplitude_weights, time_weights, std_dev)
}

beam_tune <- function(turns, std_dev = NULL) {
  t <- .vec(turns, "turns")
  if (is.null(std_dev)) return(.check(.Call(C_hs_beam_tune, t)))
  .wrap(.check(.Call(C_hs_beam_tune_u, t, .sd(std_dev))))
}

beam_tune_u <- function(turns, std_dev) beam_tune(turns, std_dev)

.limits <- function(limits) {
  if (length(limits) != 3L) .fail(2L, "limits", "needs tolerance, t_max and max_panels")
  l <- .vec(limits, "limits")
  if (!is.finite(l[3]) || l[3] != floor(l[3])) .fail(1L, "limits", "max_panels must be an integer")
  l
}

.inversion <- function(which, phi, x, limits) {
  if (!is.function(phi)) .fail(1L, "phi", "must be a function")
  r <- .check(.Call(C_hs_inversion, which, phi, environment(), .num(x, "x"), .limits(limits)))
  c(value = r[[1]], error = r[[2]])
}

density_at <- function(phi, x, limits = c(1e-8, 1e8, 200000)) .inversion(0L, phi, x, limits)
distribution_at <- function(phi, x, limits = c(1e-8, 1e8, 200000)) .inversion(1L, phi, x, limits)

transverse_momentum <- function(f, q, step, terms) {
  if (!is.function(f)) .fail(1L, "f", "must be a function")
  r <- .check(.Call(C_hs_transverse, f, environment(), .num(q, "q"), .num(step, "step"),
                    .count(terms, "terms")))
  c(value = r[[1]], error = r[[2]])
}

.shape_call <- function(plain, uncertain, momenta, std_dev) {
  m <- .triples(momenta, "momenta")
  if (is.null(std_dev)) return(.check(.Call(plain, m)))
  .wrap(.check(.Call(uncertain, m, .triples(std_dev, "std_dev", TRUE))))
}

thrust <- function(momenta, std_dev = NULL) .shape_call(C_hs_thrust, C_hs_thrust_u, momenta, std_dev)
thrust_u <- function(momenta, std_dev) thrust(momenta, std_dev)
sphericity <- function(momenta, std_dev = NULL) .shape_call(C_hs_sphericity, C_hs_sphericity_u, momenta, std_dev)
sphericity_u <- function(momenta, std_dev) sphericity(momenta, std_dev)
linear_tensor <- function(momenta, std_dev = NULL) {
  .shape_call(C_hs_linear_tensor, C_hs_linear_tensor_u, momenta, std_dev)
}
linear_tensor_u <- function(momenta, std_dev) linear_tensor(momenta, std_dev)

event_isotropy_work_len <- function(particles) {
  .check(.Call(C_hs_iso_work_len, .count(particles, "particles")))
}

event_isotropy <- function(momenta, ring_points = 64L) {
  m <- .triples(momenta, "momenta")
  .check(.Call(C_hs_isotropy, m, .count(ring_points, "ring_points"), event_isotropy_work_len(length(m) / 3)))
}
