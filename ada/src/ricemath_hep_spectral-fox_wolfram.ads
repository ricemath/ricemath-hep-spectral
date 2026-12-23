--  Fox-Wolfram moments of an event (src/fox_wolfram.rs).

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Fox_Wolfram with SPARK_Mode => Off is
   procedure Fox_Wolfram
     (Momenta : Kinds.Momentum_List;
      Moments : in out Kinds.Real_List;
      Error   : out Error_Value);
   --  H_l = sum over i and j of |p_i| |p_j| P_l (cos angle (i, j)) / (sum of
   --  |p_i|)**2, for l = 0 .. Moments'Length - 1.
   --  Momenta are [px, py, pz] in one unit; the moments have no unit.
   --  Errors: Length for an empty Momenta or Moments, or more than 65535
   --  moments; Invalid_Input "momenta" when a momentum is not finite or all
   --  are 0. Moments is then unchanged.
end Ricemath_Hep_Spectral.Fox_Wolfram;
