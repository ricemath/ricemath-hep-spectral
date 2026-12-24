--  Resolution smearing of a density on a grid, with uncertainties
--  (src/smear.rs). The smearing is linear: y = A x. The matrix A is a
--  circular convolution on a zero-padded grid. The variance of the result is
--  var (y_k) = sum over j of (A_kj std_dev_j)^2. The errors of two samples are
--  independent. Weight that leaves the grid is lost.

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Smear with SPARK_Mode => Off is
   procedure Smear_Scratch_Len
     (N          : Natural;
      Step       : Real;
      Resolution : Real;
      Length     : out Natural;
      Error      : out Error_Value);
   --  The length of Scratch for Smear and Smear_U: 4 * the padded grid, a
   --  power of two with room for N + 16 Resolution / Step points.
   --  Errors: Invalid_Input "step" or "resolution"; Overflow "smear" for a
   --  grid above 2**30 points.

   procedure Smear_Kernel_Scratch_Len
     (N          : Natural;
      Kernel_Len : Natural;
      Length     : out Natural;
      Error      : out Error_Value);
   --  The length of Scratch for Smear_Kernel and Smear_Kernel_U.
   --  Errors: Overflow "smear" for a grid above 2**30 points.

   procedure Smear
     (Density    : Kinds.Real_List;
      Step       : Real;
      Resolution : Real;
      Output     : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value);
   --  Output (1 .. N) is the density times a Gauss kernel: the spectrum is
   --  multiplied by exp (-(k sigma)^2 / 2). Step is the grid spacing and
   --  Resolution the Gauss width, in the same unit; the unit of the output is
   --  the unit of Density. Errors: Invalid_Input "density", "step" or
   --  "resolution"; Length "density" (empty), "out" or "scratch";
   --  Overflow "smear". Output is unchanged on error.

   procedure Smear_Kernel
     (Density : Kinds.Real_List;
      Kernel  : Kinds.Real_List;
      Output  : in out Kinds.Real_List;
      Scratch : in out Kinds.Real_List;
      Error   : out Error_Value);
   --  out (i) = sum over j of kernel (c + i - j) density (j), c the middle
   --  index of Kernel (odd length). Errors: Invalid_Input "density" or
   --  "kernel" (not finite, or an even length); Length "density", "kernel"
   --  (empty), "out" or "scratch"; Overflow "smear".

   procedure Smear_U
     (Density    : Kinds.Real_List;
      Std_Dev    : Kinds.Real_List;
      Step       : Real;
      Resolution : Real;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value);
   --  Smear with the standard uncertainty of each output: the root of the
   --  convolution of the squared kernel with Std_Dev squared. Std_Dev has
   --  one value or one for each sample. Errors: those of Smear, and Length
   --  or Invalid_Input "std_dev", Length "out_std_dev".

   procedure Smear_Kernel_U
     (Density    : Kinds.Real_List;
      Std_Dev    : Kinds.Real_List;
      Kernel     : Kinds.Real_List;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value);
   --  Smear_Kernel with uncertainties. Errors: those of Smear_Kernel and
   --  Smear_U.
end Ricemath_Hep_Spectral.Smear;
