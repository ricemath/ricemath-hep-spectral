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

#endif
