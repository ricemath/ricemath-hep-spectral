/* The list of the UDFs of the XLL. Each line: C function, C argument type, Excel id, argument names, help.
 * S: x and one parameter row, one number as result. P: x, parameters and standard uncertainties, one row of two numbers.
 * Help texts name the units. */
#ifndef RICEMATH_XLL_UDF_LIST_H
#define RICEMATH_XLL_UDF_LIST_H

#define XLL_UDF_LIST(S, P) \
    S(langaus_pdf, LangausPdf64, "LANGAUS_PDF", "x,parameters", \
      "Landau density convolved with a Gauss resolution, in 1 per unit of x.", \
      "Energy loss, finite, in the unit of location.", \
      "One row: location, width (above 0), sigma (0 or more), in the unit of x.") \
    S(langaus_cdf, LangausCdf64, "LANGAUS_CDF", "x,parameters", \
      "Cumulative distribution of the Landau density convolved with a Gauss resolution, between 0 and 1.", \
      "Energy loss, finite, in the unit of location.", \
      "One row: location, width (above 0), sigma (0 or more), in the unit of x.") \
    P(langaus_pdf_u, LangausPdfU64, "LANGAUS_PDF_U", "x,parameters,std_dev", \
      "Langaus density with its standard uncertainty: one row, value and uncertainty, in 1 per unit of x.", \
      "Energy loss, finite, in the unit of location.", \
      "One row: location, width, sigma, in the unit of x.", \
      "One row: standard uncertainty of location, width, sigma, in the unit of x.") \
    P(langaus_cdf_u, LangausCdfU64, "LANGAUS_CDF_U", "x,parameters,std_dev", \
      "Langaus cumulative distribution with its standard uncertainty: one row, value and uncertainty, without unit.", \
      "Energy loss, finite, in the unit of location.", \
      "One row: location, width, sigma, in the unit of x.", \
      "One row: standard uncertainty of location, width, sigma, in the unit of x.")

/* The UDFs with more arguments. Each line: C function, Excel id, type text, argument names, help, one help per argument.
 * A length argument (out, scratch, work) is a checked integer: the UDF makes the buffer of that many numbers.
 * The result of a UDF with buffers is one row: the numbers of the first buffer, then those of the next buffers. */
#define XLL_UDF_EXTRA(U) \
    U(langaus_mode, "LANGAUS_MODE", "Q$", "parameters", \
      "Position of the maximum of the Langaus density, in the unit of location.", \
      "One row: location, width (above 0), sigma (0 or more), in the unit of x.") \
    U(fox_wolfram, "FOX_WOLFRAM", "QB$", "momenta,out", \
      "Fox-Wolfram moments of the momenta: one row of out numbers, without unit.", \
      "Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum.", \
      "Count of moments to compute, an integer.") \
    U(compound_poisson_scratch_len, "COMPOUND_POISSON_SCRATCH_LEN", "BB$", "n,single_len", \
      "Count of scratch numbers that COMPOUND_POISSON needs, an integer.", \
      "Count of output bins, an integer.", "Count of bins of the single law, an integer.") \
    U(compound_poisson, "COMPOUND_POISSON", "BQBB$", "mean,single,out,scratch", \
      "Compound Poisson law by the FFT: one row of out probabilities, without unit.", \
      "Mean count of events (0 or more), without unit.", "Law of one event: probabilities per bin.", \
      "Count of output bins, an integer.", "Count of scratch numbers, an integer.") \
    U(compound_poisson_panjer, "COMPOUND_POISSON_PANJER", "BQB$", "mean,single,out", \
      "Compound Poisson law by the Panjer recursion: one row of out probabilities.", \
      "Mean count of events (0 or more), without unit.", "Law of one event: probabilities per bin.", \
      "Count of output bins, an integer.") \
    U(compound_poisson_u, "COMPOUND_POISSON_U", "BQBQBBB$", "mean,single,std_mean,std_single,out,out_std_dev,scratch", \
      "Compound Poisson law with uncertainties: one row, out values then out_std_dev uncertainties.", \
      "Mean count of events, without unit.", "Law of one event: probabilities per bin.", \
      "Standard uncertainty of the mean, without unit.", "Standard uncertainty of each bin of the single law.", \
      "Count of output bins, an integer.", "Count of uncertainty bins, an integer.", \
      "Count of scratch numbers, an integer.") \
    U(optimal_filter, "OPTIMAL_FILTER", "QQQBBB$", "pulse,slope,covariance,amplitude_weights,time_weights,work", \
      "Optimal filter: one row of the amplitude weights, the time weights, then 2 variances.", \
      "Pulse shape, one number per sample, in the unit of amplitude.", "Slope of the pulse, one number per sample.", \
      "Noise covariance, n by n numbers, row by row.", "Count of amplitude weights, an integer.", \
      "Count of time weights, an integer.", "Count of work numbers, an integer.") \
    U(apply_filter, "APPLY_FILTER", "QQQ$", "samples,amplitude_weights,time_weights", \
      "Amplitude and time shift of the samples: one row of two numbers.", \
      "Samples of the pulse, in the unit of amplitude.", "Amplitude weights.", "Time weights.") \
    U(apply_filter_u, "APPLY_FILTER_U", "QQQQ$", "samples,amplitude_weights,time_weights,std_dev", \
      "Amplitude and time shift with uncertainties: one row of four numbers.", \
      "Samples of the pulse, in the unit of amplitude.", "Amplitude weights.", "Time weights.", \
      "Standard uncertainty of each sample, in the unit of amplitude.") \
    U(jet_image_filter, "JET_IMAGE_FILTER", "QQQQBB$", "image,shape,kernel,kernel_shape,out,scratch", \
      "Filter of a jet image by a kernel: one row of out numbers, row by row.", \
      "Pixels of the image, row by row.", "One row: rows and columns of the image, integers.", \
      "Pixels of the kernel, row by row.", "One row: rows and columns of the kernel, integers.", \
      "Count of output pixels, an integer.", "Count of scratch numbers, an integer.") \
    U(jet_image_filter_u, "JET_IMAGE_FILTER_U", "QQQQQBBB$", \
      "image,std_dev,shape,kernel,kernel_shape,out,out_std_dev,scratch", \
      "Jet image filter with uncertainties: one row, out values then out_std_dev uncertainties.", \
      "Pixels of the image, row by row.", "Standard uncertainty of each pixel.", \
      "One row: rows and columns of the image, integers.", "Pixels of the kernel, row by row.", \
      "One row: rows and columns of the kernel, integers.", "Count of output pixels, an integer.", \
      "Count of output uncertainties, an integer.", "Count of scratch numbers, an integer.") \
    U(fox_wolfram_u, "FOX_WOLFRAM_U", "QQBB$", "momenta,std_dev,out,out_std_dev", \
      "Fox-Wolfram moments with uncertainties: one row, out values then out_std_dev uncertainties.", \
      "Momenta, 3 numbers per particle, in one unit of momentum.", "Standard uncertainty of each momentum number.", \
      "Count of moments, an integer.", "Count of uncertainties, an integer.") \
    U(smear_scratch_len, "SMEAR_SCRATCH_LEN", "BBB$", "n,step,resolution", \
      "Count of scratch numbers that SMEAR needs, an integer.", \
      "Count of bins, an integer.", "Bin width, above 0, in the unit of x.", "Gauss width, 0 or more, in the unit of x.") \
    U(smear_kernel_scratch_len, "SMEAR_KERNEL_SCRATCH_LEN", "BB$", "n,kernel_len", \
      "Count of scratch numbers that SMEAR_KERNEL needs, an integer.", \
      "Count of bins, an integer.", "Count of kernel numbers, an integer.") \
    U(smear, "SMEAR", "QBBBB$", "density,step,resolution,out,scratch", \
      "Density convolved with a Gauss resolution: one row of out numbers, in the unit of density.", \
      "Density per bin.", "Bin width, above 0, in the unit of x.", "Gauss width, 0 or more, in the unit of x.", \
      "Count of output bins, an integer.", "Count of scratch numbers, an integer.") \
    U(smear_kernel, "SMEAR_KERNEL", "QQBB$", "density,kernel,out,scratch", \
      "Density convolved with a kernel: one row of out numbers, in the unit of density.", \
      "Density per bin.", "Kernel numbers.", "Count of output bins, an integer.", \
      "Count of scratch numbers, an integer.") \
    U(smear_u, "SMEAR_U", "QQBBBBB$", "density,std_dev,step,resolution,out,out_std_dev,scratch", \
      "Smeared density with uncertainties: one row, out values then out_std_dev uncertainties.", \
      "Density per bin.", "Standard uncertainty per bin.", "Bin width, above 0, in the unit of x.", \
      "Gauss width, 0 or more, in the unit of x.", "Count of output bins, an integer.", \
      "Count of output uncertainties, an integer.", "Count of scratch numbers, an integer.") \
    U(smear_kernel_u, "SMEAR_KERNEL_U", "QQQBBB$", "density,std_dev,kernel,out,out_std_dev,scratch", \
      "Kernel-smeared density with uncertainties: one row, out values then out_std_dev uncertainties.", \
      "Density per bin.", "Standard uncertainty per bin.", "Kernel numbers.", "Count of output bins, an integer.", \
      "Count of output uncertainties, an integer.", "Count of scratch numbers, an integer.") \
    U(beam_tune, "BEAM_TUNE", "QB$", "turns,work", \
      "Fractional betatron tune of the turn-by-turn signal, in turns, between 0 and 0.5.", \
      "Position per turn, in one unit of length.", "Count of work numbers, an integer.") \
    U(beam_tune_u, "BEAM_TUNE_U", "QQB$", "turns,std_dev,work", \
      "Tune with its standard uncertainty: one row of two numbers, in turns.", \
      "Position per turn, in one unit of length.", "Standard uncertainty per turn, same unit.", \
      "Count of work numbers, an integer.") \
    U(wiener_deconvolve, "WIENER_DECONVOLVE", "QQQQBB$", "data,response,noise_power,signal_power,out,scratch", \
      "Wiener deconvolution: one row of out numbers, in the unit of data.", \
      "Measured data.", "Response of the instrument.", "Noise power per frequency.", "Signal power per frequency.", \
      "Count of output numbers, an integer.", "Count of scratch numbers, an integer.") \
    U(wiener_deconvolve_u, "WIENER_DECONVOLVE_U", "QQQQQBBB$", \
      "data,response,noise_power,signal_power,std_dev,out,out_std_dev,scratch", \
      "Wiener deconvolution with uncertainties: one row, out values then out_std_dev uncertainties.", \
      "Measured data.", "Response of the instrument.", "Noise power per frequency.", "Signal power per frequency.", \
      "Standard uncertainty of the data.", "Count of output numbers, an integer.", \
      "Count of output uncertainties, an integer.", "Count of scratch numbers, an integer.") \
    U(thrust, "THRUST", "Q$", "momenta", \
      "Thrust of the momenta: one row of 12 numbers (thrust, its axis, major, its axis, minor, its axis), without unit. At most 24 particles.", \
      "Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum.") \
    U(thrust_u, "THRUST_U", "QQ$", "momenta,std_dev", \
      "Thrust with its uncertainty: one row of the 12 numbers of THRUST, then the uncertainty of the thrust.", \
      "Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum.", "Standard uncertainty of each momentum number, in the same unit.") \
    U(sphericity, "SPHERICITY", "Q$", "momenta", \
      "Sphericity of the momenta: one row of 5 numbers (sphericity, aplanarity, 3 eigenvalues), without unit.", \
      "Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum.") \
    U(sphericity_u, "SPHERICITY_U", "QQ$", "momenta,std_dev", \
      "Sphericity with uncertainties: one row of the 5 numbers of SPHERICITY, then the uncertainties of sphericity and aplanarity.", \
      "Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum.", "Standard uncertainty of each momentum number, in the same unit.") \
    U(linear_tensor, "LINEAR_TENSOR", "Q$", "momenta", \
      "Linear momentum tensor of the momenta: one row of 5 numbers (C, D, 3 eigenvalues), without unit.", \
      "Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum.") \
    U(linear_tensor_u, "LINEAR_TENSOR_U", "QQ$", "momenta,std_dev", \
      "Linear tensor with uncertainties: one row of the 5 numbers of LINEAR_TENSOR, then the uncertainties of C and D.", \
      "Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum.", "Standard uncertainty of each momentum number, in the same unit.") \
    U(event_isotropy_work_len, "EVENT_ISOTROPY_WORK_LEN", "B$", "particles", \
      "Count of work numbers that the event isotropy needs, an integer.", \
      "Count of particles, an integer.") \
    U(event_isotropy, "EVENT_ISOTROPY", "QB$", "momenta,ring_points", \
      "Event isotropy of the transverse momenta against a ring of equal points, in radians.", \
      "Momenta, 3 numbers per particle (px, py, pz), in one unit of momentum.", "Count of ring points, an integer from 1 to 65536.")

#endif
