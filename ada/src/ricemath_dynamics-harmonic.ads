pragma Ada_2022;

generic
package Ricemath_Dynamics.Harmonic with
    SPARK_Mode => Off  --  float arithmetic and math functions
is
   --  Rd, phase (rad), Rv, Ra, Tr.
   type Response is array (Positive range 1 .. 5) of Real;
   subtype Peak is Ricemath_Dynamics.Pair;
   type Response_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Response;

         when False =>
            Failure : Error;
      end case;
   end record;
   subtype Peak_Result is Ricemath_Dynamics.Pair_Result;
   --  d=(1-r)*(1+r), q=2*zeta*r, Rd=1/hypot(d,q), phase=atan2(q,d) rad;
   --  Rv=r*Rd, Ra=r*r*Rd, Tr=Rd*hypot(1,q). All other outputs dimensionless.
   --  Errors: finite nonnegative zeta then r; r for undamped resonance or overflow.
   function Harmonic_Response (Zeta, R : Real) return Response_Result;
   --  If x=1-2*zeta*zeta > 0: [sqrt(x), 1/(2*zeta*sqrt(1-zeta*zeta))];
   --  else [0,1], dimensionless. Error: zeta must be positive and finite.
   function Resonance_Peak (Zeta : Real) return Peak_Result;
end Ricemath_Dynamics.Harmonic;
