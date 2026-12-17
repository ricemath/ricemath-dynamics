pragma Ada_2022;

with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Assertions;

package body Ricemath_Dynamics.Free
  with SPARK_Mode => Off  --  closed-form float arithmetic
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   type Divisors is array (Positive range <>) of Long_Float;
   C_Series : constant Divisors := [182.0, 132.0, 90.0, 56.0, 30.0, 12.0, 2.0];
   S_Series : constant Divisors :=
     [210.0, 156.0, 110.0, 72.0, 42.0, 20.0, 6.0];
   Edge64   : constant Long_Float := 0.0625;

   procedure Transition (Sys : Sdof; T : Real; EC, ES : out Real) is
      W  : constant Real := Sys.Omega;
      Z  : constant Real := Sys.Zeta;
      S  : constant Real := Z * W;
      B2 : constant Real := W * W * ((One - Z) * (One + Z));
   begin
      if abs B2 * T * T < Real (Edge64) then
         declare
            E      : constant Real := Math.Exp (-(S * T));
            Y      : constant Real := -(B2 * T * T);
            CS, SS : Real := One;
         begin
            for D of C_Series loop
               CS := One + Y / Real (D) * CS;
            end loop;
            for D of S_Series loop
               SS := One + Y / Real (D) * SS;
            end loop;
            EC := E * CS;
            ES := E * (T * SS);
         end;
      elsif B2 > Zero then
         declare
            B : constant Real := Math.Sqrt (B2);
            E : constant Real := Math.Exp (-(S * T));
         begin
            EC := E * Math.Cos (B * T);
            ES := E * (Math.Sin (B * T) / B);
         end;
      else
         declare
            B      : constant Real := W * Math.Sqrt ((Z - One) * (Z + One));
            Slow   : constant Real := W * W / (S + B);
            Slow_E : constant Real := Math.Exp (-(Slow * T));
            Fast_E : constant Real := Math.Exp (-((S + B) * T));
         begin
            EC := (Slow_E + Fast_E) / Two;
            ES := (Slow_E - Fast_E) / (Two * B);
         end;
      end if;
   end Transition;

   function Free_Response (Sys : Sdof; U0, V0, T : Real) return State_Result is
      W               : constant Real := Sys.Omega;
      S               : constant Real := Sys.Zeta * Sys.Omega;
      EC, ES, U, V, A : Real;
   begin
      if not Is_Finite (U0) then
         return (Ok => False, Failure => Invalid ("u0", "must be finite"));
      elsif not Is_Finite (V0) then
         return (Ok => False, Failure => Invalid ("v0", "must be finite"));
      elsif not Is_Finite (T) or else T < Zero then
         return
           (Ok      => False,
            Failure => Invalid ("t", "must be finite and not negative"));
      end if;
      --  Elementary functions can reject nonfinite intermediate values.
      --  Map that failure to the same response error as Rust arithmetic.
      begin
         Transition (Sys, T, EC, ES);
      exception
         when
           Constraint_Error
           | Ada.Numerics.Argument_Error
           | Ada.Assertions.Assertion_Error
         =>
            return
              (Ok      => False,
               Failure =>
                 Invalid ("t", "the response is not finite in the type"));
      end;
      U := EC * U0 + ES * (V0 + S * U0);
      V := EC * V0 - ES * (S * V0 + W * W * U0);
      A := -(Two * S * V) - W * W * U;
      if Is_Finite (U) and then Is_Finite (V) and then Is_Finite (A) then
         return (Ok => True, Value => [U, V, A]);
      end if;
      return
        (Ok      => False,
         Failure => Invalid ("t", "the response is not finite in the type"));
   end Free_Response;
end Ricemath_Dynamics.Free;
