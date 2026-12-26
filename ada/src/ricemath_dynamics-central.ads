generic
package Ricemath_Dynamics.Central with
    SPARK_Mode => Off  --  time-step float arithmetic
is
   type Load_Array is array (Integer range <>) of Real;
   type Initial_State is array (Positive range 1 .. 2) of Real;
   type State is array (Positive range 1 .. 3) of Real;
   type History is array (Integer range <>) of State;
   type Step_Result (Ok : Boolean := False) is
     new Ricemath_Dynamics.Status (Ok);

   --  un = (p - ca*um - cb*u)/kh, kh = 1/dt**2 + zeta*omega/dt,
   --  ca = 1/dt**2 - zeta*omega/dt, cb = omega**2 - 2/dt**2.
   --  Units: dt time, p length/time**2, init [length,length/time].
   --  Out_Rows holds [u,v,a] in length, length/time and length/time**2.
   --  Errors in order: positive finite dt, nonempty finite p, finite u0,
   --  finite v0, sufficient output length, Unstable (limit = 2/omega),
   --  then Invalid_Input "omega" when omega**2 overflows.
   --  Sys must be valid. Extra output rows stay unchanged. No allocation.
   function Central_Difference
     (Sys      : Sdof;
      Dt       : Real;
      P        : Load_Array;
      Init     : Initial_State;
      Out_Rows : in out History) return Step_Result;
end Ricemath_Dynamics.Central;
