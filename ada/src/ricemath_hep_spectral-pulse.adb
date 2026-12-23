with Ricemath_Hep_Spectral.Filter_Support;
with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Pulse
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);
   package Support is new Ricemath_Hep_Spectral.Filter_Support (Real, Kinds);

   Name : constant String := "optimal_filter";

   procedure Cholesky
     (Covariance : Kinds.Real_List;
      Work       : in out Kinds.Real_List;
      N          : Natural;
      Error      : out Error_Value);
   --  The lower factor goes to Work (Work'First .. + N*N - 1).

   procedure Cholesky
     (Covariance : Kinds.Real_List;
      Work       : in out Kinds.Real_List;
      N          : Natural;
      Error      : out Error_Value)
   is
      C0    : constant Natural := Covariance'First;
      W0    : constant Natural := Work'First;
      Value : Real;
   begin
      Error := (Kind => Ok);
      Work (W0 .. W0 + N * N - 1) := [others => 0.0];
      for I in 0 .. N - 1 loop
         for J in 0 .. I loop
            if Covariance (C0 + I * N + J) /= Covariance (C0 + J * N + I) then
               Error :=
                 Invalid_Input_Error ("covariance", "must be symmetric");
               return;
            end if;
            Value := Covariance (C0 + I * N + J);
            for K in 0 .. J - 1 loop
               Value := Value - Work (W0 + I * N + K) * Work (W0 + J * N + K);
            end loop;
            if I = J then
               if not Ops.Is_Finite (Value) or else Value <= 0.0 then
                  Error :=
                    Invalid_Input_Error
                      ("covariance", "must be positive definite");
                  return;
               end if;
               Work (W0 + I * N + J) := Ops.Sqrt (Value);
            else
               Value := Value / Work (W0 + J * N + J);
               Error := Support.Computed_Check (Value, Name);
               if Error.Kind /= Ok then
                  return;
               end if;
               Work (W0 + I * N + J) := Value;
            end if;
         end loop;
      end loop;
   end Cholesky;

   procedure Solve
     (Work  : in out Kinds.Real_List;
      Base  : Natural;
      N     : Natural;
      Error : out Error_Value);
   --  Two triangular substitutions on the N values at Work (Base ..).

   procedure Solve
     (Work  : in out Kinds.Real_List;
      Base  : Natural;
      N     : Natural;
      Error : out Error_Value)
   is
      W0    : constant Natural := Work'First;
      Value : Real;
   begin
      Error := (Kind => Ok);
      for I in 0 .. N - 1 loop
         Value := Work (Base + I);
         for J in 0 .. I - 1 loop
            Value := Value - Work (W0 + I * N + J) * Work (Base + J);
         end loop;
         Value := Value / Work (W0 + I * N + I);
         Error := Support.Computed_Check (Value, Name);
         if Error.Kind /= Ok then
            return;
         end if;
         Work (Base + I) := Value;
      end loop;
      for I in reverse 0 .. N - 1 loop
         Value := Work (Base + I);
         for J in I + 1 .. N - 1 loop
            Value := Value - Work (W0 + J * N + I) * Work (Base + J);
         end loop;
         Value := Value / Work (W0 + I * N + I);
         Error := Support.Computed_Check (Value, Name);
         if Error.Kind /= Ok then
            return;
         end if;
         Work (Base + I) := Value;
      end loop;
   end Solve;

   procedure Check_Optimal
     (Pulse             : Kinds.Real_List;
      Slope             : Kinds.Real_List;
      Covariance        : Kinds.Real_List;
      Amplitude_Weights : Kinds.Real_List;
      Time_Weights      : Kinds.Real_List;
      Work              : Kinds.Real_List;
      Error             : out Error_Value);
   --  The checks of optimal_filter, in the order of the Rust function.

   procedure Check_Optimal
     (Pulse             : Kinds.Real_List;
      Slope             : Kinds.Real_List;
      Covariance        : Kinds.Real_List;
      Amplitude_Weights : Kinds.Real_List;
      Time_Weights      : Kinds.Real_List;
      Work              : Kinds.Real_List;
      Error             : out Error_Value)
   is
      N      : constant Natural := Pulse'Length;
      Square : constant Long_Long_Integer :=
        Long_Long_Integer (N) * Long_Long_Integer (N);
   begin
      Error := Support.Length_Check ("pulse", N, 2, False);
      if Error.Kind = Ok then
         Error := Support.Finite_Check ("pulse", Pulse);
      end if;
      if Error.Kind = Ok then
         Error := Support.Length_Check ("slope", Slope'Length, N, True);
      end if;
      if Error.Kind = Ok then
         Error := Support.Finite_Check ("slope", Slope);
      end if;
      if Error.Kind = Ok
        and then Square + 2 * Long_Long_Integer (N)
                 > Long_Long_Integer (Natural'Last)
      then
         Error := Overflow_Error (Name);
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      Error :=
        Support.Length_Check
          ("covariance", Covariance'Length, Natural (Square), True);
      if Error.Kind = Ok then
         Error := Support.Finite_Check ("covariance", Covariance);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check
             ("amplitude_weights", Amplitude_Weights'Length, N, False);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check
             ("time_weights", Time_Weights'Length, N, False);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check
             ("work", Work'Length, Natural (Square) + 2 * N, False);
      end if;
   end Check_Optimal;

   procedure Optimal_Core
     (Pulse             : Kinds.Real_List;
      Slope             : Kinds.Real_List;
      Covariance        : Kinds.Real_List;
      Amplitude_Weights : in out Kinds.Real_List;
      Time_Weights      : in out Kinds.Real_List;
      Work              : in out Kinds.Real_List;
      Variance_A        : out Real;
      Variance_B        : out Real;
      Error             : out Error_Value);

   procedure Optimal_Core
     (Pulse             : Kinds.Real_List;
      Slope             : Kinds.Real_List;
      Covariance        : Kinds.Real_List;
      Amplitude_Weights : in out Kinds.Real_List;
      Time_Weights      : in out Kinds.Real_List;
      Work              : in out Kinds.Real_List;
      Variance_A        : out Real;
      Variance_B        : out Real;
      Error             : out Error_Value)
   is
      N     : constant Natural := Pulse'Length;
      W0    : constant Natural := Work'First;
      U0    : constant Natural := W0 + N * N;
      V0    : constant Natural := U0 + N;
      U     : Kinds.Real_List renames Work (U0 .. U0 + N - 1);
      V     : Kinds.Real_List renames Work (V0 .. V0 + N - 1);
      PP    : Real;
      SS    : Real;
      PS    : Real;
      NP    : Real;
      NS    : Real;
      Corr  : Real;
      Det   : Real;
      Cross : Real;
      Tmp   : Real;
   begin
      Variance_A := 0.0;
      Variance_B := 0.0;
      Cholesky (Covariance, Work, N, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      U := Pulse;
      V := Slope;
      Solve (Work, U0, N, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Solve (Work, V0, N, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      PP := Support.Dot (Pulse, U);
      Error := Support.Computed_Check (PP, Name);
      if Error.Kind /= Ok then
         return;
      end if;
      SS := Support.Dot (Slope, V);
      Error := Support.Computed_Check (SS, Name);
      if Error.Kind /= Ok then
         return;
      end if;
      PS := Support.Dot (Pulse, V);
      Error := Support.Computed_Check (PS, Name);
      if Error.Kind /= Ok then
         return;
      end if;
      if PP <= 0.0 or else SS <= 0.0 then
         Error :=
           Invalid_Input_Error ("slope", "templates must be independent");
         return;
      end if;
      --  Normalize before the determinant: no square of a large norm.
      NP := Ops.Sqrt (PP);
      NS := Ops.Sqrt (SS);
      Corr := (PS / NP) / NS;
      Det := 1.0 - Corr * Corr;
      if not Ops.Is_Finite (Det) or else Det <= Ops.Epsilon then
         Error :=
           Invalid_Input_Error ("slope", "templates must be independent");
         return;
      end if;
      Variance_A := (1.0 / PP) / Det;
      Error := Support.Computed_Check (Variance_A, Name);
      if Error.Kind = Ok then
         Variance_B := (1.0 / SS) / Det;
         Error := Support.Computed_Check (Variance_B, Name);
      end if;
      if Error.Kind = Ok then
         Cross := ((Corr / NP) / NS) / Det;
         Error := Support.Computed_Check (Cross, Name);
      end if;
      if Error.Kind /= Ok then
         Variance_A := 0.0;
         Variance_B := 0.0;
         return;
      end if;
      for K in 0 .. N - 1 loop
         Tmp := Variance_A * U (U'First + K) - Cross * V (V'First + K);
         Error := Support.Computed_Check (Tmp, Name);
         if Error.Kind = Ok then
            Tmp := Cross * U (U'First + K) - Variance_B * V (V'First + K);
            Error := Support.Computed_Check (Tmp, Name);
         end if;
         if Error.Kind /= Ok then
            Variance_A := 0.0;
            Variance_B := 0.0;
            return;
         end if;
      end loop;
      for K in 0 .. N - 1 loop
         Amplitude_Weights (Amplitude_Weights'First + K) :=
           Variance_A * U (U'First + K) - Cross * V (V'First + K);
         Time_Weights (Time_Weights'First + K) :=
           Cross * U (U'First + K) - Variance_B * V (V'First + K);
      end loop;
   end Optimal_Core;

   procedure Optimal_Filter
     (Pulse             : Kinds.Real_List;
      Slope             : Kinds.Real_List;
      Covariance        : Kinds.Real_List;
      Amplitude_Weights : in out Kinds.Real_List;
      Time_Weights      : in out Kinds.Real_List;
      Work              : in out Kinds.Real_List;
      Variance_A        : out Real;
      Variance_B        : out Real;
      Error             : out Error_Value) is
   begin
      Variance_A := 0.0;
      Variance_B := 0.0;
      Check_Optimal
        (Pulse,
         Slope,
         Covariance,
         Amplitude_Weights,
         Time_Weights,
         Work,
         Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Optimal_Core
        (Pulse,
         Slope,
         Covariance,
         Amplitude_Weights,
         Time_Weights,
         Work,
         Variance_A,
         Variance_B,
         Error);
   end Optimal_Filter;

   procedure Check_Samples
     (Samples : Kinds.Real_List;
      A       : Kinds.Real_List;
      B       : Kinds.Real_List;
      Error   : out Error_Value);
   --  Checks a fixed filter and its measured samples.

   procedure Check_Samples
     (Samples : Kinds.Real_List;
      A       : Kinds.Real_List;
      B       : Kinds.Real_List;
      Error   : out Error_Value) is
   begin
      Error := Support.Length_Check ("samples", Samples'Length, 1, False);
      if Error.Kind = Ok then
         Error := Support.Finite_Check ("samples", Samples);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check
             ("amplitude_weights", A'Length, Samples'Length, True);
      end if;
      if Error.Kind = Ok then
         Error := Support.Finite_Check ("amplitude_weights", A);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check
             ("time_weights", B'Length, Samples'Length, True);
      end if;
      if Error.Kind = Ok then
         Error := Support.Finite_Check ("time_weights", B);
      end if;
   end Check_Samples;

   procedure Apply_Filter
     (Samples           : Kinds.Real_List;
      Amplitude_Weights : Kinds.Real_List;
      Time_Weights      : Kinds.Real_List;
      Amplitude         : out Real;
      Amplitude_Time    : out Real;
      Error             : out Error_Value) is
   begin
      Amplitude := 0.0;
      Amplitude_Time := 0.0;
      Check_Samples (Samples, Amplitude_Weights, Time_Weights, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Amplitude := Support.Dot (Samples, Amplitude_Weights);
      Error := Support.Computed_Check (Amplitude, "apply_filter");
      if Error.Kind /= Ok then
         Amplitude := 0.0;
         return;
      end if;
      Amplitude_Time := Support.Dot (Samples, Time_Weights);
      Error := Support.Computed_Check (Amplitude_Time, "apply_filter");
      if Error.Kind /= Ok then
         Amplitude := 0.0;
         Amplitude_Time := 0.0;
      end if;
   end Apply_Filter;

   procedure Apply_Filter_U
     (Samples           : Kinds.Real_List;
      Amplitude_Weights : Kinds.Real_List;
      Time_Weights      : Kinds.Real_List;
      Std_Dev           : Kinds.Real_List;
      Amplitude         : out Real;
      Amplitude_Time    : out Real;
      Amplitude_Std     : out Real;
      Time_Std          : out Real;
      Error             : out Error_Value)
   is
      SA : Real := 0.0;
      SB : Real := 0.0;
      S  : Real;
   begin
      Amplitude_Std := 0.0;
      Time_Std := 0.0;
      Check_Samples (Samples, Amplitude_Weights, Time_Weights, Error);
      if Error.Kind = Ok then
         Error := Support.Deviations_Check (Std_Dev, Samples'Length);
      end if;
      if Error.Kind = Ok then
         Apply_Filter
           (Samples,
            Amplitude_Weights,
            Time_Weights,
            Amplitude,
            Amplitude_Time,
            Error);
      else
         Amplitude := 0.0;
         Amplitude_Time := 0.0;
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Samples'Length - 1 loop
         S := Std_Dev (Std_Dev'First + (if Std_Dev'Length = 1 then 0 else J));
         SA :=
           Ops.Hypot (SA, Amplitude_Weights (Amplitude_Weights'First + J) * S);
         SB := Ops.Hypot (SB, Time_Weights (Time_Weights'First + J) * S);
      end loop;
      Error := Support.Computed_Check (SA, "apply_filter_u");
      if Error.Kind = Ok then
         Error := Support.Computed_Check (SB, "apply_filter_u");
      end if;
      if Error.Kind = Ok then
         Amplitude_Std := SA;
         Time_Std := SB;
      end if;
   end Apply_Filter_U;
end Ricemath_Hep_Spectral.Pulse;
