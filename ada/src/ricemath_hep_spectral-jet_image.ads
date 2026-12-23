--  Linear filters for jet images and uncertainties of event shapes
--  (src/image.rs). An image has Rows (eta) and Cols (phi) and is stored by
--  rows: pixel (i, j) is Image (Image'First + i * Cols + j), i and j from 0.
--  Phi is periodic. Eta is not: pixels outside the image are zero.

with Ricemath_Hep_Spectral.Fox_Wolfram;
with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   with
     package Fox is new Ricemath_Hep_Spectral.Fox_Wolfram (Real, Kinds);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Jet_Image with SPARK_Mode => Off is
   procedure Jet_Image_Filter
     (Image        : Kinds.Real_List;
      Rows         : Natural;
      Cols         : Natural;
      Kernel       : Kinds.Real_List;
      Kernel_Rows  : Natural;
      Kernel_Cols  : Natural;
      Output       : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List;
      Error        : out Error_Value);
   --  out (i, j) = sum over p, q of kernel (p, q) * image (i - (p - a/2),
   --  j - (q - b/2)), with [a, b] the kernel shape. Pixels and kernel have
   --  the same unit as the result. Scratch holds one row: Cols items.
   --  Errors: Invalid_Input "shape" (a size is 0 or too large),
   --  "kernel_shape" (even or 0), "image" or "kernel" (not finite); Length
   --  "image", "kernel", "out" or "scratch"; Overflow "jet_image_filter"
   --  when a result is not finite. Output is unchanged, except for Overflow.

   procedure Jet_Image_Filter_U
     (Image        : Kinds.Real_List;
      Std_Dev      : Kinds.Real_List;
      Rows         : Natural;
      Cols         : Natural;
      Kernel       : Kinds.Real_List;
      Kernel_Rows  : Natural;
      Kernel_Cols  : Natural;
      Output       : in out Kinds.Real_List;
      Output_Std   : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List;
      Error        : out Error_Value);
   --  Jet_Image_Filter with an exact uncertainty for each pixel:
   --  sqrt (sum (kernel (p, q) * std_dev) ** 2) for independent pixels.
   --  Std_Dev has one value for each pixel, or one for all. Errors: those
   --  of Jet_Image_Filter, Length or Invalid_Input "std_dev", Length
   --  "out_std_dev", Overflow "jet_image_filter_u".

   procedure Fox_Wolfram_U
     (Momenta    : Kinds.Momentum_List;
      Std_Dev    : Kinds.Momentum_List;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Error      : out Error_Value);
   --  Fox_Wolfram with first-order uncertainties sqrt (sum (dH_l / dp_ia *
   --  std_dev_ia) ** 2). Std_Dev has the uncertainty of [px, py, pz] of each
   --  momentum, or one entry for all. Momenta and uncertainties have one
   --  unit. Errors: those of Fox_Wolfram, Length or Invalid_Input
   --  "std_dev", Length "out_std_dev", Overflow "fox_wolfram_u".
end Ricemath_Hep_Spectral.Jet_Image;
