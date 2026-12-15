with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Harmonic;

package body Ricemath_Dynamics.Pulse
  with SPARK_Mode => Off  --  closed-form float arithmetic and math functions
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Motion is new Ricemath_Dynamics.Free;
   package Harm is new Ricemath_Dynamics.Harmonic;

   function Fail (E : Error) return Pair_Result
   is (Ok => False, Failure => E);

   function Check_Time (Name : String; V : Real) return Status
   is (if Is_Finite (V) and then V >= Zero
       then (Ok => True)
       else
         (Ok      => False,
          Failure => Invalid (Name, "must be finite and not negative")));

   function Check_Duration (Name : String; V : Real) return Status
   is (if Is_Finite (V) and then V > Zero
       then (Ok => True)
       else
         (Ok      => False,
          Failure => Invalid (Name, "must be finite and greater than 0")));

   --  The first two checks of a pulse function: duration, then time.
   function Check_Pair (Name : String; D, T : Real) return Status is
      S : constant Status := Check_Duration (Name, D);
   begin
      return (if S.Ok then Check_Time ("t", T) else S);
   end Check_Pair;

   function Free_Pair (Sys : Sdof; U0, V0, T : Real) return Pair_Result is
      F : constant Motion.State_Result :=
        Motion.Free_Response (Sys, U0, V0, T);
   begin
      return
        (if F.Ok
         then (Ok => True, Value => [F.Value (1), F.Value (2)])
         else Fail (F.Failure));
   end Free_Pair;

   function Step_Response (Sys : Sdof; T : Real) return Pair_Result is
      S : constant Status := Check_Time ("t", T);
   begin
      if not S.Ok then
         return Fail (S.Failure);
      end if;
      declare
         F : constant Pair_Result := Free_Pair (Sys, -One, Zero, T);
      begin
         return
           (if F.Ok
            then (Ok => True, Value => [One + F.Value (1), F.Value (2)])
            else F);
      end;
   end Step_Response;

   function Rectangular_Pulse_Response
     (Sys : Sdof; Td, T : Real) return Pair_Result
   is
      S : constant Status := Check_Pair ("td", Td, T);
   begin
      if not S.Ok then
         return Fail (S.Failure);
      elsif T <= Td then
         return Step_Response (Sys, T);
      end if;
      declare
         S1 : constant Pair_Result := Step_Response (Sys, Td);
      begin
         return
           (if S1.Ok
            then Free_Pair (Sys, S1.Value (1), S1.Value (2), T - Td)
            else S1);
      end;
   end Rectangular_Pulse_Response;

   function Ramp_Step_Response (Sys : Sdof; Tr, T : Real) return Pair_Result is
      S : constant Status := Check_Pair ("tr", Tr, T);
   begin
      if not S.Ok then
         return Fail (S.Failure);
      elsif T <= Tr then
         declare
            F : constant Pair_Result :=
              Free_Pair
                (Sys, Two * Sys.Zeta / (Sys.Omega * Tr), -(One / Tr), T);
         begin
            return
              (if F.Ok
               then
                 (Ok    => True,
                  Value =>
                    [(T - Two * Sys.Zeta / Sys.Omega) / Tr + F.Value (1),
                     One / Tr + F.Value (2)])
               else F);
         end;
      end if;
      declare
         S1 : constant Pair_Result := Ramp_Step_Response (Sys, Tr, Tr);
      begin
         if not S1.Ok then
            return S1;
         end if;
         declare
            F : constant Pair_Result :=
              Free_Pair (Sys, S1.Value (1) - One, S1.Value (2), T - Tr);
         begin
            return
              (if F.Ok
               then (Ok => True, Value => [One + F.Value (1), F.Value (2)])
               else F);
         end;
      end;
   end Ramp_Step_Response;

   --  Forced state of the half-sine load at T <= Td, from rest.
   function Half_Sine_Forced (Sys : Sdof; Td, T : Real) return Pair_Result is
      W  : constant Real := Pi / Td;
      Om : constant Real := Sys.Omega;
      R  : constant Real := W / Om;
   begin
      if Sys.Zeta > Zero then
         declare
            H : constant Harm.Response_Result :=
              Harm.Harmonic_Response (Sys.Zeta, R);
         begin
            if not H.Ok then
               return Fail (H.Failure);
            end if;
            declare
               Rd    : constant Real := H.Value (1);
               Phase : constant Real := H.Value (2);
               F     : constant Pair_Result :=
                 Free_Pair
                   (Sys,
                    Rd * Math.Sin (Phase),
                    -(Rd * W * Math.Cos (Phase)),
                    T);
               Arg   : constant Real := W * T - Phase;
            begin
               return
                 (if F.Ok
                  then
                    (Ok    => True,
                     Value =>
                       [Rd * Math.Sin (Arg) + F.Value (1),
                        Rd * W * Math.Cos (Arg) + F.Value (2)])
                  else F);
            end;
         end;
      elsif R = One then
         declare
            Sn : constant Real := Math.Sin (Om * T);
            Cs : constant Real := Math.Cos (Om * T);
         begin
            return
              (Ok    => True,
               Value => [(Sn - Om * T * Cs) * Half, Om * Om * T * Sn * Half]);
         end;
      end if;
      declare
         A  : constant Real := Om * (R + One) * Half;
         B  : constant Real := Om * (R - One) * Half;
         Sb : constant Real := Math.Sin (B * T);
         U  : constant Real :=
           (Two * Math.Cos (A * T) * Sb / (One - R) + Math.Sin (Om * T))
           / (One + R);
         V  : constant Real :=
           Two * R * Om * Math.Sin (A * T) * Sb / ((R - One) * (One + R));
      begin
         return (Ok => True, Value => [U, V]);
      end;
   end Half_Sine_Forced;

   function Half_Sine_Pulse_Response
     (Sys : Sdof; Td, T : Real) return Pair_Result
   is
      S : constant Status := Check_Pair ("td", Td, T);
   begin
      if not S.Ok then
         return Fail (S.Failure);
      end if;
      declare
         S1 : constant Pair_Result := Half_Sine_Forced (Sys, Td, Min (T, Td));
      begin
         if not S1.Ok or else T <= Td then
            return S1;
         end if;
         return Free_Pair (Sys, S1.Value (1), S1.Value (2), T - Td);
      end;
   end Half_Sine_Pulse_Response;

   function Triangular_Pulse_Response
     (Sys : Sdof; Td, T : Real) return Pair_Result
   is
      S : constant Status := Check_Pair ("td", Td, T);
      H : constant Real := Td * Half;
   begin
      if not S.Ok then
         return Fail (S.Failure);
      elsif T <= H then
         return Ramp_Step_Response (Sys, H, T);
      end if;
      declare
         B  : constant Real := -(One / H);
         K  : constant Real := Two * Sys.Zeta * B / Sys.Omega;
         S1 : constant Pair_Result := Ramp_Step_Response (Sys, H, H);
      begin
         if not S1.Ok then
            return S1;
         end if;
         declare
            Dt : constant Real := Min (T, Td) - H;
            F  : constant Pair_Result :=
              Free_Pair (Sys, S1.Value (1) - (One - K), S1.Value (2) - B, Dt);
         begin
            if not F.Ok then
               return F;
            end if;
            declare
               U2 : constant Real := One + B * Dt - K + F.Value (1);
               V2 : constant Real := B + F.Value (2);
            begin
               return
                 (if T <= Td
                  then (Ok => True, Value => [U2, V2])
                  else Free_Pair (Sys, U2, V2, T - Td));
            end;
         end;
      end;
   end Triangular_Pulse_Response;
end Ricemath_Dynamics.Pulse;
