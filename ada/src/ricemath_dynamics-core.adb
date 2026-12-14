pragma Ada_2022;

with Ada.Text_IO;

package body Ricemath_Dynamics.Core
  with SPARK_Mode => Off  --  float formatting of the error text
is

   function Img (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Img;

   function Invalid (Name, Reason : String) return Error is
   begin
      return (Kind   => Invalid_Input,
              Name   => Names.To_Bounded_String (Name, Ada.Strings.Right),
              Reason => Names.To_Bounded_String (Reason, Ada.Strings.Right));
   end Invalid;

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
            T : constant String := Ada.Strings.Fixed_Trim (Buf);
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
         when Invalid_Input =>
            return "invalid input " & Names.To_String (E.Name) & ": "
              & Names.To_String (E.Reason);
         when Unstable =>
            return "unstable: dt must be less than " & Real_Text (E.Limit);
         when Not_Positive_Definite =>
            return "mass matrix not positive definite at column "
              & Img (E.Column);
         when Not_Converged =>
            return "no convergence after " & Img (E.Sweeps) & " sweeps";
      end case;
   end Error_Text;

end Ricemath_Dynamics.Core;
