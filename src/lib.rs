//! Spectral recipes for particle physics for f32 and f64: resolution smearing, Landau with Gauss, pileup energy, inversion of characteristic functions, waveform deconvolution, optimal filters, event shapes, jet images and beam tune, with uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `fox_wolfram`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod energy_loss;
mod error;
mod float;
mod fox_wolfram;
mod image;
mod inversion;
mod pileup;
mod pulse;
mod smear;
mod transverse;
mod tune;
mod waveform;

pub use energy_loss::{
    Langaus, langaus_cdf, langaus_cdf_u, langaus_mode, langaus_pdf, langaus_pdf_u,
};
pub use error::Error;
pub use float::Float;
pub use fox_wolfram::fox_wolfram;
pub use image::{fox_wolfram_u, jet_image_filter, jet_image_filter_u};
pub use inversion::{InversionLimits, Inverted, density_at, distribution_at};
pub use pileup::{
    compound_poisson, compound_poisson_panjer, compound_poisson_scratch_len, compound_poisson_u,
};
pub use smear::{
    smear, smear_kernel, smear_kernel_scratch_len, smear_kernel_u, smear_scratch_len, smear_u,
};

pub use pulse::{PulseEstimate, apply_filter, apply_filter_u, optimal_filter};
pub use waveform::{wiener_deconvolve, wiener_deconvolve_u};

pub use transverse::transverse_momentum;
pub use tune::{beam_tune, beam_tune_u};
