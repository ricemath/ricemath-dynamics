pragma Ada_2022;

package body Ricemath_Dynamics_Counts
  with SPARK_Mode => On
is
   function Text (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Text;
end Ricemath_Dynamics_Counts;
