pragma Ada_2022;

with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Dynamics.Harmonic
  with SPARK_Mode => Off  --  float arithmetic and math functions
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Hypot (X, Y : Real) return Real is
      A : constant Real := Max (abs X, abs Y);
      B : constant Real := Min (abs X, abs Y);
      Q : Real;
   begin
      if not Is_Finite (A) or else A = Zero then
         return A;
      end if;
      Q := B / A;
      return A * Math.Sqrt (One + Q * Q);
   end Hypot;

   function Fail (Name, Reason : String) return Response_Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Harmonic_Response (Zeta, R : Real) return Response_Result is
      D, Q, Rd, Phase, Rv, Ra, Tr : Real;
   begin
      if not Is_Finite (Zeta) or else Zeta < Zero then
         return Fail ("zeta", "must be finite and not negative");
      elsif not Is_Finite (R) or else R < Zero then
         return Fail ("r", "must be finite and not negative");
      elsif Zeta = Zero and then R = One then
         return Fail ("r", "undamped resonance has no finite steady state");
      end if;
      D := (One - R) * (One + R);
      Q := Two * Zeta * R;
      if not Is_Finite (Q) then
         Q := Zeta * (Two * R);
      end if;
      Rd := One / Hypot (D, Q);
      Phase := (if Q = Zero and then D = Zero then Zero else Math.Arctan (Q, D));
      Rv := R * Rd;
      Ra := R * (R * Rd);
      Tr := Rd * Hypot (One, Q);
      if Rd < Min_Positive or else not Is_Finite (Tr) then
         Tr := Hypot (One, Q) / Hypot (D, Q);
      end if;
      if not (Is_Finite (Rd)
              and then Is_Finite (Rv)
              and then Is_Finite (Ra)
              and then Is_Finite (Tr))
      then
         return Fail ("r", "response is not representable");
      end if;
      return (Ok => True, Value => [Rd, Phase, Rv, Ra, Tr]);
   end Harmonic_Response;

   function Resonance_Peak (Zeta : Real) return Peak_Result is
      X : Real;
   begin
      if not Is_Finite (Zeta) or else not (Zeta > Zero) then
         return
           (Ok      => False,
            Failure =>
              Invalid ("zeta", "must be finite and greater than 0"));
      end if;
      X := One - Two * (Zeta * Zeta);
      if X > Zero then
         return
           (Ok    => True,
            Value =>
              [Math.Sqrt (X),
               One
               / (Two * Zeta * Math.Sqrt ((One - Zeta) * (One + Zeta)))]);
      end if;
      return (Ok => True, Value => [Zero, One]);
   end Resonance_Peak;
end Ricemath_Dynamics.Harmonic;
