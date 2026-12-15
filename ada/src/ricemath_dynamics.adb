pragma Ada_2022;

with Ada.Strings.Fixed;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Text_IO;
with Ricemath_Dynamics_Counts;

package body Ricemath_Dynamics
  with SPARK_Mode => Off  --  float arithmetic and error text formatting
is

   function Hypot (X, Y : Real) return Real is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      A : constant Real := Max (abs X, abs Y);
      B : constant Real := Min (abs X, abs Y);
      R : Real;
   begin
      if not Is_Finite (A) or else A = Zero then
         return A;
      end if;
      R := B / A;
      return A * Math.Sqrt (One + R * R);
   end Hypot;

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function From_U32 (V : Interfaces.Unsigned_32) return Real
   is (Real (Long_Float (V)));

   function To_F64 (V : Real) return Long_Float
   is (Long_Float (V));

   function Abs_Value (V : Real) return Real
   is (abs V);

   function Min (X, Y : Real) return Real
   is (if X < Y then X else Y);

   function Max (X, Y : Real) return Real
   is (if X > Y then X else Y);

   function Is_NaN (V : Real) return Boolean
   is (not (V <= 0.0 or else V > 0.0));

   function Is_Finite (V : Real) return Boolean
   is (V >= -Real'Last and then V <= Real'Last);

   function Invalid (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => Names.To_Bounded_String (Name, Ada.Strings.Right),
         Reason => Names.To_Bounded_String (Reason, Ada.Strings.Right));
   end Invalid;

   --  Turn "-d.ddde+XX" into plain digits with a point, no trailing zeros.
   function Plain (T : String) return String is
      E_Pos : constant Natural := Ada.Strings.Fixed.Index (T, "E");
      Neg   : constant Boolean := T (T'First) = '-';
      Start : constant Positive := (if Neg then T'First + 1 else T'First);
      Exp   : constant Integer := Integer'Value (T (E_Pos + 1 .. T'Last));
      Digs  : String (1 .. T'Length) := [others => '0'];
      N     : Natural := 0;
   begin
      for I in Start .. E_Pos - 1 loop
         if T (I) /= '.' then
            N := N + 1;
            Digs (N) := T (I);
         end if;
      end loop;
      while N > 1 and then Digs (N) = '0' loop
         N := N - 1;
      end loop;
      declare
         Point : constant Integer := 1 + Exp;  --  digits before the point
         Sign  : constant String := (if Neg then "-" else "");
      begin
         if Point <= 0 then
            return Sign & "0." & [1 .. -Point => '0'] & Digs (1 .. N);
         elsif Point >= N then
            return Sign & Digs (1 .. N) & [1 .. Point - N => '0'];
         else
            return Sign & Digs (1 .. Point) & "." & Digs (Point + 1 .. N);
         end if;
      end;
   end Plain;

   --  Shortest decimal text of V that reads back to V, in plain form
   --  (as the Rust Display of a float).
   function Real_Text (V : Real) return String is
      package FIO is new Ada.Text_IO.Float_IO (Real);
      Buf : String (1 .. 64);
   begin
      if V > Real'Last then
         return "inf";
      elsif V < -Real'Last then
         return "-inf";
      elsif V /= V then
         return "NaN";
      elsif V = 0.0 then
         return "0";
      end if;
      for Aft in 0 .. Real'Digits + 2 loop
         FIO.Put (Buf, V, Aft => Aft, Exp => 3);
         declare
            T : constant String :=
              Ada.Strings.Fixed.Trim (Buf, Ada.Strings.Both);
         begin
            if Real'Value (T) = V or else Aft = Real'Digits + 2 then
               return Plain (T);
            end if;
         end;
      end loop;
      return "";
   end Real_Text;

   function Error_Text (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input         =>
            return
              "invalid input "
              & Names.To_String (E.Name)
              & ": "
              & Names.To_String (E.Reason);

         when Unstable              =>
            return "unstable: dt must be less than " & Real_Text (E.Limit);

         when Not_Positive_Definite =>
            return
              "mass matrix not positive definite at column "
              & Ricemath_Dynamics_Counts.Text (E.Column);

         when Not_Converged         =>
            return
              "no convergence after "
              & Ricemath_Dynamics_Counts.Text (E.Sweeps)
              & " sweeps";
      end case;
   end Error_Text;

end Ricemath_Dynamics;
