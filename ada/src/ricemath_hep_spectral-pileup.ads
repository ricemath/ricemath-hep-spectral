--  The energy of a random number of deposits (compound Poisson), with
--  uncertainties (src/pileup.rs).
--  The number of deposits is Poisson with a mean. Each deposit has the
--  discrete law Single on the grid 0, 1, 2, ... The sum has the transform
--  exp (mean (phi - 1)), where phi is the transform of Single.

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Pileup with SPARK_Mode => Off is
   procedure Compound_Poisson_Scratch_Len
     (N          : Natural;
      Single_Len : Natural;
      Length     : out Natural;
      Error      : out Error_Value);
   --  The length of Scratch for Compound_Poisson: twice the padded grid
   --  (a power of two, at least 4 * max (N, Single_Len)).
   --  Errors: Length "out" for N = 0, Length "single" for Single_Len = 0,
   --  Overflow "compound_poisson" for a grid above 2**30 points.

   procedure Compound_Poisson
     (Mean    : Real;
      Single  : Kinds.Real_List;
      Output  : in out Kinds.Real_List;
      Scratch : in out Kinds.Real_List;
      Error   : out Error_Value);
   --  Output (k) is the probability that the sum is k, by FFT with the tilt
   --  exp (-8 k / m). Mean is finite and not negative; Single is not empty,
   --  finite and not negative. No unit: the values are probabilities.
   --  Errors: Invalid_Input "mean" or "single"; Length "out", "single" or
   --  "scratch"; Overflow "compound_poisson".

   procedure Compound_Poisson_Panjer
     (Mean   : Real;
      Single : Kinds.Real_List;
      Output : in out Kinds.Real_List;
      Error  : out Error_Value);
   --  g_0 = exp (mean (p_0 - 1)); g_k = (mean / k) sum_j j p_j g_(k-j).
   --  It needs no buffer. Errors: Invalid_Input "mean" or "single";
   --  Length "out" or "single" when empty.

   procedure Compound_Poisson_U
     (Mean       : Real;
      Single     : Kinds.Real_List;
      Std_Mean   : Real;
      Std_Single : Kinds.Real_List;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value);
   --  Compound_Poisson with a first-order standard uncertainty for each
   --  output. Std_Single has one value or one for each probability. The
   --  errors are independent. Errors: those of Compound_Poisson, and
   --  Invalid_Input or Length "std_dev", Length "out_std_dev".
end Ricemath_Hep_Spectral.Pileup;
