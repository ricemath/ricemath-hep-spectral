with AUnit.Assertions;
with Ricemath_Hep_Spectral.Types;

package body Error_Tests is
   use AUnit.Assertions;
   use Ricemath_Hep_Spectral;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  The gate compares this value with Cargo.toml.
      pragma Warnings (Off, "condition is always True", Reason => "a constant is under test");
      Assert (Version = "0.0.0", "Version equals Cargo.toml");
      pragma Warnings (On, "condition is always True");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid_Input_Error ("alpha", "must be finite")) = "alpha: must be finite",
         "invalid input text");
      Assert (Message (Length_Error ("buf", 8, 3)) = "buf: length 3, expected 8", "length text");
      Assert
        (Message (Length_Error ("buf", 10_000, 0)) = "buf: length 0, expected 10000",
         "length text, many digits");
      Assert
        (Message (Overflow_Error ("gamma")) = "gamma: the value does not fit", "overflow text");
      Assert (Message (Write_Error) = "the writer reported an error", "write text");
   end Test_Texts;

   procedure Test_Image (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Image (0) = "0", "zero");
      Assert (Image (Natural'Last) = "2147483647", "largest");
   end Test_Image;

   --  The Rust crate has no public constant, so the public structs are checked here.
   generic
      type Real is digits <>;
   procedure Check_Types;

   procedure Check_Types is
      package P is new Ricemath_Hep_Spectral.Types (Real);
      L : constant P.Langaus := (Location => 1.0, Width => 2.0, Sigma => 0.0);
      V : constant P.Inverted := (Value => 0.5, Error => 0.0);
      N : constant P.Inversion_Limits :=
        (Tolerance => 1.0E-9, T_Max => 100.0, Max_Panels => 4);
   begin
      Assert (L.Width = 2.0 and V.Value = 0.5 and N.Max_Panels = 4, "struct fields");
   end Check_Types;

   procedure Check_Float is new Check_Types (Float);
   procedure Check_Long is new Check_Types (Long_Float);

   procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float;
      Check_Long;
   end Test_Types;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Access, "error texts equal the Rust Display text");
      Register_Routine (T, Test_Image'Access, "decimal image");
      Register_Routine (T, Test_Types'Access, "structs for Float and Long_Float");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Errors");
   end Name;
end Error_Tests;
