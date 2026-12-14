pragma Ada_2022;

--  Root package: version and the error kinds.

package Ricemath_Dynamics
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   --  One kind for each variant of the Rust Error enum.
   type Error_Kind is
     (Invalid_Input, Unstable, Not_Positive_Definite, Not_Converged);

end Ricemath_Dynamics;
