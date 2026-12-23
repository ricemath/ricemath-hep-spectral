with Ada.Numerics;
with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Energy_Loss with SPARK_Mode => Off is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);
   package D is new Ricemath_Hep_Spectral.Float_Ops (Long_Float);

   subtype F64 is Long_Float;

   Pi      : constant F64 := Ada.Numerics.Pi;
   Pi_2    : constant F64 := Pi / 2.0;
   Pi_8    : constant F64 := Pi / 8.0;
   Ok_Value : constant Error_Value := (Kind => Ok);

   type Parts is record
      Pdf : F64 := 0.0;  --  Density.
      Cdf : F64 := 0.0;  --  Distribution.
      Dx  : F64 := 0.0;  --  Coordinate derivative of density.
      Ds  : F64 := 0.0;  --  Resolution derivative of density.
      Cs  : F64 := 0.0;  --  Resolution derivative of distribution.
   end record;

   function Check (P : Kinds.Langaus) return Error_Value;

   function Check (P : Kinds.Langaus) return Error_Value is
   begin
      if not Ops.Is_Finite (P.Location) then
         return Invalid_Input_Error ("location", "must be finite");
      end if;
      if not (Ops.Is_Finite (P.Width) and then P.Width > 0.0) then
         return Invalid_Input_Error ("width", "must be finite and positive");
      end if;
      if not (Ops.Is_Finite (P.Sigma) and then P.Sigma >= 0.0) then
         return
           Invalid_Input_Error ("sigma", "must be finite and not negative");
      end if;
      return Ok_Value;
   end Check;

   function Finite (Q : Parts) return Boolean;

   function Finite (Q : Parts) return Boolean
   is (D.Is_Finite (Q.Pdf)
       and then D.Is_Finite (Q.Cdf)
       and then D.Is_Finite (Q.Dx)
       and then D.Is_Finite (Q.Ds)
       and then D.Is_Finite (Q.Cs));

   type Contour_Data is record
      Dr    : F64;
      Di    : F64;
      Shift : F64;
      Scale : F64;
   end record;

   function Contour (X, S : F64) return Contour_Data;

   function Contour (X, S : F64) return Contour_Data is
      --  t = r exp (-i pi / 8) on the right, or t = r + i a on the left,
      --  where a solves ln (a) + 1 + x + s**2 a = 0.
      Log_A : F64;
      Term  : F64;
      A     : F64;
   begin
      if X >= 0.0 then
         declare
            SC : constant D.Pair := D.Sin_Cos (Pi_8);
         begin
            return
              (Dr    => SC.Cos,
               Di    => -SC.Sin,
               Shift => 0.0,
               Scale => F64'Max (F64'Max (X, S), 1.0));
         end;
      end if;
      Log_A := -X - 1.0;
      if S > 0.0 then
         Log_A :=
           F64'Min (Log_A, D.Ln (1.0 - X) - 2.0 * D.Ln (S));
      end if;
      for Step in 1 .. 20 loop
         Term := S * D.Exp (Log_A) * S;
         Log_A := Log_A - (Log_A + 1.0 + X + Term) / (1.0 + Term);
      end loop;
      A := D.Exp (Log_A);
      return
        (Dr => 1.0, Di => 0.0, Shift => A,
         Scale => D.Sqrt (1.0 / A + S * S));
   end Contour;

   function Sample (X, S, Re, Im, Dt_Re, Dt_Im : F64) return Parts;

   function Sample (X, S, Re, Im, Dt_Re, Dt_Im : F64) return Parts is
      --  One log-coordinate quadrature sample with the Jacobian dt/dv.
      Log_R  : constant F64 := D.Ln (D.Hypot (Re, Im));
      Angle  : constant F64 := D.Atan2 (Im, Re);
      St_Re  : constant F64 := S * Re;
      St_Im  : constant F64 := S * Im;
      Amp    : constant F64 :=
        D.Exp
          (-Pi_2 * Re + Im * (Log_R + X) + Re * Angle
           - 0.5 * (St_Re * St_Re - St_Im * St_Im));
      Phase  : constant F64 :=
        -Pi_2 * Im - Re * (Log_R + X) + Im * Angle - St_Re * St_Im;
      SC     : constant D.Pair := D.Sin_Cos (Phase);
      Wr     : constant F64 := Amp * (SC.Cos * Dt_Re - SC.Sin * Dt_Im);
      Wi     : constant F64 := Amp * (SC.Sin * Dt_Re + SC.Cos * Dt_Im);
      Norm   : constant F64 := Re * Re + Im * Im;
   begin
      return
        (Pdf => Wr,
         Cdf => -(Wi * Re - Wr * Im) / Norm,
         Dx  => Im * Wr + Re * Wi,
         Ds  => -S * ((Re * Re - Im * Im) * Wr - 2.0 * Re * Im * Wi),
         Cs  => S * (Re * Wi + Im * Wr));
   end Sample;

   function Standard (X, S : F64) return Parts;

   function Standard (X, S : F64) return Parts is
      --  Exponential trapezoidal quadrature, bounded work, no workspace.
      H      : constant F64 := 0.025;
      Result : Parts;
   begin
      if X < -40.0 * (1.0 + S) then
         return Result;
      end if;
      declare
         C : constant Contour_Data := Contour (X, S);
      begin
         for K in 0 .. 1999 loop
            declare
               V      : constant F64 := -44.0 + F64 (K) * H;
               Radius : constant F64 := D.Exp (V) / C.Scale;
               Dt_Re  : constant F64 := C.Dr * Radius;
               Dt_Im  : constant F64 := C.Di * Radius;
               Q      : constant Parts :=
                 Sample (X, S, Dt_Re, Dt_Im + C.Shift, Dt_Re, Dt_Im);
            begin
               Result.Pdf := Result.Pdf + Q.Pdf;
               Result.Cdf := Result.Cdf + Q.Cdf;
               Result.Dx := Result.Dx + Q.Dx;
               Result.Ds := Result.Ds + Q.Ds;
               Result.Cs := Result.Cs + Q.Cs;
            end;
         end loop;
      end;
      Result.Pdf := F64'Max (Result.Pdf * H / Pi, 0.0);
      Result.Cdf :=
        Result.Cdf * H / Pi + (if X >= 0.0 then 0.625 else 0.0);
      Result.Cdf := F64'Min (F64'Max (Result.Cdf, 0.0), 1.0);
      Result.Dx := Result.Dx * (H / Pi);
      Result.Ds := Result.Ds * (H / Pi);
      Result.Cs := Result.Cs * (H / Pi);
      return Result;
   end Standard;

   procedure Evaluate
     (X : Real; P : Kinds.Langaus; Q : out Parts; Error : out Error_Value);

   procedure Evaluate
     (X : Real; P : Kinds.Langaus; Q : out Parts; Error : out Error_Value)
   is
      --  Validate and standardize in Long_Float, also for Float callers.
      Z : F64;
      S : F64;
   begin
      Q := (others => 0.0);
      Error := Check (P);
      if Error.Kind /= Ok then
         return;
      end if;
      if not Ops.Is_Finite (X) then
         Error := Invalid_Input_Error ("x", "must be finite");
         return;
      end if;
      Z := (Ops.To_F64 (X) - Ops.To_F64 (P.Location)) / Ops.To_F64 (P.Width);
      S := Ops.To_F64 (P.Sigma) / Ops.To_F64 (P.Width);
      if not (D.Is_Finite (Z) and then D.Is_Finite (S)) then
         Error := Overflow_Error ("langaus");
         return;
      end if;
      Q := Standard (Z, S);
      if not Finite (Q) then
         Error := Overflow_Error ("langaus");
      end if;
   end Evaluate;

   function Pdf (X : Real; P : Kinds.Langaus) return Kinds.Real_Result is
      Q     : Parts;
      Error : Error_Value;
      Value : Real;
   begin
      Evaluate (X, P, Q, Error);
      if Error.Kind /= Ok then
         return (Error => Error, Value => 0.0);
      end if;
      Value := Ops.From_F64 (Q.Pdf / Ops.To_F64 (P.Width));
      if not Ops.Is_Finite (Value) then
         return (Error => Overflow_Error ("langaus_pdf"), Value => 0.0);
      end if;
      return (Error => Ok_Value, Value => Value);
   end Pdf;

   function Cdf (X : Real; P : Kinds.Langaus) return Kinds.Real_Result is
      Q     : Parts;
      Error : Error_Value;
   begin
      Evaluate (X, P, Q, Error);
      if Error.Kind /= Ok then
         return (Error => Error, Value => 0.0);
      end if;
      return (Error => Ok_Value, Value => Ops.From_F64 (Q.Cdf));
   end Cdf;

   function Uncertainty
     (X : Real; P, Sd : Kinds.Langaus; Density : Boolean)
      return Kinds.Real_Result;

   function Uncertainty
     (X : Real; P, Sd : Kinds.Langaus; Density : Boolean)
      return Kinds.Real_Result
   is
      Q                    : Parts;
      Error                : Error_Value;
      Width, Z, S          : F64;
      Location, Scale, Sig : F64;
      Value                : Real;
   begin
      for Item of Kinds.Real_List'[Sd.Location, Sd.Width, Sd.Sigma] loop
         if not (Ops.Is_Finite (Item) and then Item >= 0.0) then
            return
              (Error =>
                 Invalid_Input_Error
                   ("std_dev", "each field must be finite and not negative"),
               Value => 0.0);
         end if;
      end loop;
      if Sd.Location = 0.0 and then Sd.Width = 0.0 and then Sd.Sigma = 0.0
      then
         return (Error => Ok_Value, Value => 0.0);
      end if;
      Evaluate (X, P, Q, Error);
      if Error.Kind /= Ok then
         return (Error => Error, Value => 0.0);
      end if;
      Width := Ops.To_F64 (P.Width);
      Z := (Ops.To_F64 (X) - Ops.To_F64 (P.Location)) / Width;
      S := Ops.To_F64 (P.Sigma) / Width;
      if Density then
         Location := -Q.Dx / Width / Width;
         Scale := -(Q.Pdf + Z * Q.Dx + S * Q.Ds) / Width / Width;
         Sig := Q.Ds / Width / Width;
      else
         Location := -Q.Pdf / Width;
         Scale := -(Z * Q.Pdf + S * Q.Cs) / Width;
         Sig := Q.Cs / Width;
      end if;
      Value :=
        Ops.From_F64
          (D.Hypot
             (D.Hypot
                (Location * Ops.To_F64 (Sd.Location),
                 Scale * Ops.To_F64 (Sd.Width)),
              Sig * Ops.To_F64 (Sd.Sigma)));
      if not Ops.Is_Finite (Value) then
         return
           (Error => Overflow_Error ("langaus uncertainty"), Value => 0.0);
      end if;
      return (Error => Ok_Value, Value => Value);
   end Uncertainty;

   function Pair
     (Base, Spread : Kinds.Real_Result) return Kinds.Pair_Result;

   function Pair
     (Base, Spread : Kinds.Real_Result) return Kinds.Pair_Result is
   begin
      if Base.Error.Kind /= Ok then
         return (Error => Base.Error, Value => 0.0, Uncertainty => 0.0);
      elsif Spread.Error.Kind /= Ok then
         return (Error => Spread.Error, Value => 0.0, Uncertainty => 0.0);
      end if;
      return
        (Error => Ok_Value, Value => Base.Value, Uncertainty => Spread.Value);
   end Pair;

   function Pdf_U
     (X : Real; P, Std_Dev : Kinds.Langaus) return Kinds.Pair_Result
   is
      Base : constant Kinds.Real_Result := Pdf (X, P);
   begin
      if Base.Error.Kind /= Ok then
         return Pair (Base, Base);
      end if;
      return Pair (Base, Uncertainty (X, P, Std_Dev, True));
   end Pdf_U;

   function Cdf_U
     (X : Real; P, Std_Dev : Kinds.Langaus) return Kinds.Pair_Result
   is
      Base : constant Kinds.Real_Result := Cdf (X, P);
   begin
      if Base.Error.Kind /= Ok then
         return Pair (Base, Base);
      end if;
      return Pair (Base, Uncertainty (X, P, Std_Dev, False));
   end Cdf_U;

   function Mode (P : Kinds.Langaus) return Kinds.Real_Result is
      Error  : constant Error_Value := Check (P);
      S      : F64;
      Lo, Hi : F64;
      Mid    : F64;
      Value  : Real;
   begin
      if Error.Kind /= Ok then
         return (Error => Error, Value => 0.0);
      end if;
      S := Ops.To_F64 (P.Sigma) / Ops.To_F64 (P.Width);
      if not D.Is_Finite (S) then
         return (Error => Overflow_Error ("langaus_mode"), Value => 0.0);
      end if;
      Lo := -1.0;
      Hi := 2.0 + D.Ln (1.0 + S) * 2.0;
      for Step in 1 .. 48 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         declare
            Q : constant Parts := Standard (Mid, S);
         begin
            if not Finite (Q) then
               return
                 (Error => Overflow_Error ("langaus"), Value => 0.0);
            end if;
            if Q.Dx > 0.0 then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      Value :=
        Ops.From_F64
          (Ops.To_F64 (P.Location) + Ops.To_F64 (P.Width) * (Lo + Hi) * 0.5);
      if not Ops.Is_Finite (Value) then
         return (Error => Overflow_Error ("langaus_mode"), Value => 0.0);
      end if;
      return (Error => Ok_Value, Value => Value);
   end Mode;
end Ricemath_Hep_Spectral.Energy_Loss;
