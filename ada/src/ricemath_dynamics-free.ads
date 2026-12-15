pragma Ada_2022;

generic
package Ricemath_Dynamics.Free with
    SPARK_Mode => Off  --  closed-form float arithmetic
is
   type State is array (Positive range 1 .. 3) of Real;
   type State_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : State;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  u = EC*u0 + ES*(v0 + zeta*omega*u0); a = -2*zeta*omega*v - omega**2*u.
   --  v = EC*v0 - ES*(zeta*omega*v0 + omega**2*u0).
   --  Units: u0 length, v0 length/time, t time; result [u,v,a]
   --  in length, length/time and length/time**2.
   --  Errors: finite u0, finite v0, finite nonnegative t, then finite response.
   --  Invalid_Input names u0, v0 or t in that order. Sys must be valid.
   function Free_Response (Sys : Sdof; U0, V0, T : Real) return State_Result;

   --  Shared transition helper for exact integration.
   --  EC = exp(-zeta*omega*t)*C and ES = exp(-zeta*omega*t)*S.
   --  C = cos(b*t), S = sin(b*t)/b; hyperbolic when b**2 < 0.
   --  Units: EC dimensionless, ES time. No input checks.
   --  Errors: elementary-function failure for nonfinite intermediate values.
   --  Requires a valid system and finite nonnegative time.
   procedure Transition (Sys : Sdof; T : Real; EC, ES : out Real);
end Ricemath_Dynamics.Free;
