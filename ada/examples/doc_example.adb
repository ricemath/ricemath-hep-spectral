--  example: Setup
with Ada.Long_Float_Text_IO;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ricemath_Hep_Spectral.Energy_Loss;
with Ricemath_Hep_Spectral.Event_Shapes;
with Ricemath_Hep_Spectral.Fox_Wolfram;
with Ricemath_Hep_Spectral.Inversion;
with Ricemath_Hep_Spectral.Jet_Image;
with Ricemath_Hep_Spectral.Pileup;
with Ricemath_Hep_Spectral.Pulse;
with Ricemath_Hep_Spectral.Smear;
with Ricemath_Hep_Spectral.Transverse;
with Ricemath_Hep_Spectral.Tune;
with Ricemath_Hep_Spectral.Types;
with Ricemath_Hep_Spectral.Waveform;

package body Doc_Example is
   use Ada.Text_IO;
   use Ricemath_Hep_Spectral;

   package Kinds is new Ricemath_Hep_Spectral.Types (Long_Float);
   package Loss is new Ricemath_Hep_Spectral.Energy_Loss (Long_Float, Kinds);
   package Shapes is new Ricemath_Hep_Spectral.Event_Shapes (Long_Float, Kinds);
   package Fox is new Ricemath_Hep_Spectral.Fox_Wolfram (Long_Float, Kinds);
   package Inv is new Ricemath_Hep_Spectral.Inversion (Long_Float, Kinds);
   package Jet is new Ricemath_Hep_Spectral.Jet_Image (Long_Float, Kinds, Fox);
   package Pile is new Ricemath_Hep_Spectral.Pileup (Long_Float, Kinds);
   package Pul is new Ricemath_Hep_Spectral.Pulse (Long_Float, Kinds);
   package Sm is new Ricemath_Hep_Spectral.Smear (Long_Float, Kinds);
   package Tv is new Ricemath_Hep_Spectral.Transverse (Long_Float, Kinds);
   package Tn is new Ricemath_Hep_Spectral.Tune (Long_Float, Kinds);
   package Wf is new Ricemath_Hep_Spectral.Waveform (Long_Float, Kinds);

   procedure Show (Label : String; Item : Long_Float) is
   begin
      Put (Label & ": ");
      Ada.Long_Float_Text_IO.Put (Item, Fore => 1, Aft => 8, Exp => 0);
      New_Line;
   end Show;

   function Failed (Error : Error_Value) return Boolean is
   begin
      if Error.Kind = Ok then
         return False;
      end if;
      Put_Line ("error: " & Message (Error));
      return True;
   end Failed;
   --  end example

   --  example: Pdf
   procedure Example_Pdf is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Pdf (-3.0, P);
   begin
      if not Failed (R.Error) then
         Show ("density at -3", R.Value);
      end if;
   end Example_Pdf;
   --  end example

   --  example: Cdf
   procedure Example_Cdf is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Cdf (-3.0, P);
   begin
      if not Failed (R.Error) then
         Show ("probability below -3", R.Value);
      end if;
   end Example_Cdf;
   --  end example

   --  example: Pdf_U
   procedure Example_Pdf_U is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      S : constant Kinds.Langaus := (Location => 0.1, Width => 0.05, Sigma => 0.0);
      R : constant Kinds.Pair_Result := Loss.Pdf_U (-3.0, P, S);
   begin
      if not Failed (R.Error) then
         Show ("density", R.Value);
         Show ("uncertainty", R.Uncertainty);
      end if;
   end Example_Pdf_U;
   --  end example

   --  example: Cdf_U
   procedure Example_Cdf_U is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      S : constant Kinds.Langaus := (Location => 0.1, Width => 0.05, Sigma => 0.0);
      R : constant Kinds.Pair_Result := Loss.Cdf_U (-3.0, P, S);
   begin
      if not Failed (R.Error) then
         Show ("probability", R.Value);
         Show ("uncertainty", R.Uncertainty);
      end if;
   end Example_Cdf_U;
   --  end example

   --  example: Mode
   procedure Example_Mode is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Mode (P);
   begin
      if not Failed (R.Error) then
         Show ("most probable value", R.Value);
      end if;
   end Example_Mode;
   --  end example

   function Normal_Phi (T : Long_Float) return Kinds.Phi_Value is
     ((Re => Ada.Numerics.Long_Elementary_Functions.Exp (-T * T / 2.0), Im => 0.0));

   function Normal_Density (B : Long_Float) return Long_Float is
     (Ada.Numerics.Long_Elementary_Functions.Exp (-B * B / 2.0));

   --  example: Density_At
   procedure Example_Density_At is
      Limits : constant Kinds.Inversion_Limits :=
        (Tolerance => 1.0E-10, T_Max => 40.0, Max_Panels => 200);
      R      : constant Kinds.Inverted_Result := Inv.Density_At (Normal_Phi'Access, 0.0, Limits);
   begin
      if not Failed (R.Error) then
         Show ("density at 0", R.Item.Value);
         Put_Line ("error estimate below 1e-8: " & Boolean'Image (R.Item.Error < 1.0E-8));
      end if;
   end Example_Density_At;
   --  end example

   --  example: Distribution_At
   procedure Example_Distribution_At is
      Limits : constant Kinds.Inversion_Limits :=
        (Tolerance => 1.0E-10, T_Max => 40.0, Max_Panels => 200);
      R      : constant Kinds.Inverted_Result :=
        Inv.Distribution_At (Normal_Phi'Access, 1.0, Limits);
   begin
      if not Failed (R.Error) then
         Show ("distribution at 1", R.Item.Value);
      end if;
   end Example_Distribution_At;
   --  end example

   --  example: Fox_Wolfram
   procedure Example_Fox_Wolfram is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
      Moments : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error   : Error_Value;
   begin
      Fox.Fox_Wolfram (Momenta, Moments, Error);
      if not Failed (Error) then
         for K in Moments'Range loop
            Show ("H" & Image (K - 1), Moments (K));
         end loop;
      end if;
   end Example_Fox_Wolfram;
   --  end example

   --  example: Fox_Wolfram_U
   procedure Example_Fox_Wolfram_U is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
      Std_Dev : constant Kinds.Momentum_List := [[0.01, 0.01, 0.01]];
      Moments : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Spread  : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error   : Error_Value;
   begin
      Jet.Fox_Wolfram_U (Momenta, Std_Dev, Moments, Spread, Error);
      if not Failed (Error) then
         for K in Moments'Range loop
            Show ("H" & Image (K - 1), Moments (K));
            Show ("uncertainty", Spread (K));
         end loop;
      end if;
   end Example_Fox_Wolfram_U;
   --  end example

   --  example: Jet_Image_Filter
   procedure Example_Jet_Image_Filter is
      Image_In : constant Kinds.Real_List := [0.0, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0, 0.0];
      Kernel   : constant Kinds.Real_List := [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
      Output   : Kinds.Real_List (1 .. 9) := [others => 0.0];
      Scratch  : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error    : Error_Value;
   begin
      Jet.Jet_Image_Filter (Image_In, 3, 3, Kernel, 3, 3, Output, Scratch, Error);
      if not Failed (Error) then
         Show ("corner pixel", Output (1));
         Show ("centre pixel", Output (5));
      end if;
   end Example_Jet_Image_Filter;
   --  end example

   --  example: Jet_Image_Filter_U
   procedure Example_Jet_Image_Filter_U is
      Image_In   : constant Kinds.Real_List := [0.0, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0, 0.0];
      Std_Dev    : constant Kinds.Real_List := [0.5];
      Kernel     : constant Kinds.Real_List := [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
      Output     : Kinds.Real_List (1 .. 9) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 9) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error      : Error_Value;
   begin
      Jet.Jet_Image_Filter_U
        (Image_In, Std_Dev, 3, 3, Kernel, 3, 3, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("centre pixel", Output (5));
         Show ("uncertainty", Output_Std (5));
      end if;
   end Example_Jet_Image_Filter_U;
   --  end example

   --  example: Compound_Poisson_Scratch_Len
   procedure Example_Compound_Poisson_Scratch_Len is
      Length : Natural;
      Error  : Error_Value;
   begin
      Pile.Compound_Poisson_Scratch_Len (40, 4, Length, Error);
      if not Failed (Error) then
         Put_Line ("scratch length: " & Image (Length));
      end if;
   end Example_Compound_Poisson_Scratch_Len;
   --  end example

   --  example: Compound_Poisson
   procedure Example_Compound_Poisson is
      Single  : constant Kinds.Real_List := [0.0, 0.5, 0.5];
      Output  : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Scratch : Kinds.Real_List (1 .. 64) := [others => 0.0];
      Error   : Error_Value;
   begin
      Pile.Compound_Poisson (1.5, Single, Output, Scratch, Error);
      if not Failed (Error) then
         for K in Output'Range loop
            Show ("P(sum = " & Image (K - 1) & ")", Output (K));
         end loop;
      end if;
   end Example_Compound_Poisson;
   --  end example

   --  example: Compound_Poisson_Panjer
   procedure Example_Compound_Poisson_Panjer is
      Single : constant Kinds.Real_List := [0.0, 0.5, 0.5];
      Output : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Error  : Error_Value;
   begin
      Pile.Compound_Poisson_Panjer (1.5, Single, Output, Error);
      if not Failed (Error) then
         for K in Output'Range loop
            Show ("P(sum = " & Image (K - 1) & ")", Output (K));
         end loop;
      end if;
   end Example_Compound_Poisson_Panjer;
   --  end example

   --  example: Compound_Poisson_U
   procedure Example_Compound_Poisson_U is
      Single     : constant Kinds.Real_List := [0.0, 0.5, 0.5];
      Std_Single : constant Kinds.Real_List := [0.01];
      Output     : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 64) := [others => 0.0];
      Error      : Error_Value;
   begin
      Pile.Compound_Poisson_U (1.5, Single, 0.1, Std_Single, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("P(sum = 2)", Output (3));
         Show ("uncertainty", Output_Std (3));
      end if;
   end Example_Compound_Poisson_U;
   --  end example

   --  example: Optimal_Filter
   procedure Example_Optimal_Filter is
      Pulse      : constant Kinds.Real_List := [0.0, 1.0, 2.0, 1.0];
      Slope      : constant Kinds.Real_List := [1.0, 1.0, 0.0, -1.0];
      Covariance : constant Kinds.Real_List :=
        [1.0, 0.0, 0.0, 0.0,
         0.0, 1.0, 0.0, 0.0,
         0.0, 0.0, 1.0, 0.0,
         0.0, 0.0, 0.0, 1.0];
      A, B       : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Work       : Kinds.Real_List (1 .. 24) := [others => 0.0];
      Var_A, Var_B : Long_Float;
      Error      : Error_Value;
   begin
      Pul.Optimal_Filter (Pulse, Slope, Covariance, A, B, Work, Var_A, Var_B, Error);
      if not Failed (Error) then
         Show ("amplitude weight 3", A (3));
         Show ("variance of amplitude", Var_A);
         Show ("variance of time", Var_B);
      end if;
   end Example_Optimal_Filter;
   --  end example

   --  example: Apply_Filter
   procedure Example_Apply_Filter is
      Samples : constant Kinds.Real_List := [0.0, 1.0, 2.0, 1.0];
      A       : constant Kinds.Real_List := [-0.1, -0.1, 0.3, -0.1];
      B       : constant Kinds.Real_List := [0.5, 0.0, -0.5, 0.0];
      Amplitude, Time : Long_Float;
      Error   : Error_Value;
   begin
      Pul.Apply_Filter (Samples, A, B, Amplitude, Time, Error);
      if not Failed (Error) then
         Show ("amplitude", Amplitude);
         Show ("time", Time);
      end if;
   end Example_Apply_Filter;
   --  end example

   --  example: Apply_Filter_U
   procedure Example_Apply_Filter_U is
      Samples : constant Kinds.Real_List := [0.0, 1.0, 2.0, 1.0];
      A       : constant Kinds.Real_List := [-0.1, -0.1, 0.3, -0.1];
      B       : constant Kinds.Real_List := [0.5, 0.0, -0.5, 0.0];
      Std_Dev : constant Kinds.Real_List := [0.1];
      Amplitude, Time, Amplitude_Std, Time_Std : Long_Float;
      Error   : Error_Value;
   begin
      Pul.Apply_Filter_U (Samples, A, B, Std_Dev, Amplitude, Time, Amplitude_Std, Time_Std, Error);
      if not Failed (Error) then
         Show ("amplitude", Amplitude);
         Show ("amplitude uncertainty", Amplitude_Std);
         Show ("time uncertainty", Time_Std);
      end if;
   end Example_Apply_Filter_U;
   --  end example

   --  example: Smear_Scratch_Len
   procedure Example_Smear_Scratch_Len is
      Length : Natural;
      Error  : Error_Value;
   begin
      Sm.Smear_Scratch_Len (129, 0.25, 0.5, Length, Error);
      if not Failed (Error) then
         Put_Line ("scratch length: " & Image (Length));
      end if;
   end Example_Smear_Scratch_Len;
   --  end example

   --  example: Smear_Kernel_Scratch_Len
   procedure Example_Smear_Kernel_Scratch_Len is
      Length : Natural;
      Error  : Error_Value;
   begin
      Sm.Smear_Kernel_Scratch_Len (16, 3, Length, Error);
      if not Failed (Error) then
         Put_Line ("scratch length: " & Image (Length));
      end if;
   end Example_Smear_Kernel_Scratch_Len;
   --  end example

   --  example: Smear
   procedure Example_Smear is
      Density : constant Kinds.Real_List (1 .. 16) := [8 => 1.0, others => 0.0];
      Output  : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Scratch : Kinds.Real_List (1 .. 256) := [others => 0.0];
      Error   : Error_Value;
   begin
      Sm.Smear (Density, 1.0, 1.0, Output, Scratch, Error);
      if not Failed (Error) then
         Show ("output 8", Output (8));
         Show ("output 9", Output (9));
      end if;
   end Example_Smear;
   --  end example

   --  example: Smear_Kernel
   procedure Example_Smear_Kernel is
      Density : constant Kinds.Real_List (1 .. 16) := [8 => 1.0, others => 0.0];
      Kernel  : constant Kinds.Real_List := [0.25, 0.5, 0.25];
      Output  : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Scratch : Kinds.Real_List (1 .. 256) := [others => 0.0];
      Error   : Error_Value;
   begin
      Sm.Smear_Kernel (Density, Kernel, Output, Scratch, Error);
      if not Failed (Error) then
         Show ("output 7", Output (7));
         Show ("output 8", Output (8));
      end if;
   end Example_Smear_Kernel;
   --  end example

   --  example: Smear_U
   procedure Example_Smear_U is
      Density    : constant Kinds.Real_List (1 .. 16) := [8 => 1.0, others => 0.0];
      Std_Dev    : constant Kinds.Real_List := [0.1];
      Output     : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 256) := [others => 0.0];
      Error      : Error_Value;
   begin
      Sm.Smear_U (Density, Std_Dev, 1.0, 1.0, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("output 8", Output (8));
         Show ("uncertainty", Output_Std (8));
      end if;
   end Example_Smear_U;
   --  end example

   --  example: Smear_Kernel_U
   procedure Example_Smear_Kernel_U is
      Density    : constant Kinds.Real_List (1 .. 16) := [8 => 1.0, others => 0.0];
      Std_Dev    : constant Kinds.Real_List := [0.1];
      Kernel     : constant Kinds.Real_List := [0.25, 0.5, 0.25];
      Output     : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 256) := [others => 0.0];
      Error      : Error_Value;
   begin
      Sm.Smear_Kernel_U (Density, Std_Dev, Kernel, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("output 8", Output (8));
         Show ("uncertainty", Output_Std (8));
      end if;
   end Example_Smear_Kernel_U;
   --  end example

   --  example: Transverse_Momentum
   procedure Example_Transverse_Momentum is
      R : constant Kinds.Inverted_Result :=
        Tv.Transverse_Momentum (Normal_Density'Access, 1.0, 0.001, 4096);
   begin
      if not Failed (R.Error) then
         Show ("transform at q = 1", R.Item.Value);
         Put_Line ("error estimate below 1e-6: " & Boolean'Image (R.Item.Error < 1.0E-6));
      end if;
   end Example_Transverse_Momentum;
   --  end example

   function Sine_Turns return Kinds.Real_List is
      Result : Kinds.Real_List (1 .. 32);
   begin
      for K in Result'Range loop
         Result (K) :=
           Ada.Numerics.Long_Elementary_Functions.Sin (2.0 * 3.14159265358979 * 0.2 * Long_Float (K));
      end loop;
      return Result;
   end Sine_Turns;

   --  example: Beam_Tune
   procedure Example_Beam_Tune is
      Turns : constant Kinds.Real_List := Sine_Turns;
      Work  : Kinds.Real_List (1 .. 32) := [others => 0.0];
      Value : Long_Float;
      Error : Error_Value;
   begin
      Tn.Beam_Tune (Turns, Work, Value, Error);
      if not Failed (Error) then
         Show ("tune", Value);
      end if;
   end Example_Beam_Tune;
   --  end example

   --  example: Beam_Tune_U
   procedure Example_Beam_Tune_U is
      Turns       : constant Kinds.Real_List := Sine_Turns;
      Std_Dev     : constant Kinds.Real_List := [0.01];
      Work        : Kinds.Real_List (1 .. 32) := [others => 0.0];
      Value       : Long_Float;
      Uncertainty : Long_Float;
      Error       : Error_Value;
   begin
      Tn.Beam_Tune_U (Turns, Std_Dev, Work, Value, Uncertainty, Error);
      if not Failed (Error) then
         Show ("tune", Value);
         Show ("uncertainty", Uncertainty);
      end if;
   end Example_Beam_Tune_U;
   --  end example

   --  example: Wiener_Deconvolve
   procedure Example_Wiener_Deconvolve is
      Data     : constant Kinds.Real_List := [0.0, 0.0, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0];
      Response : constant Kinds.Real_List := [1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
      Noise    : constant Kinds.Real_List (1 .. 8) := [others => 0.0001];
      Signal   : constant Kinds.Real_List (1 .. 8) := [others => 1.0];
      Output   : Kinds.Real_List (1 .. 8) := [others => 0.0];
      Scratch  : Kinds.Real_List (1 .. 48) := [others => 0.0];
      Error    : Error_Value;
   begin
      Wf.Wiener_Deconvolve (Data, Response, Noise, Signal, Output, Scratch, Error);
      if not Failed (Error) then
         Show ("output 3", Output (3));
         Show ("output 4", Output (4));
      end if;
   end Example_Wiener_Deconvolve;
   --  end example

   --  example: Wiener_Deconvolve_U
   procedure Example_Wiener_Deconvolve_U is
      Data       : constant Kinds.Real_List := [0.0, 0.0, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0];
      Response   : constant Kinds.Real_List := [1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
      Noise      : constant Kinds.Real_List (1 .. 8) := [others => 0.0001];
      Signal     : constant Kinds.Real_List (1 .. 8) := [others => 1.0];
      Std_Dev    : constant Kinds.Real_List := [0.01];
      Output     : Kinds.Real_List (1 .. 8) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 8) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 48) := [others => 0.0];
      Error      : Error_Value;
   begin
      Wf.Wiener_Deconvolve_U
        (Data, Response, Noise, Signal, Std_Dev, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("output 3", Output (3));
         Show ("uncertainty", Output_Std (3));
      end if;
   end Example_Wiener_Deconvolve_U;
   --  end example

   --  example: Error
   procedure Example_Error is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 0.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Pdf (1.0, P);
   begin
      case R.Error.Kind is
         when Ok =>
            Show ("density", R.Value);

         when Invalid_Input =>
            Put_Line ("argument: " & Names.To_String (R.Error.Input_Name));
            Put_Line ("reason: " & Names.To_String (R.Error.Input_Reason));
            Put_Line ("text: " & Message (R.Error));

         when others =>
            Put_Line ("error: " & Message (R.Error));
      end case;
   end Example_Error;
   --  end example

   --  example: Thrust
   procedure Example_Thrust is
      Momenta : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
      Result  : Shapes.Thrust_Value;
      Error   : Error_Value;
   begin
      Shapes.Thrust (Momenta, Result, Error);
      if not Failed (Error) then
         Show ("thrust", Result.Thrust);
         Show ("major", Result.Major);
      end if;
   end Example_Thrust;
   --  end example

   --  example: Thrust_U
   procedure Example_Thrust_U is
      Momenta : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
      Std_Dev : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
      Result  : Shapes.Thrust_Value;
      Std     : Long_Float;
      Error   : Error_Value;
   begin
      Shapes.Thrust_U (Momenta, Std_Dev, Result, Std, Error);
      if not Failed (Error) then
         Show ("thrust", Result.Thrust);
         Show ("uncertainty", Std);
      end if;
   end Example_Thrust_U;
   --  end example

   --  example: Sphericity
   procedure Example_Sphericity is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Result  : Shapes.Sphericity_Value;
      Error   : Error_Value;
   begin
      Shapes.Sphericity (Momenta, Result, Error);
      if not Failed (Error) then
         Show ("sphericity", Result.Sphericity);
         Show ("aplanarity", Result.Aplanarity);
      end if;
   end Example_Sphericity;
   --  end example

   --  example: Sphericity_U
   procedure Example_Sphericity_U is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Std_Dev : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
      Result  : Shapes.Sphericity_Value;
      Std     : Shapes.Real_Pair;
      Error   : Error_Value;
   begin
      Shapes.Sphericity_U (Momenta, Std_Dev, Result, Std, Error);
      if not Failed (Error) then
         Show ("sphericity", Result.Sphericity);
         Show ("uncertainty", Std (1));
      end if;
   end Example_Sphericity_U;
   --  end example

   --  example: Linear_Tensor
   procedure Example_Linear_Tensor is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Result  : Shapes.Linear_Tensor_Value;
      Error   : Error_Value;
   begin
      Shapes.Linear_Tensor (Momenta, Result, Error);
      if not Failed (Error) then
         Show ("C", Result.C);
         Show ("D", Result.D);
      end if;
   end Example_Linear_Tensor;
   --  end example

   --  example: Linear_Tensor_U
   procedure Example_Linear_Tensor_U is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Std_Dev : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
      Result  : Shapes.Linear_Tensor_Value;
      Std     : Shapes.Real_Pair;
      Error   : Error_Value;
   begin
      Shapes.Linear_Tensor_U (Momenta, Std_Dev, Result, Std, Error);
      if not Failed (Error) then
         Show ("C", Result.C);
         Show ("uncertainty of C", Std (1));
      end if;
   end Example_Linear_Tensor_U;
   --  end example

   --  example: Event_Isotropy_Work_Len
   procedure Example_Event_Isotropy_Work_Len is
   begin
      Show ("work items for 4 particles",
            Long_Float (Shapes.Event_Isotropy_Work_Len (4)));
   end Example_Event_Isotropy_Work_Len;
   --  end example

   --  example: Event_Isotropy
   procedure Example_Event_Isotropy is
      Momenta : constant Kinds.Momentum_List :=
        [[3.0, 4.0, 2.0], [-4.0, 3.0, 6.0], [-7.0, 24.0, -2.0]];
      Work    : Kinds.Real_List
        (1 .. Shapes.Event_Isotropy_Work_Len (Momenta'Length));
      Result  : Long_Float;
      Error   : Error_Value;
   begin
      Shapes.Event_Isotropy (Momenta, 5, Shapes.Arc, Work, Result, Error);
      if not Failed (Error) then
         Show ("distance in radians", Result);
      end if;
   end Example_Event_Isotropy;
   --  end example

   procedure Run_Error is
   begin
      Example_Error;
   end Run_Error;

   procedure Run (Which : Example_Name) is
   begin
      case Which is
         when Pdf                          => Example_Pdf;
         when Cdf                          => Example_Cdf;
         when Pdf_U                        => Example_Pdf_U;
         when Cdf_U                        => Example_Cdf_U;
         when Mode                         => Example_Mode;
         when Density_At                   => Example_Density_At;
         when Distribution_At              => Example_Distribution_At;
         when Fox_Wolfram                  => Example_Fox_Wolfram;
         when Fox_Wolfram_U                => Example_Fox_Wolfram_U;
         when Jet_Image_Filter             => Example_Jet_Image_Filter;
         when Jet_Image_Filter_U           => Example_Jet_Image_Filter_U;
         when Compound_Poisson_Scratch_Len => Example_Compound_Poisson_Scratch_Len;
         when Compound_Poisson             => Example_Compound_Poisson;
         when Compound_Poisson_Panjer      => Example_Compound_Poisson_Panjer;
         when Compound_Poisson_U           => Example_Compound_Poisson_U;
         when Optimal_Filter               => Example_Optimal_Filter;
         when Apply_Filter                 => Example_Apply_Filter;
         when Apply_Filter_U               => Example_Apply_Filter_U;
         when Smear_Scratch_Len            => Example_Smear_Scratch_Len;
         when Smear_Kernel_Scratch_Len     => Example_Smear_Kernel_Scratch_Len;
         when Smear                        => Example_Smear;
         when Smear_Kernel                 => Example_Smear_Kernel;
         when Smear_U                      => Example_Smear_U;
         when Smear_Kernel_U               => Example_Smear_Kernel_U;
         when Transverse_Momentum          => Example_Transverse_Momentum;
         when Beam_Tune                    => Example_Beam_Tune;
         when Beam_Tune_U                  => Example_Beam_Tune_U;
         when Wiener_Deconvolve            => Example_Wiener_Deconvolve;
         when Wiener_Deconvolve_U          => Example_Wiener_Deconvolve_U;
         when Thrust                        => Example_Thrust;
         when Thrust_U                      => Example_Thrust_U;
         when Sphericity                    => Example_Sphericity;
         when Sphericity_U                  => Example_Sphericity_U;
         when Linear_Tensor                 => Example_Linear_Tensor;
         when Linear_Tensor_U               => Example_Linear_Tensor_U;
         when Event_Isotropy_Work_Len       => Example_Event_Isotropy_Work_Len;
         when Event_Isotropy                => Example_Event_Isotropy;
      end case;
   end Run;
end Doc_Example;
