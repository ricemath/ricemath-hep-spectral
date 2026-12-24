--  A Hann-windowed spectral peak and its local sample derivative
--  (src/tune.rs).

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Tune with SPARK_Mode => Off is
   procedure Beam_Tune
     (Turns : Kinds.Real_List;
      Work  : in out Kinds.Real_List;
      Value : out Real;
      Error : out Error_Value);
   --  The frequency of the largest line of the Hann-windowed Fourier
   --  transform of Turns, in [0, 0.5] oscillations per turn (no unit). The
   --  window is symmetric. A grid of half bins gives the largest line; a
   --  safeguarded Newton search refines it; equal peaks take the lower
   --  frequency. No mean is removed. Work needs one entry for each turn and
   --  may change, also on a zero-window error. Time grows with the square
   --  of the number of turns.
   --  Errors: Invalid_Input "turns" for fewer than four samples, a value
   --  that is not finite, all zeros, or a zero windowed signal; Length
   --  "work" when it is shorter than Turns.

   procedure Beam_Tune_U
     (Turns       : Kinds.Real_List;
      Std_Dev     : Kinds.Real_List;
      Work        : in out Kinds.Real_List;
      Value       : out Real;
      Uncertainty : out Real;
      Error       : out Error_Value);
   --  Beam_Tune with a first-order standard uncertainty: df/dx_j =
   --  -(d2P/df dx_j) / (d2P/df2), and the variance is the sum of the squared
   --  derivatives times the variances. Std_Dev has one value or one for each
   --  turn; the errors are independent. Zero errors give zero.
   --  Errors: those of Beam_Tune; Length or Invalid_Input "std_dev";
   --  Invalid_Input "turns" for a peak on the boundary or without negative
   --  curvature; Overflow "beam_tune_u".
end Ricemath_Hep_Spectral.Tune;
