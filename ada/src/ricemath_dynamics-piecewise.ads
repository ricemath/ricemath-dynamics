generic
package Ricemath_Dynamics.Piecewise with
    SPARK_Mode => Off  --  exact time-step float arithmetic
is
   type Load_Array is array (Integer range <>) of Real;
   type Initial_State is array (Positive range 1 .. 2) of Real;
   type State is array (Positive range 1 .. 3) of Real;
   type History is array (Integer range <>) of State;
   type Peak_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  up = (p + dp*t/dt)/omega**2 - 2*zeta*dp/(dt*omega**3), plus free motion.
   --  a = p - 2*zeta*omega*v - omega**2*u; samples are at i*dt.
   --  Units: dt time, p length/time**2, init [length,length/time],
   --  Out_Rows [length,length/time,length/time**2]. Sys must be valid.
   --  Invalid_Input in order: positive finite dt, nonempty finite p,
   --  finite u0, finite v0, then out with one row per sample.
   --  Checks preserve output; extra rows stay unchanged. No allocation.
   function Piecewise_Exact
     (Sys      : Sdof;
      Dt       : Real;
      P        : Load_Array;
      Init     : Initial_State;
      Out_Rows : in out History) return Status;
   --  max abs(u_i) of Piecewise_Exact from rest, including only supplied samples.
   --  Units: dt time, p length/time**2, result length. Sys must be valid.
   --  Invalid_Input: positive finite dt, then nonempty finite p, in order.
   function Piecewise_Peak
     (Sys : Sdof; Dt : Real; P : Load_Array) return Peak_Result;
end Ricemath_Dynamics.Piecewise;
