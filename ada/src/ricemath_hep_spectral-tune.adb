with Ricemath_Hep_Spectral.Filter_Support;
with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Tune
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);
   package D is new Ricemath_Hep_Spectral.Float_Ops (Long_Float);
   package FS is new Ricemath_Hep_Spectral.Filter_Support (Real, Kinds);

   subtype F64 is Long_Float;

   Tau : constant F64 := 6.283185307179586;
   Eps : constant F64 := F64'Epsilon;

   type Complex is record
      Re : F64 := 0.0;
      Im : F64 := 0.0;
   end record;

   type Moments is array (1 .. 3) of Complex;

   type Power_Terms is record
      Value, Slope, Curvature : F64;
   end record;

   function Window (J, N : F64) return F64;

   function Window (J, N : F64) return F64
   is (0.5 * (1.0 - D.Cos (Tau * J / (N - 1.0))));
   --  The symmetric Hann window at sample J of N.

   function Mid (A, B : F64) return F64
   is ((A + B) / 2.0);

   function Moments_At
     (Windowed : Kinds.Real_List; Frequency, N : F64) return Moments;

   function Moments_At
     (Windowed : Kinds.Real_List; Frequency, N : F64) return Moments
   is
      A, B, C   : Complex;
      J         : F64 := 0.0;
      T, Re, Im : F64;
      Pair      : D.Pair;
      V         : F64;
   begin
      for X of Windowed loop
         V := Ops.To_F64 (X);
         T := Tau * (J - 0.5 * (N - 1.0)) / N;
         Pair := D.Sin_Cos (Frequency * T);
         Re := V * Pair.Cos;
         Im := -V * Pair.Sin;
         A.Re := A.Re + Re;
         A.Im := A.Im + Im;
         B.Re := B.Re + T * Im;
         B.Im := B.Im - T * Re;
         C.Re := C.Re - T * T * Re;
         C.Im := C.Im - T * T * Im;
         J := J + 1.0;
      end loop;
      return [A, B, C];
   end Moments_At;

   function Power (M : Moments) return Power_Terms;

   function Power (M : Moments) return Power_Terms is
      A : constant Complex := M (1);
      B : constant Complex := M (2);
      C : constant Complex := M (3);
   begin
      return
        (Value     => A.Re * A.Re + A.Im * A.Im,
         Slope     => 2.0 * (A.Re * B.Re + A.Im * B.Im),
         Curvature =>
           2.0 * (B.Re * B.Re + B.Im * B.Im + A.Re * C.Re + A.Im * C.Im));
   end Power;

   function Peak (Windowed : Kinds.Real_List; N : F64) return F64;

   function Peak (Windowed : Kinds.Real_List; N : F64) return F64 is
      Best   : F64 := 0.0;
      Top    : F64 := -1.0;
      F      : F64 := 0.0;
      Lo, Hi : F64;
      X      : F64;
      Next   : F64;
      P      : Power_Terms;
   begin
      while F <= N / 2.0 loop
         P := Power (Moments_At (Windowed, F, N));
         if P.Value > Top then
            Top := P.Value;
            Best := F;
         end if;
         F := F + 0.5;
      end loop;
      Lo := F64'Max (Best - 0.5, 0.0);
      Hi := F64'Min (Best + 0.5, N / 2.0);
      X := Best;
      for Step in 1 .. 48 loop
         P := Power (Moments_At (Windowed, X, N));
         if P.Slope > 0.0 then
            Lo := X;
         else
            Hi := X;
         end if;
         Next := X - P.Slope / P.Curvature;
         if not (P.Curvature < 0.0 and then Next > Lo and then Next < Hi) then
            Next := Mid (Lo, Hi);
         end if;
         exit when abs (Next - X) < 8.0 * Eps * N;
         X := Next;
      end loop;
      --  End points can be constrained maxima.
      for Endpoint in 0 .. 1 loop
         F := (if Endpoint = 0 then 0.0 else N / 2.0);
         if Power (Moments_At (Windowed, F, N)).Value
           > Power (Moments_At (Windowed, X, N)).Value
         then
            X := F;
         end if;
      end loop;
      return X / N;
   end Peak;

   function Scale_Of (Turns : Kinds.Real_List) return F64;

   function Scale_Of (Turns : Kinds.Real_List) return F64 is
      Scale : F64 := 0.0;
   begin
      for V of Turns loop
         Scale := F64'Max (Scale, abs Ops.To_F64 (V));
      end loop;
      return Scale;
   end Scale_Of;

   procedure Beam_Tune
     (Turns : Kinds.Real_List;
      Work  : in out Kinds.Real_List;
      Value : out Real;
      Error : out Error_Value)
   is
      Count    : constant Natural := Turns'Length;
      N        : constant F64 := F64 (Count);
      Scale    : F64;
      All_Zero : Boolean := True;
   begin
      Value := 0.0;
      if Count < 4 then
         Error := Invalid_Input_Error ("turns", "needs at least four samples");
         return;
      end if;
      Error := FS.Finite_Check ("turns", Turns);
      if Error.Kind /= Ok then
         return;
      end if;
      Error := FS.Length_Check ("work", Work'Length, Count, False);
      if Error.Kind /= Ok then
         return;
      end if;
      Scale := Scale_Of (Turns);
      if Scale = 0.0 then
         Error := Invalid_Input_Error ("turns", "must have a nonzero sample");
         return;
      end if;
      for I in 0 .. Count - 1 loop
         Work (Work'First + I) :=
           Ops.From_F64
             ((Ops.To_F64 (Turns (Turns'First + I)) / Scale)
              * Window (F64 (I), N));
         All_Zero := All_Zero and Work (Work'First + I) = 0.0;
      end loop;
      if All_Zero then
         Error :=
           Invalid_Input_Error
             ("turns", "window must contain a nonzero sample");
         return;
      end if;
      Value :=
        Ops.From_F64 (Peak (Work (Work'First .. Work'First + Count - 1), N));
   end Beam_Tune;

   procedure Beam_Tune_U
     (Turns       : Kinds.Real_List;
      Std_Dev     : Kinds.Real_List;
      Work        : in out Kinds.Real_List;
      Value       : out Real;
      Uncertainty : out Real;
      Error       : out Error_Value)
   is
      Count        : constant Natural := Turns'Length;
      N            : constant F64 := F64 (Count);
      Frequency    : F64;
      M            : Moments;
      Curvature    : F64;
      Scale        : F64;
      Total        : F64 := 0.0;
      T, Mixed, Sd : F64;
      Pair         : D.Pair;
      Zero         : Boolean := True;
   begin
      Value := 0.0;
      Uncertainty := 0.0;
      Error := FS.Deviations_Check (Std_Dev, Count);
      if Error.Kind /= Ok then
         return;
      end if;
      Beam_Tune (Turns, Work, Value, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      for S of Std_Dev loop
         Zero := Zero and S = 0.0;
      end loop;
      if Zero then
         return;
      end if;
      Frequency := Ops.To_F64 (Value) * N;
      M :=
        Moments_At (Work (Work'First .. Work'First + Count - 1), Frequency, N);
      Curvature := Power (M).Curvature;
      if Frequency <= 0.0 or else Frequency >= N / 2.0 or else Curvature >= 0.0
      then
         Error :=
           Invalid_Input_Error
             ("turns", "uncertainty needs an isolated interior peak");
         return;
      end if;
      Scale := Scale_Of (Turns);
      for I in 0 .. Count - 1 loop
         T := Tau * (F64 (I) - 0.5 * (N - 1.0)) / N;
         Pair := D.Sin_Cos (Frequency * T);
         Mixed :=
           2.0
           * Window (F64 (I), N)
           * (T
              * (-Pair.Sin * M (1).Re - Pair.Cos * M (1).Im)
              + Pair.Cos * M (2).Re
              - Pair.Sin * M (2).Im);
         Sd :=
           Ops.To_F64
             (if Std_Dev'Length = 1
              then Std_Dev (Std_Dev'First)
              else Std_Dev (Std_Dev'First + I));
         Total := D.Hypot (Total, Mixed / Curvature * (Sd / Scale) / N);
      end loop;
      Uncertainty := Ops.From_F64 (Total);
      if not Ops.Is_Finite (Uncertainty) then
         Uncertainty := 0.0;
         Error := Overflow_Error ("beam_tune_u");
      end if;
   end Beam_Tune_U;
end Ricemath_Hep_Spectral.Tune;
