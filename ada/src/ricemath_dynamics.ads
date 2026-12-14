pragma Ada_2022;

with Ada.Strings.Bounded;

--  Version, error and result types for a float type.

generic
   type Real is digits <>;
package Ricemath_Dynamics with
    SPARK_Mode => Off  --  float formatting of the error text
is

   Version : constant String := "0.1.1";

   --  One kind for each variant of the Rust Error enum.
   type Error_Kind is
     (Invalid_Input, Unstable, Not_Positive_Definite, Not_Converged);

   package Names is new Ada.Strings.Bounded.Generic_Bounded_Length (64);

   type Error (Kind : Error_Kind := Invalid_Input) is record
      case Kind is
         when Invalid_Input =>
            Name   : Names.Bounded_String;
            Reason : Names.Bounded_String;

         when Unstable =>
            Limit : Real;

         when Not_Positive_Definite =>
            Column : Natural;

         when Not_Converged =>
            Sweeps : Natural;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error;

   --  The text that the Rust Display gives.
   function Error_Text (E : Error) return String;

   --  A system with a frequency and a damping ratio (the Rust Sdof).
   type Sdof is record
      Omega : Real;
      Zeta  : Real;
   end record;

   --  A result is a value or an error; never an exception.
   type Sdof_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Sdof;

         when False =>
            Failure : Error;
      end case;
   end record;

end Ricemath_Dynamics;
