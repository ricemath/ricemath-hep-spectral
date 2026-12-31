//! Spectral recipes for particle physics for f32 and f64: resolution smearing, Landau with Gauss, pileup energy, inversion of characteristic functions, waveform deconvolution, optimal filters, event shapes, jet images and beam tune, with uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The seed has `fox_wolfram`. `PLAN.md` lists the functions that follow.
//!
//! ## Without the standard library
//!
//! The crate builds without the standard library, for example on a small chip. Put this line in the `[dependencies]` part of your `Cargo.toml`:
//!
//! ```toml
//! ricemath-hep-spectral = { version = "0.1.0", default-features = false }
//! ```
//!
//! The feature `std` is on by default. It enables no code yet, so the crate builds the same way with or without it.
//!
//! The crate has no other feature that you can select.
#![no_std]
#![forbid(unsafe_code)]

mod energy_loss;
mod error;
mod event_shapes;
mod float;
mod fox_wolfram;
mod image;
mod inversion;
mod number;
mod pileup;
mod pulse;
mod smear;
mod transverse;
mod tune;
mod waveform;

pub use energy_loss::{
    Langaus, langaus_cdf, langaus_cdf_u, langaus_mode, langaus_pdf, langaus_pdf_u, langaus_pdf_ratio, langaus_cdf_ratio,
};
pub use error::Error;
pub use event_shapes::{
    LinearTensor, MAX_RING_POINTS, MAX_THRUST_PARTICLES, RingMetric, Sphericity, Thrust,
    event_isotropy, event_isotropy_work_len, linear_tensor, linear_tensor_u, sphericity,
    sphericity_u, thrust, thrust_u,
};
pub use float::Float;
pub use fox_wolfram::fox_wolfram;
pub use image::{
    fox_wolfram_u, jet_image_filter, jet_image_filter_u, jet_image_filter_ratio,
};
pub use inversion::{InversionLimits, Inverted, density_at, distribution_at};
pub use number::{ExactNumber, Fraction};
pub use pileup::{
    compound_poisson, compound_poisson_panjer, compound_poisson_scratch_len, compound_poisson_u, compound_poisson_ratio, compound_poisson_panjer_ratio,
};
pub use smear::{
    smear, smear_kernel, smear_kernel_scratch_len, smear_kernel_u, smear_scratch_len, smear_u, smear_scratch_len_ratio, smear_ratio, smear_kernel_ratio,
};

pub use pulse::{
    PulseEstimate, apply_filter, apply_filter_u, optimal_filter, optimal_filter_ratio, apply_filter_ratio,
};
pub use waveform::{
    wiener_deconvolve, wiener_deconvolve_u, wiener_deconvolve_ratio,
};

pub use transverse::transverse_momentum;
pub use tune::{
    beam_tune, beam_tune_u, beam_tune_ratio,
};
