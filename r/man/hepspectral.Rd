\name{hepspectral-package}
\alias{hepspectral-package}
\alias{hepspectral}
\alias{smear_scratch_len}
\alias{smear_kernel_scratch_len}
\alias{compound_poisson_scratch_len}
\alias{smear}
\alias{smear_u}
\alias{smear_kernel}
\alias{smear_kernel_u}
\alias{langaus_pdf}
\alias{langaus_cdf}
\alias{langaus_pdf_u}
\alias{langaus_cdf_u}
\alias{langaus_mode}
\alias{fox_wolfram}
\alias{fox_wolfram_u}
\alias{thrust}
\alias{thrust_u}
\alias{sphericity}
\alias{sphericity_u}
\alias{linear_tensor}
\alias{linear_tensor_u}
\alias{event_isotropy}
\alias{event_isotropy_work_len}
\alias{jet_image_filter}
\alias{jet_image_filter_u}
\alias{compound_poisson}
\alias{compound_poisson_panjer}
\alias{compound_poisson_u}
\alias{wiener_deconvolve}
\alias{wiener_deconvolve_u}
\alias{optimal_filter}
\alias{apply_filter}
\alias{apply_filter_u}
\alias{beam_tune}
\alias{beam_tune_u}
\alias{density_at}
\alias{distribution_at}
\alias{transverse_momentum}
\title{Spectral recipes for particle physics}
\description{
Smearing, Landau-Gauss energy loss, pileup, inversion of characteristic
functions, waveform deconvolution, optimal filters, Fox-Wolfram moments, jet
images and beam tune. Each function takes an optional \code{std_dev}; the
functions with \code{_u} at the end need it.
}
\usage{
smear(density, step, resolution, std_dev = NULL)
smear_kernel(density, kernel, std_dev = NULL)
langaus_pdf(x, parameters, std_dev = NULL)
langaus_cdf(x, parameters, std_dev = NULL)
langaus_mode(parameters)
fox_wolfram(momenta, moments = 7L, std_dev = NULL)
thrust(momenta, std_dev = NULL)
thrust_u(momenta, std_dev)
sphericity(momenta, std_dev = NULL)
sphericity_u(momenta, std_dev)
linear_tensor(momenta, std_dev = NULL)
linear_tensor_u(momenta, std_dev)
event_isotropy(momenta, ring_points = 64L)
event_isotropy_work_len(particles)
jet_image_filter(image, shape, kernel, kernel_shape, std_dev = NULL)
compound_poisson(mean, single, n = 40L, std_dev = NULL, std_mean = 0)
compound_poisson_panjer(mean, single, n = 40L)
wiener_deconvolve(data, response, noise_power, signal_power, std_dev = NULL)
optimal_filter(pulse, slope, covariance)
apply_filter(samples, amplitude_weights, time_weights, std_dev = NULL)
beam_tune(turns, std_dev = NULL)
density_at(phi, x, limits = c(1e-8, 1e8, 200000))
distribution_at(phi, x, limits = c(1e-8, 1e8, 200000))
transverse_momentum(f, q, step, terms)
}
\arguments{
\item{std_dev}{One standard uncertainty for each sample, or one value for all samples.}
\item{x, density, kernel, momenta, image, data, samples, turns}{Numeric input. See the README of the package.}
\item{...}{Other arguments are described in the README of the package.}
}
\value{A numeric vector, or a list with \code{value} and \code{std_dev} when \code{std_dev} is given. A rejected call raises an error of class \code{hepspectral_error}.}
\examples{
smear(c(0, 1, 0, 0), step = 1, resolution = 0.5)
}
