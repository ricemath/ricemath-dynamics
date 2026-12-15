with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Dynamics;
with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Harmonic;
with Ricemath_Dynamics.Pulse;

package body Doc_Example is

   package Core is new Ricemath_Dynamics (Long_Float);
   package Free is new Core.Free;
   package Harmonic is new Core.Harmonic;
   package Pulse is new Core.Pulse;

   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Num (X : Long_Float) return String is
      Text : String (1 .. 12);
   begin
      Ada.Long_Float_Text_IO.Put (Text, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Num;

   function Output return String is
      Sys      : constant Core.Sdof := (Omega => 6.0, Zeta => 0.05);
      Free_Out : constant Free.State_Result :=
        Free.Free_Response (Sys, U0 => 1.0, V0 => 0.0, T => 0.5);
      Harm     : constant Harmonic.Response_Result :=
        Harmonic.Harmonic_Response (Zeta => 0.05, R => 0.8);
      Step     : constant Core.Pair_Result := Pulse.Step_Response (Sys, 0.5);
      Bad      : constant Free.State_Result :=
        Free.Free_Response (Sys, U0 => 1.0, V0 => 0.0, T => -1.0);
   begin
      return
        "free u = "
        & Num (Free_Out.Value (1))
        & LF
        & "harmonic rd = "
        & Num (Harm.Value (1))
        & LF
        & "step u = "
        & Num (Step.Value (1))
        & LF
        & "error: "
        & Core.Error_Text (Bad.Failure)
        & LF;
   end Output;

end Doc_Example;
