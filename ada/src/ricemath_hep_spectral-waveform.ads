--  Circular Wiener deconvolution of real detector samples (src/waveform.rs).

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Waveform with SPARK_Mode => Off is
   procedure Wiener_Deconvolve
     (Data         : Kinds.Real_List;
      Response     : Kinds.Real_List;
      Noise_Power  : Kinds.Real_List;
      Signal_Power : Kinds.Real_List;
      Output       : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List;
      Error        : out Error_Value);
   --  With the unscaled forward DFT H of Response, the gain is
   --  conj (H) / (|H|^2 + noise_power / signal_power). Output is the real
   --  part of the inverse DFT of the filtered data, in the unit of Data. All
   --  four inputs have length n > 0; the powers are in DFT order. Output
   --  needs n entries and Scratch 6 n. Lengths that are a power of two use an
   --  FFT; other lengths use the direct DFT.
   --  Errors: Length "data" (empty), the other inputs (unequal), "out" or
   --  "scratch" (short); Invalid_Input for a value that is not finite,
   --  "noise_power" below 0, "signal_power" not above 0, "response" for a
   --  denominator that is not above 0; Overflow "wiener_deconvolve".
   --  Output is unchanged on error.

   procedure Wiener_Deconvolve_U
     (Data         : Kinds.Real_List;
      Response     : Kinds.Real_List;
      Noise_Power  : Kinds.Real_List;
      Signal_Power : Kinds.Real_List;
      Std_Dev      : Kinds.Real_List;
      Output       : in out Kinds.Real_List;
      Output_Std   : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List;
      Error        : out Error_Value);
   --  Wiener_Deconvolve with the standard uncertainty of each output. For
   --  the real impulse response g, the variance is the circular convolution
   --  of g*g and Std_Dev squared. Std_Dev has one value or one for each
   --  sample; the errors are independent. Errors: those of
   --  Wiener_Deconvolve, Length or Invalid_Input "std_dev", Length
   --  "out_std_dev"; Overflow "wiener_deconvolve_u".
end Ricemath_Hep_Spectral.Waveform;
