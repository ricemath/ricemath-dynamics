pragma Ada_2022;

--  Decimal count text shared by both real types.
package Ricemath_Dynamics_Counts with
    SPARK_Mode => On
is
   function Text (N : Natural) return String
     with Post => Text'Result'Length > 0;
end Ricemath_Dynamics_Counts;
