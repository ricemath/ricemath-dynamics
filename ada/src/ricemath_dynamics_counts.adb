pragma Ada_2022;

package body Ricemath_Dynamics_Counts
  with SPARK_Mode => On
is
   function Text (N : Natural) return String is
      S         : String (1 .. Natural'Width) := [others => '0'];
      Remaining : Natural := N;
   begin
      for I in reverse S'Range loop
         S (I) := Character'Val (Character'Pos ('0') + Remaining rem 10);
         Remaining := Remaining / 10;
         if Remaining = 0 then
            return S (I .. S'Last);
         end if;
      end loop;
      return S;
   end Text;
end Ricemath_Dynamics_Counts;
