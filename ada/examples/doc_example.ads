--  The examples of docs/ada.md. Each example prints its result on the
--  current output. An AUnit test keeps this code and its output equal to the
--  document.

package Doc_Example is
   type Example_Name is
     (Pdf,
      Cdf,
      Pdf_U,
      Cdf_U,
      Mode,
      Density_At,
      Distribution_At,
      Fox_Wolfram,
      Fox_Wolfram_U,
      Jet_Image_Filter,
      Jet_Image_Filter_U,
      Compound_Poisson_Scratch_Len,
      Compound_Poisson,
      Compound_Poisson_Panjer,
      Compound_Poisson_U,
      Optimal_Filter,
      Apply_Filter,
      Apply_Filter_U,
      Smear_Scratch_Len,
      Smear_Kernel_Scratch_Len,
      Smear,
      Smear_Kernel,
      Smear_U,
      Smear_Kernel_U,
      Transverse_Momentum,
      Beam_Tune,
      Beam_Tune_U,
      Wiener_Deconvolve,
      Wiener_Deconvolve_U,
      Thrust,
      Thrust_U,
      Sphericity,
      Sphericity_U,
      Linear_Tensor,
      Linear_Tensor_U,
      Event_Isotropy_Work_Len,
      Event_Isotropy);
   --  One name for each public function of the library.

   procedure Run (Which : Example_Name);
   --  Print the output of one example.

   procedure Run_Error;
   --  Print the output of the error example of the Quick start.
end Doc_Example;
