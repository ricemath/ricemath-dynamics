with Ada.Strings.Bounded;
with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Dynamics with
    SPARK_Mode => Off  --  float arithmetic and error text formatting
is

   Version : constant String := "0.1.2";

   --  Constants are rounded from binary64 as in the Rust Float trait.
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi64            : constant Long_Float := 3.141592653589793;
   Pi              : constant Real := Real (Pi64);
   Tau             : constant Real := Real (2.0 * Pi64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max_Value       : constant Real := Real'Last;
   Min_Positive    : constant Real := Real (2.0**(Real'Machine_Emin - 1));
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function From_F64 (V : Long_Float) return Real;
   function From_U32 (V : Interfaces.Unsigned_32) return Real;
   function To_F64 (V : Real) return Long_Float;
   function Abs_Value (V : Real) return Real;
   --  Ties and unordered comparisons return the second operand.
   function Min (X, Y : Real) return Real;
   function Max (X, Y : Real) return Real;
   function Is_NaN (V : Real) return Boolean;
   function Is_Finite (V : Real) return Boolean;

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

   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  A row of four values and an array of rows (shared by the child packages).
   type Row4 is array (Positive range 1 .. 4) of Real;
   type Row4_Array is array (Integer range <>) of Row4;
   type Pair is array (Positive range 1 .. 2) of Real;
   type Pair_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Pair;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  sqrt(x*x + y*y), scaled to avoid intermediate overflow. Same units as x,y.
   function Hypot (X, Y : Real) return Real;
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
