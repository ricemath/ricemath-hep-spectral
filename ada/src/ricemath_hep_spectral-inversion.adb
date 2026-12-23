with Ada.Numerics;
with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Inversion
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);
   package D is new Ricemath_Hep_Spectral.Float_Ops (Long_Float);

   subtype F64 is Long_Float;

   Pi   : constant F64 := Ada.Numerics.Pi;
   Ln_2 : constant F64 := 0.693_147_180_559_945_309_417_232_121_458;

   type Node is record
      Z : F64;
      W : F64;
   end record;

   type Node_List is array (0 .. 7) of Node;

   type Law is (Density, Distribution);

   function Infinity return F64;

   function Infinity return F64 is
      Big : F64 := F64'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;

   function Rule return Node_List;

   function Rule return Node_List is
      --  The 8 positive nodes of the 16-point Gauss-Legendre rule.
      Result : Node_List;
      K      : F64;
      Z      : F64;
      Dp     : F64;
      P0     : F64;
      P1     : F64;
      P2     : F64;
      Jf     : F64;
   begin
      for I in Result'Range loop
         K := F64 (I);
         Z := D.Elementary.Cos (Pi * (K + 0.75) / 16.5);
         Dp := 1.0;
         for Step in 1 .. 8 loop
            P0 := 1.0;
            P1 := Z;
            for J in 2 .. 16 loop
               Jf := F64 (J);
               P2 := ((2.0 * Jf - 1.0) * Z * P1 - (Jf - 1.0) * P0) / Jf;
               P0 := P1;
               P1 := P2;
            end loop;
            Dp := 16.0 * (Z * P1 - P0) / (Z * Z - 1.0);
            Z := Z - P1 / Dp;
         end loop;
         Result (I) := (Z => Z, W => 2.0 / ((1.0 - Z * Z) * Dp * Dp));
      end loop;
      return Result;
   end Rule;

   procedure Panel
     (Phi   : not null access function (T : Real) return Kinds.Phi_Value;
      Kind  : Law;
      X     : Real;
      Nodes : Node_List;
      A, B  : F64;
      Sum   : out F64;
      Round : out F64;
      Error : out Error_Value);

   procedure Panel
     (Phi   : not null access function (T : Real) return Kinds.Phi_Value;
      Kind  : Law;
      X     : Real;
      Nodes : Node_List;
      A, B  : F64;
      Sum   : out F64;
      Round : out F64;
      Error : out Error_Value)
   is
      --  The rule on [A, B], and the rounding term of the rule.
      Mid    : constant F64 := (A + B) / 2.0;
      Half   : constant F64 := 0.5 * (B - A);
      Side   : F64;
      T      : Real;
      V      : Kinds.Phi_Value;
      SC     : Ops.Pair;
      Re, Im : F64;
      S, C   : F64;
      Tt     : F64;
      F      : F64;
      Weight : F64;
      Size   : F64;
   begin
      Sum := 0.0;
      Round := 0.0;
      Error := (Kind => Ok);
      for N of Nodes loop
         for Index in 0 .. 1 loop
            Side := (if Index = 0 then -1.0 else 1.0);
            T := Ops.From_F64 (Mid + Side * Half * N.Z);
            V := Phi (T);
            if not Ops.Is_Finite (V.Re) or else not Ops.Is_Finite (V.Im) then
               Error :=
                 Invalid_Input_Error
                   ("phi", "returned a value that is not finite");
               return;
            end if;
            SC := Ops.Sin_Cos (T * X);
            Re := Ops.To_F64 (V.Re);
            Im := Ops.To_F64 (V.Im);
            S := Ops.To_F64 (SC.Sin);
            C := Ops.To_F64 (SC.Cos);
            Tt := Ops.To_F64 (T);
            F :=
              (case Kind is
                 when Density      => C * Re + S * Im,
                 when Distribution => (C * Im - S * Re) / Tt);
            Weight := N.W * Half;
            Sum := Sum + Weight * F;
            Size := D.Hypot (Re, Im) / (if Kind = Density then 1.0 else Tt);
            Round := Round + Weight * Size * (4.0 + Tt * abs Ops.To_F64 (X));
         end loop;
      end loop;
   end Panel;

   function Tail
     (Phi  : not null access function (T : Real) return Kinds.Phi_Value;
      Kind : Law;
      X, A : F64) return F64;

   function Tail
     (Phi  : not null access function (T : Real) return Kinds.Phi_Value;
      Kind : Law;
      X, A : F64) return F64
   is
      --  Estimate of the cut tail; |phi| falls like a power or faster.
      function Size (T : F64) return F64;

      function Size (T : F64) return F64 is
         V : constant Kinds.Phi_Value := Phi (Ops.From_F64 (T));
      begin
         return D.Hypot (Ops.To_F64 (V.Re), Ops.To_F64 (V.Im));
      end Size;

      Top   : constant F64 := Size (A);
      Half  : constant F64 := Size (0.5 * A);
      Power : F64;
      Slow  : F64;
      Fast  : F64;
   begin
      if Top /= Top then
         return Infinity;
      end if;
      if Top <= 0.0 then
         return 0.0;
      end if;
      Power := 1.01;
      if Half > Top then
         Power := F64'Max (D.Ln (Half / Top) / Ln_2, 1.01);
      end if;
      Slow := (if Kind = Density then A / (Power - 1.0) else 1.0 / Power);
      Fast := (if Kind = Density then 1.0 / abs X else 1.0 / (A * abs X));
      return 2.0 * Top * (if Fast < Slow then Fast else Slow);
   end Tail;

   function Positive_Value (V : Real) return Boolean;

   function Positive_Value (V : Real) return Boolean
   is (Ops.Is_Finite (V) and then V > 0.0);

   function Check
     (X : Real; Limits : Kinds.Inversion_Limits) return Error_Value;

   function Check
     (X : Real; Limits : Kinds.Inversion_Limits) return Error_Value is
   begin
      if not Ops.Is_Finite (X) then
         return Invalid_Input_Error ("x", "must be finite");
      elsif not Positive_Value (Limits.Tolerance) then
         return
           Invalid_Input_Error
             ("limits", "tolerance must be finite and above 0");
      elsif not Positive_Value (Limits.T_Max) then
         return
           Invalid_Input_Error ("limits", "t_max must be finite and above 0");
      elsif Limits.Max_Panels = 0 then
         return
           Invalid_Input_Error ("limits", "max_panels must be at least 1");
      end if;
      return (Kind => Ok);
   end Check;

   function Integrate
     (Phi    : not null access function (T : Real) return Kinds.Phi_Value;
      Kind   : Law;
      X      : Real;
      Limits : Kinds.Inversion_Limits) return Kinds.Inverted_Result;

   function Integrate
     (Phi    : not null access function (T : Real) return Kinds.Phi_Value;
      Kind   : Law;
      X      : Real;
      Limits : Kinds.Inversion_Limits) return Kinds.Inverted_Result
   is
      Fail                           : constant Error_Value :=
        Check (X, Limits);
      Nodes                          : constant Node_List := Rule;
      Xf                             : constant F64 := Ops.To_F64 (X);
      T_Max                          : constant F64 :=
        Ops.To_F64 (Limits.T_Max);
      Tolerance                      : constant F64 :=
        Ops.To_F64 (Limits.Tolerance) * Pi;
      A                              : F64 := 0.0;
      Sum                            : F64 := 0.0;
      Gap                            : F64 := 0.0;
      Round                          : F64 := 0.0;
      Tail_Val                       : F64 := Infinity;
      Width, B, M                    : F64;
      Whole, R0, Left, R1, Right, R2 : F64;
      Error                          : Error_Value;
      Eps                            : F64;
      Err_Val                        : F64;
      Part                           : F64;
      Value                          : F64;
   begin
      if Fail.Kind /= Ok then
         return (Error => Fail, Item => (Value => 0.0, Error => 0.0));
      end if;
      for Step in 1 .. Limits.Max_Panels loop
         Width := (if A < 4.0 then 1.0 else 0.25 * A);
         if Xf /= 0.0 then
            Width := F64'Min (Width, 6.0 / abs Xf);
         end if;
         B := F64'Min (A + Width, T_Max);
         M := (A + B) / 2.0;
         Panel (Phi, Kind, X, Nodes, A, B, Whole, R0, Error);
         if Error.Kind = Ok then
            Panel (Phi, Kind, X, Nodes, A, M, Left, R1, Error);
         end if;
         if Error.Kind = Ok then
            Panel (Phi, Kind, X, Nodes, M, B, Right, R2, Error);
         end if;
         if Error.Kind /= Ok then
            return (Error => Error, Item => (Value => 0.0, Error => 0.0));
         end if;
         Sum := Sum + (Left + Right);
         Gap := Gap + abs (Whole - Left - Right);
         Round := Round + (R1 + R2 + R0);
         A := B;
         Tail_Val := Tail (Phi, Kind, Xf, A);
         exit when A >= T_Max;
         exit when Tail_Val <= Tolerance and then A >= 1.0;
      end loop;
      if A < T_Max and then Tail_Val > Tolerance then
         Tail_Val := F64'Max (Tail_Val, Tolerance);
      end if;
      Eps := Ops.To_F64 (Ops.Epsilon);
      Err_Val := (Gap + Tail_Val + Eps * Round) / Pi;
      Part := Sum / Pi;
      Value := (if Kind = Density then Part else 0.5 - Part);
      Err_Val := Err_Val + Eps * abs Value;
      return
        (Error => (Kind => Ok),
         Item  =>
           (Value => Ops.From_F64 (Value), Error => Ops.From_F64 (Err_Val)));
   end Integrate;

   function Density_At
     (Phi    : not null access function (T : Real) return Kinds.Phi_Value;
      X      : Real;
      Limits : Kinds.Inversion_Limits) return Kinds.Inverted_Result
   is (Integrate (Phi, Density, X, Limits));

   function Distribution_At
     (Phi    : not null access function (T : Real) return Kinds.Phi_Value;
      X      : Real;
      Limits : Kinds.Inversion_Limits) return Kinds.Inverted_Result
   is (Integrate (Phi, Distribution, X, Limits));
end Ricemath_Hep_Spectral.Inversion;
