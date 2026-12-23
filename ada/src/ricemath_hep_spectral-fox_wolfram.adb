with Ricemath_Hep_Spectral.Float_Ops;

package body Ricemath_Hep_Spectral.Fox_Wolfram
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Hep_Spectral.Float_Ops (Real);

   function Length_Of (P : Kinds.Vector3) return Real;

   function Length_Of (P : Kinds.Vector3) return Real
   is (Ops.Hypot (Ops.Hypot (P (1), P (2)), P (3)));
   --  The size of a vector, with no overflow on the way.

   function Cosine (P, Q : Kinds.Vector3) return Real;

   function Cosine (P, Q : Kinds.Vector3) return Real is
      A   : constant Real := Length_Of (P);
      B   : constant Real := Length_Of (Q);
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

   procedure Add_Moments (Moments : in out Kinds.Real_List; Weight, X : Real);

   procedure Add_Moments (Moments : in out Kinds.Real_List; Weight, X : Real)
   is
      Before : Real := 0.0;
      P      : Real := 1.0;
      L      : Real;
      Next   : Real;
   begin
      for Index in Moments'Range loop
         Moments (Index) := Moments (Index) + Weight * P;
         L := Real (Index - Moments'First);
         Next := ((L + L + 1.0) * X * P - L * Before) / (L + 1.0);
         Before := P;
         P := Next;
      end loop;
   end Add_Moments;

   procedure Fox_Wolfram
     (Momenta : Kinds.Momentum_List;
      Moments : in out Kinds.Real_List;
      Error   : out Error_Value)
   is
      Total : Real := 0.0;
      Size  : Real;
      Other : Real;
   begin
      Error := (Kind => Ok);
      if Momenta'Length = 0 then
         Error := Length_Error ("momenta", 1, 0);
         return;
      end if;
      if Moments'Length = 0 or else Moments'Length > 65_535 then
         Error := Length_Error ("out", 1, Moments'Length);
         return;
      end if;
      for P of Momenta loop
         Total := Total + Length_Of (P);
      end loop;
      if not (Ops.Is_Finite (Total) and then Total > 0.0) then
         Error :=
           Invalid_Input_Error ("momenta", "must be finite and not all zero");
         return;
      end if;
      Moments := [others => 0.0];
      for I in Momenta'Range loop
         Size := Length_Of (Momenta (I)) / Total;
         if Size > 0.0 then
            Add_Moments (Moments, Size * Size, 1.0);
            for J in I + 1 .. Momenta'Last loop
               Other := Length_Of (Momenta (J)) / Total;
               if Other > 0.0 then
                  Add_Moments
                    (Moments,
                     2.0 * Size * Other,
                     Cosine (Momenta (I), Momenta (J)));
               end if;
            end loop;
         end if;
      end loop;
   end Fox_Wolfram;
end Ricemath_Hep_Spectral.Fox_Wolfram;
