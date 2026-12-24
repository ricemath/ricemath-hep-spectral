--  Event shapes of one collision event: thrust, sphericity, the linear
--  momentum tensor and the isotropy of the transverse momenta
--  (src/event_shapes/mod.rs).

with Ricemath_Hep_Spectral.Types;

generic
   type Real is digits <>;
   with package Kinds is new Ricemath_Hep_Spectral.Types (Real);
   --  SPARK_Mode is Off: float formal type, no proof on float arithmetic.
package Ricemath_Hep_Spectral.Event_Shapes with SPARK_Mode => Off is
   Max_Thrust_Particles : constant := 24;
   Max_Ring_Points      : constant := 65_536;

   type Real_Pair is array (1 .. 2) of Real;

   type Thrust_Value is record
      Thrust     : Real;  --  1/2 (round event) to 1 (two opposite jets).
      Axis       : Kinds.Vector3;  --  Unit vector; its sign is not fixed.
      Major      : Real;  --  Largest value for axes perpendicular to Axis.
      Major_Axis : Kinds.Vector3;
      Minor      : Real;
      Minor_Axis : Kinds.Vector3;
   end record;

   type Sphericity_Value is record
      Sphericity  : Real;
      Aplanarity  : Real;
      Eigenvalues : Kinds.Vector3;  --  Largest first.
   end record;

   type Linear_Tensor_Value is record
      C           : Real;
      D           : Real;
      Eigenvalues : Kinds.Vector3;  --  Largest first.
   end record;

   type Ring_Metric is (Arc);

   procedure Thrust
     (Momenta : Kinds.Momentum_List;
      Result  : out Thrust_Value;
      Error   : out Error_Value);
   --  Momenta are [px, py, pz] in one unit; every result has no unit.
   --  Errors: Length for empty Momenta; Invalid_Input "momenta" when a
   --  momentum is not finite, all are 0, or there are more than 24.

   procedure Thrust_U
     (Momenta : Kinds.Momentum_List;
      Std_Dev : Kinds.Momentum_List;
      Result  : out Thrust_Value;
      Std     : out Real;
      Error   : out Error_Value);
   --  Std is the standard uncertainty of the thrust. Std_Dev has one item for
   --  each momentum. Errors: those of Thrust; Length "std_dev"; Invalid_Input
   --  "std_dev" for a value that is not finite or is negative.

   procedure Sphericity
     (Momenta : Kinds.Momentum_List;
      Result  : out Sphericity_Value;
      Error   : out Error_Value);
   --  3 (l2 + l3) / 2 and 3 l3 / 2 of the tensor sum p_a p_b / sum |p|**2.

   procedure Sphericity_U
     (Momenta : Kinds.Momentum_List;
      Std_Dev : Kinds.Momentum_List;
      Result  : out Sphericity_Value;
      Std     : out Real_Pair;
      Error   : out Error_Value);
   --  Std is [sphericity, aplanarity].

   procedure Linear_Tensor
     (Momenta : Kinds.Momentum_List;
      Result  : out Linear_Tensor_Value;
      Error   : out Error_Value);
   --  C and D of the tensor sum p_a p_b / |p| / sum |p|.

   procedure Linear_Tensor_U
     (Momenta : Kinds.Momentum_List;
      Std_Dev : Kinds.Momentum_List;
      Result  : out Linear_Tensor_Value;
      Std     : out Real_Pair;
      Error   : out Error_Value);
   --  Std is [C, D].

   function Event_Isotropy_Work_Len (Particles : Natural) return Natural
   is (2 * Particles);

   procedure Event_Isotropy
     (Momenta     : Kinds.Momentum_List;
      Ring_Points : Natural;
      Metric      : Ring_Metric;
      Work        : in out Kinds.Real_List;
      Result      : out Real;
      Error       : out Error_Value);
   --  The Wasserstein-1 distance on the circle, in radians, between the
   --  transverse momenta and Ring_Points equal weights. Work has at least
   --  2 * Momenta'Length items. Errors: Length "work"; Invalid_Input
   --  "ring_points" when not from 1 to 65536; Invalid_Input "momenta".
end Ricemath_Hep_Spectral.Event_Shapes;
