--  Minimum variance linear amplitude and time filters for detector pulses
--  (src/pulse.rs).

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Pulse with SPARK_Mode => Off is
   procedure Optimal_Filter
     (Pulse             : Kinds.Real_List;
      Slope             : Kinds.Real_List;
      Covariance        : Kinds.Real_List;
      Amplitude_Weights : in out Kinds.Real_List;
      Time_Weights      : in out Kinds.Real_List;
      Work              : in out Kinds.Real_List;
      Variance_A        : out Real;
      Variance_B        : out Real;
      Error             : out Error_Value);
   --  Weights a and b with a.p = 1, a.s = 0, b.p = 0, b.s = -1 and the
   --  smallest variance for the covariance C (n by n, row order). A
   --  Cholesky solve gives C**-1 p and C**-1 s, then a 2 by 2 solve gives
   --  the weights. Variance_A = a.C.a and Variance_B = b.C.b, in the unit of
   --  the samples squared. The weights are those of the pulse and slope.
   --  Work needs n*n + 2*n entries; the weights need n entries each.
   --  Errors: Invalid_Input for a pulse, slope or covariance that is not
   --  finite, a covariance that is not symmetric positive definite, or
   --  "slope" for dependent templates (Gram determinant at most epsilon);
   --  Length for "pulse" (fewer than 2), unequal lengths or short buffers;
   --  Overflow "optimal_filter". The weights are unchanged on error.

   procedure Apply_Filter
     (Samples           : Kinds.Real_List;
      Amplitude_Weights : Kinds.Real_List;
      Time_Weights      : Kinds.Real_List;
      Amplitude         : out Real;
      Amplitude_Time    : out Real;
      Error             : out Error_Value);
   --  Amplitude = a.samples and Amplitude_Time = b.samples, in the unit of
   --  the samples. Errors: Invalid_Input naming a non-finite argument;
   --  Length for empty Samples or unequal weights; Overflow "apply_filter".

   procedure Apply_Filter_U
     (Samples           : Kinds.Real_List;
      Amplitude_Weights : Kinds.Real_List;
      Time_Weights      : Kinds.Real_List;
      Std_Dev           : Kinds.Real_List;
      Amplitude         : out Real;
      Amplitude_Time    : out Real;
      Amplitude_Std     : out Real;
      Time_Std          : out Real;
      Error             : out Error_Value);
   --  As Apply_Filter, with the uncertainties sqrt (sum (w_j s_j)**2) for
   --  independent samples. Std_Dev has one value or one for each sample, in
   --  the unit of the samples. Errors: those of Apply_Filter, Invalid_Input
   --  or Length "std_dev", Overflow "apply_filter_u".
end Ricemath_Hep_Spectral.Pulse;
