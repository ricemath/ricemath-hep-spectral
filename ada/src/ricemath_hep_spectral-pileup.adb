with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Pileup
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);

   Twiddles : constant := 64;
   --  The most twiddles that one stage keeps on the stack.

   Tilt : constant Long_Float := 8.0;
   --  The wrapped part is at most exp (-Tilt) of the tail.

   Max_Len : constant := 2**30;
   --  The largest padded length.

   Tau : constant Long_Float := 6.283185307179586;
   --  2 pi as the Rust f64 constant.

   type Word is mod 2**32;

   procedure Fft
     (Data    : in out Kinds.Real_List;
      Re0     : Natural;
      Im0     : Natural;
      M       : Natural;
      Inverse : Boolean);
   --  In-place FFT of a power-of-two length M on the real part at Re0 and
   --  the imaginary part at Im0. The inverse is not scaled.

   procedure Swap (Data : in out Kinds.Real_List; A, B : Natural);

   procedure Swap (Data : in out Kinds.Real_List; A, B : Natural) is
      Tmp : constant Real := Data (A);
   begin
      Data (A) := Data (B);
      Data (B) := Tmp;
   end Swap;

   procedure Reverse_Bits
     (Data : in out Kinds.Real_List; Re0, Im0, M : Natural);

   procedure Reverse_Bits
     (Data : in out Kinds.Real_List; Re0, Im0, M : Natural)
   is
      J   : Word := 0;
      Bit : Word;
   begin
      for I in 1 .. M - 1 loop
         Bit := Word (M / 2);
         while (J and Bit) /= 0 loop
            J := J xor Bit;
            Bit := Bit / 2;
         end loop;
         J := J or Bit;
         if I < Natural (J) then
            Swap (Data, Re0 + I, Re0 + Natural (J));
            Swap (Data, Im0 + I, Im0 + Natural (J));
         end if;
      end loop;
   end Reverse_Bits;

   procedure Fft
     (Data    : in out Kinds.Real_List;
      Re0     : Natural;
      Im0     : Natural;
      M       : Natural;
      Inverse : Boolean)
   is
      Sign    : constant Long_Float := (if Inverse then 1.0 else -1.0);
      Len     : Natural := 2;
      Half    : Natural;
      First   : Natural;
      Count   : Natural;
      Block   : Natural;
      type Table is array (0 .. Twiddles - 1) of Ops.Pair;
      Twiddle : Table;
      X, Y    : Natural;
      Tr, Ti  : Real;
      C, S    : Real;
   begin
      Reverse_Bits (Data, Re0, Im0, M);
      while Len <= M loop
         Half := Len / 2;
         First := 0;
         while First < Half loop
            Count := Natural'Min (Half - First, Twiddles);
            for Q in 0 .. Count - 1 loop
               Twiddle (Q) :=
                 Ops.Sin_Cos
                   (Ops.From_F64
                      (Sign
                       * Tau
                       * Long_Float (First + Q)
                       / Long_Float (Len)));
            end loop;
            Block := 0;
            while Block < M loop
               for Q in 0 .. Count - 1 loop
                  X := Block + First + Q;
                  Y := X + Half;
                  C := Twiddle (Q).Cos;
                  S := Twiddle (Q).Sin;
                  Tr := Data (Re0 + Y) * C - Data (Im0 + Y) * S;
                  Ti := Data (Re0 + Y) * S + Data (Im0 + Y) * C;
                  Data (Re0 + Y) := Data (Re0 + X) - Tr;
                  Data (Im0 + Y) := Data (Im0 + X) - Ti;
                  Data (Re0 + X) := Data (Re0 + X) + Tr;
                  Data (Im0 + X) := Data (Im0 + X) + Ti;
               end loop;
               Block := Block + Len;
            end loop;
            First := First + Count;
         end loop;
         Len := Len * 2;
      end loop;
   end Fft;

   function Valid (Item : Real) return Boolean
   is (Ops.Is_Finite (Item) and then Item >= 0.0);

   procedure Check
     (Mean    : Real;
      Single  : Kinds.Real_List;
      Out_Len : Natural;
      Error   : out Error_Value);
   --  Checks the mean and the probabilities.

   procedure Check
     (Mean    : Real;
      Single  : Kinds.Real_List;
      Out_Len : Natural;
      Error   : out Error_Value) is
   begin
      Error := (Kind => Ok);
      if not Valid (Mean) then
         Error :=
           Invalid_Input_Error ("mean", "must be finite and not negative");
      elsif Single'Length = 0 then
         Error := Length_Error ("single", 1, 0);
      elsif not (for all P of Single => Valid (P)) then
         Error :=
           Invalid_Input_Error ("single", "must be finite and not negative");
      elsif Out_Len = 0 then
         Error := Length_Error ("out", 1, 0);
      end if;
   end Check;

   procedure Padded (N, S : Natural; M : out Natural; Error : out Error_Value);
   --  The padded length for N outputs and S probabilities.

   procedure Padded (N, S : Natural; M : out Natural; Error : out Error_Value)
   is
      Need : constant Long_Long_Integer :=
        Long_Long_Integer (Natural'Max (N, S)) * 4;
   begin
      Error := (Kind => Ok);
      M := 4;
      while Long_Long_Integer (M) < Need loop
         if M >= Max_Len then
            Error := Overflow_Error ("compound_poisson");
            return;
         end if;
         M := M * 2;
      end loop;
   end Padded;

   procedure Compound_Poisson_Scratch_Len
     (N          : Natural;
      Single_Len : Natural;
      Length     : out Natural;
      Error      : out Error_Value)
   is
      M : Natural;
   begin
      Length := 0;
      if N = 0 then
         Error := Length_Error ("out", 1, 0);
      elsif Single_Len = 0 then
         Error := Length_Error ("single", 1, 0);
      else
         Padded (N, Single_Len, M, Error);
         if Error.Kind = Ok then
            Length := 2 * M;
         end if;
      end if;
   end Compound_Poisson_Scratch_Len;

   procedure Compound_Poisson
     (Mean    : Real;
      Single  : Kinds.Real_List;
      Output  : in out Kinds.Real_List;
      Scratch : in out Kinds.Real_List;
      Error   : out Error_Value)
   is
      M    : Natural;
      Rate : Long_Float;
      Re0  : constant Natural := Scratch'First;
      Im0  : Natural;
      Mag  : Real;
      Pair : Ops.Pair;
      Scal : Real;
   begin
      Check (Mean, Single, Output'Length, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Padded (Output'Length, Single'Length, M, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      if Scratch'Length < 2 * M then
         Error := Length_Error ("scratch", 2 * M, Scratch'Length);
         return;
      end if;
      Im0 := Re0 + M;
      Rate := Tilt / Long_Float (M);
      Scratch (Re0 .. Im0 + M - 1) := [others => 0.0];
      for K in 0 .. Single'Length - 1 loop
         Scratch (Re0 + K) :=
           Single (Single'First + K)
           * Ops.Exp (Ops.From_F64 (-Rate * Long_Float (K)));
      end loop;
      Fft (Scratch, Re0, Im0, M, False);
      for K in 0 .. M - 1 loop
         Mag := Ops.Exp (Mean * (Scratch (Re0 + K) - 1.0));
         Pair := Ops.Sin_Cos (Mean * Scratch (Im0 + K));
         Scratch (Re0 + K) := Mag * Pair.Cos;
         Scratch (Im0 + K) := Mag * Pair.Sin;
      end loop;
      Fft (Scratch, Re0, Im0, M, True);
      Scal := 1.0 / Ops.From_F64 (Long_Float (M));
      for K in 0 .. Output'Length - 1 loop
         Output (Output'First + K) :=
           Scratch (Re0 + K)
           * Scal
           * Ops.Exp (Ops.From_F64 (Rate * Long_Float (K)));
      end loop;
   end Compound_Poisson;

   procedure Compound_Poisson_Panjer
     (Mean   : Real;
      Single : Kinds.Real_List;
      Output : in out Kinds.Real_List;
      Error  : out Error_Value)
   is
      O0  : constant Natural := Output'First;
      S0  : constant Natural := Single'First;
      Acc : Real;
   begin
      Check (Mean, Single, Output'Length, Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Output (O0) := Ops.Exp (Mean * (Single (S0) - 1.0));
      for K in 1 .. Output'Length - 1 loop
         Acc := 0.0;
         for J in 1 .. Natural'Min (Single'Length - 1, K) loop
            Acc := Acc + Real (J) * Single (S0 + J) * Output (O0 + K - J);
         end loop;
         Output (O0 + K) := Mean / Real (K) * Acc;
      end loop;
   end Compound_Poisson_Panjer;

   procedure Check_Std
     (Single     : Kinds.Real_List;
      Std_Mean   : Real;
      Std_Single : Kinds.Real_List;
      Out_Len    : Natural;
      Std_Len    : Natural;
      Error      : out Error_Value);
   --  The checks of the uncertainties of compound_poisson_u.

   procedure Check_Std
     (Single     : Kinds.Real_List;
      Std_Mean   : Real;
      Std_Single : Kinds.Real_List;
      Out_Len    : Natural;
      Std_Len    : Natural;
      Error      : out Error_Value) is
   begin
      Error := (Kind => Ok);
      if not (Valid (Std_Mean) and then (for all S of Std_Single => Valid (S)))
      then
         Error :=
           Invalid_Input_Error ("std_dev", "must be finite and not negative");
      elsif Std_Single'Length /= Single'Length and then Std_Single'Length /= 1
      then
         Error := Length_Error ("std_dev", Single'Length, Std_Single'Length);
      elsif Std_Len < Out_Len then
         Error := Length_Error ("out_std_dev", Out_Len, Std_Len);
      end if;
   end Check_Std;

   procedure Compound_Poisson_U
     (Mean       : Real;
      Single     : Kinds.Real_List;
      Std_Mean   : Real;
      Std_Single : Kinds.Real_List;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value)
   is
      O0     : constant Natural := Output'First;
      S0     : constant Natural := Single'First;
      D0     : constant Natural := Std_Single'First;
      D_Mean : Real;
      Var    : Real;
      G      : Real;
      S      : Real;
      D      : Real;
      Dm     : Real;
   begin
      Check (Mean, Single, Output'Length, Error);
      if Error.Kind = Ok then
         Check_Std
           (Single,
            Std_Mean,
            Std_Single,
            Output'Length,
            Output_Std'Length,
            Error);
      end if;
      if Error.Kind = Ok then
         Compound_Poisson (Mean, Single, Output, Scratch, Error);
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      for K in 0 .. Output'Length - 1 loop
         --  Derivative with the mean: sum of single_j g_(k-j), minus g_k.
         D_Mean := -Output (O0 + K);
         Var := 0.0;
         for J in 0 .. Natural'Min (Single'Length - 1, K) loop
            G := Output (O0 + K - J);
            D_Mean := D_Mean + Single (S0 + J) * G;
            S := Std_Single (D0 + (if J < Std_Single'Length then J else 0));
            D := Mean * G * S;
            Var := Var + D * D;
         end loop;
         Dm := D_Mean * Std_Mean;
         Output_Std (Output_Std'First + K) := Ops.Sqrt (Var + Dm * Dm);
      end loop;
   end Compound_Poisson_U;
end Ricemath_Hep_Spectral.Pileup;
