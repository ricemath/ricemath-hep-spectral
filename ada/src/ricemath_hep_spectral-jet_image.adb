with Ricemath_Hep_Spectral.Filter_Support;
with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Jet_Image
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);
   package Support is new Ricemath_Hep_Spectral.Filter_Support (Real, Kinds);

   procedure Check
     (Image       : Kinds.Real_List;
      Rows, Cols  : Natural;
      Kernel      : Kinds.Real_List;
      Kernel_Rows : Natural;
      Kernel_Cols : Natural;
      Error       : out Error_Value);
   --  The checks of an image and its kernel, in the Rust order.

   procedure Check
     (Image       : Kinds.Real_List;
      Rows, Cols  : Natural;
      Kernel      : Kinds.Real_List;
      Kernel_Rows : Natural;
      Kernel_Cols : Natural;
      Error       : out Error_Value)
   is
      Pixels : constant Long_Long_Integer :=
        Long_Long_Integer (Rows) * Long_Long_Integer (Cols);
      Taps   : constant Long_Long_Integer :=
        Long_Long_Integer (Kernel_Rows) * Long_Long_Integer (Kernel_Cols);
   begin
      Error := (Kind => Ok);
      if Rows = 0 or else Cols = 0 then
         Error := Invalid_Input_Error ("shape", "must not be 0");
      elsif Kernel_Rows = 0
        or else Kernel_Cols = 0
        or else Kernel_Rows mod 2 = 0
        or else Kernel_Cols mod 2 = 0
      then
         Error :=
           Invalid_Input_Error ("kernel_shape", "must be odd in both sizes");
      elsif Pixels > Long_Long_Integer (Natural'Last) then
         Error := Invalid_Input_Error ("shape", "is too large");
      elsif Taps > Long_Long_Integer (Natural'Last) then
         Error := Invalid_Input_Error ("kernel_shape", "is too large");
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check
             ("image", Image'Length, Natural (Pixels), True);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check
             ("kernel", Kernel'Length, Natural (Taps), True);
      end if;
      if Error.Kind = Ok then
         Error := Support.Finite_Check ("image", Image);
      end if;
      if Error.Kind = Ok then
         Error := Support.Finite_Check ("kernel", Kernel);
      end if;
   end Check;

   generic
      with function Src (K : Natural) return Real;
      with function Weight (K : Natural) return Real;
   procedure Apply
     (Rows, Cols   : Natural;
      A, B         : Natural;
      Output       : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List);
   --  Writes out (i, j) = sum over p, q of weight (p, q) * src (i - (p -
   --  a/2), j - (q - b/2)), with zeros outside in eta and a wrap in phi.
   --  Scratch holds one output row at a time.

   procedure Apply
     (Rows, Cols   : Natural;
      A, B         : Natural;
      Output       : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List)
   is
      H   : constant Natural := A / 2;
      W   : constant Natural := B / 2;
      Sum : Real;
      R   : Integer;
      C   : Natural;
   begin
      for I in 0 .. Rows - 1 loop
         for J in 0 .. Cols - 1 loop
            Sum := 0.0;
            for P in 0 .. A - 1 loop
               R := I + H - P;
               if R in 0 .. Rows - 1 then
                  for Q in 0 .. B - 1 loop
                     C := ((J + W) mod Cols + Cols - Q mod Cols) mod Cols;
                     Sum := Sum + Weight (P * B + Q) * Src (R * Cols + C);
                  end loop;
               end if;
            end loop;
            Scratch (Scratch'First + J) := Sum;
         end loop;
         for J in 0 .. Cols - 1 loop
            Output (Output'First + I * Cols + J) :=
              Scratch (Scratch'First + J);
         end loop;
      end loop;
   end Apply;

   function Finite_Output
     (Output : Kinds.Real_List; N : Natural; Function_Name : String)
      return Error_Value;
   --  Overflow error when one of the first N values is not finite.

   function Finite_Output
     (Output : Kinds.Real_List; N : Natural; Function_Name : String)
      return Error_Value is
   begin
      for K in 0 .. N - 1 loop
         if not Ops.Is_Finite (Output (Output'First + K)) then
            return Overflow_Error (Function_Name);
         end if;
      end loop;
      return (Kind => Ok);
   end Finite_Output;

   procedure Jet_Image_Filter
     (Image        : Kinds.Real_List;
      Rows         : Natural;
      Cols         : Natural;
      Kernel       : Kinds.Real_List;
      Kernel_Rows  : Natural;
      Kernel_Cols  : Natural;
      Output       : in out Kinds.Real_List;
      Scratch      : in out Kinds.Real_List;
      Error        : out Error_Value)
   is
      function Pixel (K : Natural) return Real
      is (Image (Image'First + K));

      function Tap (K : Natural) return Real
      is (Kernel (Kernel'First + K));

      procedure Run is new Apply (Pixel, Tap);
   begin
      Check (Image, Rows, Cols, Kernel, Kernel_Rows, Kernel_Cols, Error);
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check ("out", Output'Length, Rows * Cols, False);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check ("scratch", Scratch'Length, Cols, False);
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      Run (Rows, Cols, Kernel_Rows, Kernel_Cols, Output, Scratch);
      Error := Finite_Output (Output, Rows * Cols, "jet_image_filter");
   end Jet_Image_Filter;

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
      Error        : out Error_Value)
   is
      function Pixel (K : Natural) return Real
      is (Image (Image'First + K));

      function Tap (K : Natural) return Real
      is (Kernel (Kernel'First + K));

      function Deviation (K : Natural) return Real
      is (Std_Dev (Std_Dev'First + (if Std_Dev'Length = 1 then 0 else K)));

      function Variance (K : Natural) return Real
      is (Deviation (K) * Deviation (K));

      function Square (K : Natural) return Real
      is (Tap (K) * Tap (K));

      procedure Run is new Apply (Pixel, Tap);
      procedure Run_Variance is new Apply (Variance, Square);

      N        : constant Natural := Rows * Cols;
      Overflow : Boolean := False;
   begin
      Check (Image, Rows, Cols, Kernel, Kernel_Rows, Kernel_Cols, Error);
      if Error.Kind = Ok then
         Error := Support.Deviations_Check (Std_Dev, N);
      end if;
      if Error.Kind = Ok then
         Error := Support.Length_Check ("out", Output'Length, N, False);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check ("out_std_dev", Output_Std'Length, N, False);
      end if;
      if Error.Kind = Ok then
         Error :=
           Support.Length_Check ("scratch", Scratch'Length, Cols, False);
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      --  The variance first: an overflow leaves Output unchanged.
      Run_Variance (Rows, Cols, Kernel_Rows, Kernel_Cols, Output_Std, Scratch);
      for K in 0 .. N - 1 loop
         declare
            V : Real renames Output_Std (Output_Std'First + K);
         begin
            Overflow := Overflow or else not Ops.Is_Finite (V);
            V := Ops.Sqrt (V);
         end;
      end loop;
      if Overflow then
         Error := Overflow_Error ("jet_image_filter_u");
         return;
      end if;
      Run (Rows, Cols, Kernel_Rows, Kernel_Cols, Output, Scratch);
      Error := Finite_Output (Output, N, "jet_image_filter_u");
   end Jet_Image_Filter_U;

   function Vector_Length (P : Kinds.Vector3) return Real
   is (Ops.Hypot (Ops.Hypot (P (1), P (2)), P (3)));
   --  The size of a vector, with no overflow on the way.

   function Cosine (P, Q : Kinds.Vector3) return Real;
   --  The cosine of the angle between two vectors that are not zero.

   function Cosine (P, Q : Kinds.Vector3) return Real is
      A   : constant Real := Vector_Length (P);
      B   : constant Real := Vector_Length (Q);
      Sum : Real := 0.0;
   begin
      for K in P'Range loop
         Sum := Sum + (P (K) / A) * (Q (K) / B);
      end loop;
      if Sum > 1.0 then
         return 1.0;
      elsif Sum < -1.0 then
         return -1.0;
      end if;
      return Sum;
   end Cosine;

   procedure Legendre (L : Natural; X : Real; Value, Slope : out Real);
   --  P_l (x) and its derivative.

   procedure Legendre (L : Natural; X : Real; Value, Slope : out Real) is
      Before   : Real := 0.0;
      P        : Real := 1.0;
      D_Before : Real := 0.0;
      D        : Real := 0.0;
      K        : Real;
      Next     : Real;
      D_Next   : Real;
   begin
      for Index in 0 .. L - 1 loop
         K := Real (Index);
         Next := ((K + K + 1.0) * X * P - K * Before) / (K + 1.0);
         D_Next := D_Before + (K + K + 1.0) * P;
         Before := P;
         P := Next;
         D_Before := D;
         D := D_Next;
      end loop;
      Value := P;
      Slope := D;
   end Legendre;

   function Gradient
     (Momenta : Kinds.Momentum_List;
      I       : Positive;
      L       : Natural;
      H       : Real;
      Total   : Real) return Kinds.Vector3;
   --  The derivative of H_l with respect to the components of momentum I.

   function Gradient
     (Momenta : Kinds.Momentum_List;
      I       : Positive;
      L       : Natural;
      H       : Real;
      Total   : Real) return Kinds.Vector3
   is
      P     : constant Kinds.Vector3 := Momenta (I);
      M     : constant Real := Vector_Length (P);
      U     : Kinds.Vector3;
      V     : Kinds.Vector3;
      D     : Kinds.Vector3;
      G     : Kinds.Vector3;
      Mj    : Real;
      C     : Real;
      Value : Real;
      Slope : Real;
      S2    : constant Real := Total * Total;
   begin
      if M <= 0.0 then
         return [others => 0.0];
      end if;
      for K in 1 .. 3 loop
         U (K) := P (K) / M;
         --  dN/dp_i: the diagonal term gives 2 m_i u_i; each pair (i, j)
         --  gives two equal terms.
         D (K) := 2.0 * M * U (K);
      end loop;
      for J in Momenta'Range loop
         Mj := Vector_Length (Momenta (J));
         if J /= I and then Mj > 0.0 then
            C := Cosine (P, Momenta (J));
            Legendre (L, C, Value, Slope);
            for K in 1 .. 3 loop
               V (K) := Momenta (J) (K) / Mj;
               D (K) :=
                 D (K)
                 + 2.0 * Mj * (U (K) * Value + Slope * (V (K) - C * U (K)));
            end loop;
         end if;
      end loop;
      --  dH/dp = (dN - 2 H S u) / S^2
      for K in 1 .. 3 loop
         G (K) := (D (K) - 2.0 * H * Total * U (K)) / S2;
      end loop;
      return G;
   end Gradient;

   procedure Check_U
     (Momenta    : Kinds.Momentum_List;
      Std_Dev    : Kinds.Momentum_List;
      Out_Len    : Natural;
      Std_Len    : Natural;
      Error      : out Error_Value);
   --  The checks of fox_wolfram_u before the moments.

   procedure Check_U
     (Momenta    : Kinds.Momentum_List;
      Std_Dev    : Kinds.Momentum_List;
      Out_Len    : Natural;
      Std_Len    : Natural;
      Error      : out Error_Value) is
   begin
      Error := (Kind => Ok);
      if Std_Dev'Length /= 1 and then Std_Dev'Length /= Momenta'Length then
         Error := Length_Error ("std_dev", Momenta'Length, Std_Dev'Length);
         return;
      end if;
      for Item of Std_Dev loop
         for V of Item loop
            if not (Ops.Is_Finite (V) and then V >= 0.0) then
               Error :=
                 Invalid_Input_Error
                   ("std_dev", "must be finite and not negative");
               return;
            end if;
         end loop;
      end loop;
      if Std_Len < Out_Len then
         Error := Length_Error ("out_std_dev", Out_Len, Std_Len);
      end if;
   end Check_U;

   procedure Fox_Wolfram_U
     (Momenta    : Kinds.Momentum_List;
      Std_Dev    : Kinds.Momentum_List;
      Output     : in out Kinds.Real_List;
      Output_Std : in out Kinds.Real_List;
      Error      : out Error_Value)
   is
      Total    : Real := 0.0;
      Sum      : Real;
      G        : Kinds.Vector3;
      S        : Kinds.Vector3;
      Overflow : Boolean := False;
      Count    : constant Natural := Output'Length;
   begin
      Check_U (Momenta, Std_Dev, Count, Output_Std'Length, Error);
      if Error.Kind = Ok then
         Fox.Fox_Wolfram (Momenta, Output, Error);
      end if;
      if Error.Kind /= Ok then
         return;
      end if;
      for P of Momenta loop
         Total := Total + Vector_Length (P);
      end loop;
      for L in 0 .. Count - 1 loop
         Sum := 0.0;
         for I in Momenta'Range loop
            G := Gradient (Momenta, I, L, Output (Output'First + L), Total);
            S :=
              Std_Dev
                (Std_Dev'First
                 + (if Std_Dev'Length = 1 then 0 else I - Momenta'First));
            for K in 1 .. 3 loop
               Sum := Sum + (G (K) * S (K)) * (G (K) * S (K));
            end loop;
         end loop;
         Overflow := Overflow or else not Ops.Is_Finite (Sum);
         Output_Std (Output_Std'First + L) := Ops.Sqrt (Sum);
      end loop;
      if Overflow then
         Error := Overflow_Error ("fox_wolfram_u");
      end if;
   end Fox_Wolfram_U;
end Ricemath_Hep_Spectral.Jet_Image;
