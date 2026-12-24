with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Smear
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);

   Twiddles : constant := 64;
   --  The most twiddles that one stage keeps on the stack.

   Max_Len : constant := 2**30;
   --  The largest padded length.

   Tau : constant Long_Float := 6.283185307179586;
   --  2 pi as the Rust f64 constant.

   type Word is mod 2**32;

   type Kernel_Kind is (Gauss, Table);

   Empty : constant Kinds.Real_List (1 .. 0) := [];

   procedure Swap (Data : in out Kinds.Real_List; A, B : Natural);

   procedure Swap (Data : in out Kinds.Real_List; A, B : Natural) is
      Tmp : constant Real := Data (A);
   begin
      Data (A) := Data (B);
      Data (B) := Tmp;
   end Swap;

   procedure Fft
     (Data    : in out Kinds.Real_List;
      Re0     : Natural;
      Im0     : Natural;
      M       : Natural;
      Inverse : Boolean);

   procedure Fft
     (Data    : in out Kinds.Real_List;
      Re0     : Natural;
      Im0     : Natural;
      M       : Natural;
      Inverse : Boolean)
   is
      --  In-place FFT of a power-of-two length M. The inverse is not scaled.
      Sign    : constant Long_Float := (if Inverse then 1.0 else -1.0);
      J       : Word := 0;
      Bit     : Word;
      Len     : Natural := 2;
      Half    : Natural;
      First   : Natural;
      Count   : Natural;
      Block   : Natural;
      type Twiddle_Table is array (0 .. Twiddles - 1) of Ops.Pair;
      Twiddle : Twiddle_Table;
      X, Y    : Natural;
      Tr, Ti  : Real;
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
                  Tr :=
                    Data (Re0 + Y)
                    * Twiddle (Q).Cos
                    - Data (Im0 + Y) * Twiddle (Q).Sin;
                  Ti :=
                    Data (Re0 + Y)
                    * Twiddle (Q).Sin
                    + Data (Im0 + Y) * Twiddle (Q).Cos;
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

   procedure Multiply
     (Data : in out Kinds.Real_List; A_Re, A_Im, B_Re, B_Im, M : Natural);

   procedure Multiply
     (Data : in out Kinds.Real_List; A_Re, A_Im, B_Re, B_Im, M : Natural)
   is
      --  a = a * b for complex spectra.
      R : Real;
   begin
      for I in 0 .. M - 1 loop
         R :=
           Data (A_Re + I)
           * Data (B_Re + I)
           - Data (A_Im + I) * Data (B_Im + I);
         Data (A_Im + I) :=
           Data (A_Re + I)
           * Data (B_Im + I)
           + Data (A_Im + I) * Data (B_Re + I);
         Data (A_Re + I) := R;
      end loop;
   end Multiply;

   function Check_Samples
     (Name : String; V : Kinds.Real_List) return Error_Value;

   function Check_Samples
     (Name : String; V : Kinds.Real_List) return Error_Value is
   begin
      if V'Length = 0 then
         return Length_Error (Name, 1, 0);
      end if;
      for X of V loop
         if not Ops.Is_Finite (X) then
            return Invalid_Input_Error (Name, "must be finite");
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Samples;

   function Check_Std (S : Kinds.Real_List; N : Natural) return Error_Value;

   function Check_Std (S : Kinds.Real_List; N : Natural) return Error_Value is
   begin
      if S'Length /= N and S'Length /= 1 then
         return Length_Error ("std_dev", N, S'Length);
      end if;
      for V of S loop
         if not (Ops.Is_Finite (V) and then V >= 0.0) then
            return
              Invalid_Input_Error
                ("std_dev", "must be finite and not negative");
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Std;

   procedure Padded
     (Need : Long_Float; M : out Natural; Error : out Error_Value);

   procedure Padded
     (Need : Long_Float; M : out Natural; Error : out Error_Value) is
   begin
      Error := (Kind => Ok);
      M := 2;
      while Long_Float (M) < Need loop
         if M > Max_Len / 2 then
            Error := Overflow_Error ("smear");
            return;
         end if;
         M := M * 2;
      end loop;
   end Padded;

   procedure Gauss_Len
     (N          : Natural;
      Step       : Real;
      Resolution : Real;
      M          : out Natural;
      Error      : out Error_Value);

   procedure Gauss_Len
     (N          : Natural;
      Step       : Real;
      Resolution : Real;
      M          : out Natural;
      Error      : out Error_Value) is
   begin
      M := 0;
      if not (Ops.Is_Finite (Step) and then Step > 0.0) then
         Error := Invalid_Input_Error ("step", "must be finite and positive");
      elsif not (Ops.Is_Finite (Resolution) and then Resolution >= 0.0) then
         Error :=
           Invalid_Input_Error
             ("resolution", "must be finite and not negative");
      else
         Padded
           (Long_Float (N)
            + 16.0 * Ops.To_F64 (Resolution) / Ops.To_F64 (Step),
            M,
            Error);
      end if;
   end Gauss_Len;

   procedure Smear_Scratch_Len
     (N          : Natural;
      Step       : Real;
      Resolution : Real;
      Length     : out Natural;
      Error      : out Error_Value)
   is
      M : Natural;
   begin
      Gauss_Len (N, Step, Resolution, M, Error);
      Length := (if Error.Kind = Ok then 4 * M else 0);
   end Smear_Scratch_Len;

   procedure Smear_Kernel_Scratch_Len
     (N          : Natural;
      Kernel_Len : Natural;
      Length     : out Natural;
      Error      : out Error_Value)
   is
      M : Natural;
   begin
      Padded (Long_Float (N) + Long_Float (Kernel_Len), M, Error);
      Length := (if Error.Kind = Ok then 4 * M else 0);
   end Smear_Kernel_Scratch_Len;

   procedure Gauss_Spectrum
     (Data  : in out Kinds.Real_List;
      Re0   : Natural;
      M     : Natural;
      Step  : Real;
      Sigma : Real);

   procedure Gauss_Spectrum
     (Data  : in out Kinds.Real_List;
      Re0   : Natural;
      M     : Natural;
      Step  : Real;
      Sigma : Real)
   is
      --  exp (-(k sigma)^2 / 2) at each frequency of the padded grid.
      W      : constant Real :=
        Ops.From_F64 (Tau) / (Ops.From_F64 (Long_Float (M)) * Step);
      Signed : Natural;
      K      : Real;
   begin
      for Q in 0 .. M - 1 loop
         Signed := (if Q <= M / 2 then Q else M - Q);
         K := W * Ops.From_F64 (Long_Float (Signed)) * Sigma;
         Data (Re0 + Q) := Ops.Exp (-(K * K) / Ops.From_F64 (2.0));
      end loop;
   end Gauss_Spectrum;

   procedure Variance
     (Data   : in out Kinds.Real_List;
      B      : Natural;
      M      : Natural;
      S      : Kinds.Real_List;
      Output : in out Kinds.Real_List;
      Scale  : Real);

   procedure Variance
     (Data   : in out Kinds.Real_List;
      B      : Natural;
      M      : Natural;
      S      : Kinds.Real_List;
      Output : in out Kinds.Real_List;
      Scale  : Real)
   is
      --  The root of the convolution of the squared kernel with the squared
      --  std_dev. The kernel spectrum is in blocks 2 and 3.
      Dre : constant Natural := B;
      Dim : constant Natural := B + M;
      Kre : constant Natural := B + 2 * M;
      Kim : constant Natural := B + 3 * M;
      V   : Real;
      Var : Real;
   begin
      for I in 0 .. M - 1 loop
         Data (Dre + I) := Data (Kre + I);
         Data (Dim + I) := Data (Kim + I);
      end loop;
      Fft (Data, Dre, Dim, M, True);
      for I in 0 .. M - 1 loop
         Data (Dre + I) := Data (Dre + I) * Data (Dre + I) * Scale * Scale;
         Data (Dim + I) := 0.0;
      end loop;
      Fft (Data, Dre, Dim, M, False);
      for I in 0 .. M - 1 loop
         Data (Kre + I) := 0.0;
         Data (Kim + I) := 0.0;
      end loop;
      for J in 0 .. Output'Length - 1 loop
         V := (if S'Length = 1 then S (S'First) else S (S'First + J));
         Data (Kre + J) := V * V;
      end loop;
      Fft (Data, Kre, Kim, M, False);
      Multiply (Data, Kre, Kim, Dre, Dim, M);
      Fft (Data, Kre, Kim, M, True);
      for I in 0 .. Output'Length - 1 loop
         Var := Data (Kre + I) * Scale;
         Output (Output'First + I) :=
           (if Var > 0.0 then Ops.Sqrt (Var) else 0.0);
      end loop;
   end Variance;

   procedure Check_All
     (Density : Kinds.Real_List;
      Std_Dev : Kinds.Real_List;
      Has_Std : Boolean;
      Mode    : Kernel_Kind;
      Step    : Real;
      Sigma   : Real;
      Kernel  : Kinds.Real_List;
      Out_Len : Natural;
      Std_Len : Natural;
      Scratch : Natural;
      M       : out Natural;
      Error   : out Error_Value);

   procedure Check_All
     (Density : Kinds.Real_List;
      Std_Dev : Kinds.Real_List;
      Has_Std : Boolean;
      Mode    : Kernel_Kind;
      Step    : Real;
      Sigma   : Real;
      Kernel  : Kinds.Real_List;
      Out_Len : Natural;
      Std_Len : Natural;
      Scratch : Natural;
      M       : out Natural;
      Error   : out Error_Value)
   is
      --  Every check, in the order of the Rust function.
      N : constant Natural := Density'Length;
   begin
      M := 0;
      Error := Check_Samples ("density", Density);
      if Error.Kind /= Ok then
         return;
      end if;
      if Mode = Gauss then
         Gauss_Len (N, Step, Sigma, M, Error);
      else
         Error := Check_Samples ("kernel", Kernel);
         if Error.Kind /= Ok then
            return;
         end if;
         if Kernel'Length mod 2 = 0 then
            Error := Invalid_Input_Error ("kernel", "must have an odd length");
            return;
         end if;
         Padded (Long_Float (N) + Long_Float (Kernel'Length), M, Error);
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      if Has_Std then
         Error := Check_Std (Std_Dev, N);
         if Error.Kind /= Ok then
            return;
         end if;
      end if;
      if Out_Len < N then
         Error := Length_Error ("out", N, Out_Len);
      elsif Has_Std and then Std_Len < N then
         Error := Length_Error ("out_std_dev", N, Std_Len);
      elsif Scratch < 4 * M then
         Error := Length_Error ("scratch", 4 * M, Scratch);
      end if;
   end Check_All;

   procedure Run
     (Density    : Kinds.Real_List;
      Std_Dev    : Kinds.Real_List;
      Has_Std    : Boolean;
      Mode       : Kernel_Kind;
      Step       : Real;
      Sigma      : Real;
      Kernel     : Kinds.Real_List;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value);

   procedure Run
     (Density    : Kinds.Real_List;
      Std_Dev    : Kinds.Real_List;
      Has_Std    : Boolean;
      Mode       : Kernel_Kind;
      Step       : Real;
      Sigma      : Real;
      Kernel     : Kinds.Real_List;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value)
   is
      N     : constant Natural := Density'Length;
      M     : Natural;
      B     : constant Natural := Scratch'First;
      Dre   : constant Natural := B;
      Dim   : Natural;
      Kre   : Natural;
      Kim   : Natural;
      Scale : Real;
      C     : Natural;
      At_I  : Natural;
   begin
      Check_All
        (Density,
         Std_Dev,
         Has_Std,
         Mode,
         Step,
         Sigma,
         Kernel,
         Output'Length,
         Output_Std'Length,
         Scratch'Length,
         M,
         Error);
      if Error.Kind /= Ok then
         return;
      end if;
      Dim := B + M;
      Kre := B + 2 * M;
      Kim := B + 3 * M;
      for I in 0 .. M - 1 loop
         Scratch (Kre + I) := 0.0;
         Scratch (Kim + I) := 0.0;
      end loop;
      if Mode = Gauss then
         Gauss_Spectrum (Scratch, Kre, M, Step, Sigma);
      else
         C := Kernel'Length / 2;
         for I in 0 .. Kernel'Length - 1 loop
            At_I := (if I >= C then I - C else M + I - C);
            if At_I < M then
               Scratch (Kre + At_I) := Kernel (Kernel'First + I);
            end if;
         end loop;
         Fft (Scratch, Kre, Kim, M, False);
      end if;
      Scale := 1.0 / Ops.From_F64 (Long_Float (M));
      for I in 0 .. M - 1 loop
         Scratch (Dim + I) := 0.0;
         Scratch (Dre + I) :=
           (if I < N then Density (Density'First + I) else 0.0);
      end loop;
      Fft (Scratch, Dre, Dim, M, False);
      Multiply (Scratch, Dre, Dim, Kre, Kim, M);
      Fft (Scratch, Dre, Dim, M, True);
      for I in 0 .. N - 1 loop
         Output (Output'First + I) := Scratch (Dre + I) * Scale;
      end loop;
      if Has_Std then
         declare
            Part : Kinds.Real_List (1 .. N) := [others => 0.0];
         begin
            Variance (Scratch, B, M, Std_Dev, Part, Scale);
            for I in 0 .. N - 1 loop
               Output_Std (Output_Std'First + I) := Part (1 + I);
            end loop;
         end;
      end if;
   end Run;

   procedure Smear
     (Density    : Kinds.Real_List;
      Step       : Real;
      Resolution : Real;
      Output     : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value)
   is
      Unused : Kinds.Real_List (1 .. 0) := [];
   begin
      Run
        (Density,
         Empty,
         False,
         Gauss,
         Step,
         Resolution,
         Empty,
         Output,
         Unused,
         Scratch,
         Error);
   end Smear;

   procedure Smear_Kernel
     (Density : Kinds.Real_List;
      Kernel  : Kinds.Real_List;
      Output  : in out Kinds.Real_List;
      Scratch : in out Kinds.Real_List;
      Error   : out Error_Value)
   is
      Unused : Kinds.Real_List (1 .. 0) := [];
   begin
      Run
        (Density,
         Empty,
         False,
         Table,
         1.0,
         0.0,
         Kernel,
         Output,
         Unused,
         Scratch,
         Error);
   end Smear_Kernel;

   procedure Smear_U
     (Density    : Kinds.Real_List;
      Std_Dev    : Kinds.Real_List;
      Step       : Real;
      Resolution : Real;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value) is
   begin
      Run
        (Density,
         Std_Dev,
         True,
         Gauss,
         Step,
         Resolution,
         Empty,
         Output,
         Output_Std,
         Scratch,
         Error);
   end Smear_U;

   procedure Smear_Kernel_U
     (Density    : Kinds.Real_List;
      Std_Dev    : Kinds.Real_List;
      Kernel     : Kinds.Real_List;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Scratch    : in out Kinds.Real_List;
      Error      : out Error_Value) is
   begin
      Run
        (Density,
         Std_Dev,
         True,
         Table,
         1.0,
         0.0,
         Kernel,
         Output,
         Output_Std,
         Scratch,
         Error);
   end Smear_Kernel_U;
end Ricemath_Hep_Spectral.Smear;
