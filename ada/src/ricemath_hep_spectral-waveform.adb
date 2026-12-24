with Interfaces;
use type Interfaces.Unsigned_32;
with Ricemath_Hep_Spectral.Filter_Support;
with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Waveform
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);
   package FS is new Ricemath_Hep_Spectral.Filter_Support (Real, Kinds);

   Tau : constant Long_Float := 6.283185307179586;
   --  2 pi as the Rust f64 constant.

   Fn_Value : constant String := "wiener_deconvolve";
   Fn_U     : constant String := "wiener_deconvolve_u";

   type Offsets is record
      Re, Im, Kr, Ki, Tr, Ti : Natural;
   end record;
   --  The first index of each of the six buffers of Scratch.

   procedure Swap (Data : in out Kinds.Real_List; A, B : Natural);

   procedure Swap (Data : in out Kinds.Real_List; A, B : Natural) is
      Tmp : constant Real := Data (A);
   begin
      Data (A) := Data (B);
      Data (B) := Tmp;
   end Swap;

   procedure Radix_Two
     (Data : in out Kinds.Real_List; Re, Im, N : Natural; Sign : Long_Float);

   procedure Radix_Two
     (Data : in out Kinds.Real_List; Re, Im, N : Natural; Sign : Long_Float)
   is
      J, Bit, Width, Half : Natural;
      Pair                : Ops.Pair;
      R, I                : Real;
   begin
      J := 0;
      for K in 1 .. N - 1 loop
         Bit := N / 2;
         while (J / Bit) mod 2 = 1 loop
            J := J - Bit;
            Bit := Bit / 2;
         end loop;
         J := J + Bit;
         if K < J then
            Swap (Data, Re + K, Re + J);
            Swap (Data, Im + K, Im + J);
         end if;
      end loop;
      Width := 2;
      while Width <= N loop
         Half := Width / 2;
         for Block in 0 .. N / Width - 1 loop
            for K in 0 .. Half - 1 loop
               Pair :=
                 Ops.Sin_Cos
                   (Ops.From_F64
                      (Sign * Tau * Long_Float (K) / Long_Float (Width)));
               declare
                  A : constant Natural := Block * Width + K;
                  B : constant Natural := A + Half;
               begin
                  R := Data (Re + B) * Pair.Cos - Data (Im + B) * Pair.Sin;
                  I := Data (Re + B) * Pair.Sin + Data (Im + B) * Pair.Cos;
                  Data (Re + B) := Data (Re + A) - R;
                  Data (Im + B) := Data (Im + A) - I;
                  Data (Re + A) := Data (Re + A) + R;
                  Data (Im + A) := Data (Im + A) + I;
               end;
            end loop;
         end loop;
         --  Stop before doubling the final width.
         exit when Width = N;
         Width := Width * 2;
      end loop;
   end Radix_Two;

   procedure Direct
     (Data : in out Kinds.Real_List;
      O    : Offsets;
      N    : Natural;
      Sign : Long_Float);

   procedure Direct
     (Data : in out Kinds.Real_List;
      O    : Offsets;
      N    : Natural;
      Sign : Long_Float)
   is
      Turns : Long_Float;
      Pair  : Ops.Pair;
      A, B  : Real;
   begin
      for K in 0 .. N - 1 loop
         Data (O.Tr + K) := 0.0;
         Data (O.Ti + K) := 0.0;
         for J in 0 .. N - 1 loop
            Turns :=
              Long_Float
                ((Long_Long_Integer (K) * Long_Long_Integer (J))
                 mod Long_Long_Integer (N));
            Pair :=
              Ops.Sin_Cos (Ops.From_F64 (Sign * Tau * Turns / Long_Float (N)));
            A := Data (O.Re + J);
            B := Data (O.Im + J);
            Data (O.Tr + K) := Data (O.Tr + K) + A * Pair.Cos - B * Pair.Sin;
            Data (O.Ti + K) := Data (O.Ti + K) + A * Pair.Sin + B * Pair.Cos;
         end loop;
      end loop;
      for K in 0 .. N - 1 loop
         Data (O.Re + K) := Data (O.Tr + K);
         Data (O.Im + K) := Data (O.Ti + K);
      end loop;
   end Direct;

   procedure Transform
     (Data       : in out Kinds.Real_List;
      O          : Offsets;
      Use_Kernel : Boolean;
      N          : Natural;
      Inverse    : Boolean);

   procedure Transform
     (Data       : in out Kinds.Real_List;
      O          : Offsets;
      Use_Kernel : Boolean;
      N          : Natural;
      Inverse    : Boolean)
   is
      --  A radix-two transform, or a direct transform for other lengths. The
      --  data is the pair Re, Im, or Kr, Ki when Use_Kernel. Inverses are
      --  scaled.
      Sign  : constant Long_Float := (if Inverse then 1.0 else -1.0);
      Shape : Offsets := O;
      Scale : constant Real := Ops.From_F64 (Long_Float (N));
   begin
      if Use_Kernel then
         Shape.Re := O.Kr;
         Shape.Im := O.Ki;
      end if;
      if N > 0
        and then (Interfaces.Unsigned_32 (N)
                  and Interfaces.Unsigned_32 (N - 1))
                 = 0
      then
         Radix_Two (Data, Shape.Re, Shape.Im, N, Sign);
      else
         Direct (Data, Shape, N, Sign);
      end if;
      if Inverse then
         for K in 0 .. N - 1 loop
            Data (Shape.Re + K) := Data (Shape.Re + K) / Scale;
            Data (Shape.Im + K) := Data (Shape.Im + K) / Scale;
         end loop;
      end if;
   end Transform;

   procedure Multiply
     (Data : in out Kinds.Real_List; O : Offsets; N : Natural);

   procedure Multiply (Data : in out Kinds.Real_List; O : Offsets; N : Natural)
   is
      V : Real;
   begin
      for K in 0 .. N - 1 loop
         V :=
           Data (O.Re + K)
           * Data (O.Kr + K)
           - Data (O.Im + K) * Data (O.Ki + K);
         Data (O.Im + K) :=
           Data (O.Re + K)
           * Data (O.Ki + K)
           + Data (O.Im + K) * Data (O.Kr + K);
         Data (O.Re + K) := V;
      end loop;
   end Multiply;

   function Check_Inputs
     (Data, Response, Noise, Signal : Kinds.Real_List) return Error_Value;

   function Check_Inputs
     (Data, Response, Noise, Signal : Kinds.Real_List) return Error_Value
   is
      N     : constant Natural := Data'Length;
      Error : Error_Value;
   begin
      Error := FS.Length_Check ("data", N, 1, False);
      if Error.Kind /= Ok then
         return Error;
      end if;
      Error := FS.Finite_Check ("data", Data);
      if Error.Kind /= Ok then
         return Error;
      end if;
      for Part in 1 .. 3 loop
         declare
            Name : constant String :=
              (case Part is
                 when 1      => "response",
                 when 2      => "noise_power",
                 when others => "signal_power");
         begin
            Error :=
              FS.Length_Check
                (Name,
                 (case Part is
                    when 1      => Response'Length,
                    when 2      => Noise'Length,
                    when others => Signal'Length),
                 N,
                 True);
            if Error.Kind = Ok then
               Error :=
                 FS.Finite_Check
                   (Name,
                    (case Part is
                       when 1      => Response,
                       when 2      => Noise,
                       when others => Signal));
            end if;
            if Error.Kind /= Ok then
               return Error;
            end if;
         end;
      end loop;
      for V of Noise loop
         if V < 0.0 then
            return Invalid_Input_Error ("noise_power", "must not be negative");
         end if;
      end loop;
      for V of Signal loop
         if V <= 0.0 then
            return Invalid_Input_Error ("signal_power", "must be positive");
         end if;
      end loop;
      if N > Natural'Last / 6 then
         return Overflow_Error (Fn_Value);
      end if;
      return (Kind => Ok);
   end Check_Inputs;

   function Layout (First, N : Natural) return Offsets;

   function Layout (First, N : Natural) return Offsets
   is (Re => First,
       Im => First + N,
       Kr => First + 2 * N,
       Ki => First + 3 * N,
       Tr => First + 4 * N,
       Ti => First + 5 * N);

   procedure Wiener_Deconvolve
     (Data         : Kinds.Real_List;
      Response     : Kinds.Real_List;
      Noise_Power  : Kinds.Real_List;
      Signal_Power : Kinds.Real_List;
      Output       : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List;
      Error        : out Error_Value)
   is
      N : constant Natural := Data'Length;
      O : Offsets;
      D : Real;
   begin
      Error := Check_Inputs (Data, Response, Noise_Power, Signal_Power);
      if Error.Kind = Ok then
         Error := FS.Length_Check ("out", Output'Length, N, False);
      end if;
      if Error.Kind = Ok then
         Error := FS.Length_Check ("scratch", Scratch'Length, 6 * N, False);
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      O := Layout (Scratch'First, N);
      for K in 0 .. N - 1 loop
         Scratch (O.Kr + K) := Response (Response'First + K);
         Scratch (O.Ki + K) := 0.0;
      end loop;
      Transform (Scratch, O, True, N, False);
      for K in 0 .. N - 1 loop
         D :=
           Scratch (O.Kr + K)
           * Scratch (O.Kr + K)
           + Scratch (O.Ki + K) * Scratch (O.Ki + K)
           + Noise_Power (Noise_Power'First + K)
             / Signal_Power (Signal_Power'First + K);
         Error := FS.Computed_Check (D, Fn_Value);
         if Error.Kind /= Ok then
            return;
         end if;
         if D <= 0.0 then
            Error :=
              Invalid_Input_Error
                ("response", "filter denominator must be positive");
            return;
         end if;
         Scratch (O.Kr + K) := Scratch (O.Kr + K) / D;
         Scratch (O.Ki + K) := -Scratch (O.Ki + K) / D;
      end loop;
      for K in 0 .. N - 1 loop
         Scratch (O.Re + K) := Data (Data'First + K);
         Scratch (O.Im + K) := 0.0;
      end loop;
      Transform (Scratch, O, False, N, False);
      Multiply (Scratch, O, N);
      Transform (Scratch, O, False, N, True);
      for K in 0 .. N - 1 loop
         Error := FS.Computed_Check (Scratch (O.Re + K), Fn_Value);
         if Error.Kind /= Ok then
            return;
         end if;
      end loop;
      for K in 0 .. N - 1 loop
         Output (Output'First + K) := Scratch (O.Re + K);
      end loop;
   end Wiener_Deconvolve;

   procedure Propagate
     (Std_Dev    : Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      N          : Natural;
      Error      : out Error_Value);

   procedure Propagate
     (Std_Dev    : Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      N          : Natural;
      Error      : out Error_Value)
   is
      --  The variance is the convolution of g*g with std_dev squared. The
      --  gain is in Kr, Ki after the value transform.
      O : constant Offsets := Layout (Scratch'First, N);
      S : Real;
   begin
      Error := (Kind => Ok);
      Transform (Scratch, O, True, N, True);
      for K in 0 .. N - 1 loop
         Scratch (O.Kr + K) := Scratch (O.Kr + K) * Scratch (O.Kr + K);
         Error := FS.Computed_Check (Scratch (O.Kr + K), Fn_U);
         if Error.Kind /= Ok then
            return;
         end if;
         Scratch (O.Ki + K) := 0.0;
      end loop;
      Transform (Scratch, O, True, N, False);
      for J in 0 .. N - 1 loop
         S :=
           (if Std_Dev'Length = 1
            then Std_Dev (Std_Dev'First)
            else Std_Dev (Std_Dev'First + J));
         Scratch (O.Re + J) := S * S;
         Error := FS.Computed_Check (Scratch (O.Re + J), Fn_U);
         if Error.Kind /= Ok then
            return;
         end if;
         Scratch (O.Im + J) := 0.0;
      end loop;
      Transform (Scratch, O, False, N, False);
      Multiply (Scratch, O, N);
      Transform (Scratch, O, False, N, True);
      for K in 0 .. N - 1 loop
         Error := FS.Computed_Check (Scratch (O.Re + K), Fn_U);
         if Error.Kind /= Ok then
            return;
         end if;
      end loop;
      for K in 0 .. N - 1 loop
         Output_Std (Output_Std'First + K) :=
           (if Scratch (O.Re + K) > 0.0
            then Ops.Sqrt (Scratch (O.Re + K))
            else 0.0);
      end loop;
   end Propagate;

   procedure Wiener_Deconvolve_U
     (Data         : Kinds.Real_List;
      Response     : Kinds.Real_List;
      Noise_Power  : Kinds.Real_List;
      Signal_Power : Kinds.Real_List;
      Std_Dev      : Kinds.Real_List;
      Output       : in out Kinds.Real_List;
      Output_Std   : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List;
      Error        : out Error_Value)
   is
      N    : constant Natural := Data'Length;
      Zero : Boolean := True;
   begin
      Error := Check_Inputs (Data, Response, Noise_Power, Signal_Power);
      if Error.Kind = Ok then
         Error := FS.Deviations_Check (Std_Dev, N);
      end if;
      if Error.Kind = Ok then
         Error := FS.Length_Check ("out_std_dev", Output_Std'Length, N, False);
      end if;
      if Error.Kind = Ok then
         Wiener_Deconvolve
           (Data, Response, Noise_Power, Signal_Power, Output, Scratch, Error);
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      for S of Std_Dev loop
         Zero := Zero and S = 0.0;
      end loop;
      if Zero then
         for K in 0 .. N - 1 loop
            Output_Std (Output_Std'First + K) := 0.0;
         end loop;
      else
         Propagate (Std_Dev, Output_Std, Scratch, N, Error);
      end if;
   end Wiener_Deconvolve_U;
end Ricemath_Hep_Spectral.Waveform;
