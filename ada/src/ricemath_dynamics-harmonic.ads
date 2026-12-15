pragma Ada_2022;

generic
package Ricemath_Dynamics.Harmonic with
    SPARK_Mode => Off  --  float arithmetic and math functions
is
   --  Rd, phase (rad), Rv, Ra, Tr.
   type Response is array (Positive range 1 .. 5) of Real;
   type Peak is array (Positive range 1 .. 2) of Real;

   type Response_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Response;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Peak_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Peak;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  d = 1 - r**2, q = 2*zeta*r, Rd = 1/hypot(d, q), phase = atan2(q, d),
   --  Rv = r*Rd, Ra = r*r*Rd, Tr = Rd*hypot(1, q). Dimensionless.
   --  Errors in order: zeta, r finite and not negative; zeta = 0 with r = 1
   --  (name r); a result that is not finite (name r).
   function Harmonic_Response (Zeta, R : Real) return Response_Result;

   --  For zeta < 1/sqrt(2): ratio = sqrt(1 - 2*zeta**2),
   --  amplification = 1/(2*zeta*sqrt(1 - zeta**2)); else [0, 1].
   --  Dimensionless. Error: zeta finite and greater than 0.
   function Resonance_Peak (Zeta : Real) return Peak_Result;
end Ricemath_Dynamics.Harmonic;
