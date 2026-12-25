package body Ricemath_Hep_Spectral.Probe_Tmp with SPARK_Mode => Off is
   procedure Run (X : in out Integer) is
   begin
      <<Again>>
      X := X + 1;
      if X < 5 then
         goto Again;
      end if;
   end Run;
end Ricemath_Hep_Spectral.Probe_Tmp;
