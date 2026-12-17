generic
package Ricemath_Dynamics.Newmark with
    SPARK_Mode => Off  --  time-step float arithmetic
is
   type Load_Array is array (Integer range <>) of Real;
   type Initial_State is array (Positive range 1 .. 2) of Real;
   type State is array (Positive range 1 .. 3) of Real;
   type History is array (Integer range <>) of State;
   --  2*n*(n+1) scalar slots for MDOF Newmark; units are element counts.
   --  Saturates at Natural'Last on overflow. No error result.
   function Newmark_Mdof_Work_Len (N : Natural) return Natural;
   --  u1=u+dt*v+dt**2*((1/2-beta)*a+beta*a1),
   --  v1=v+dt*((1-gamma)*a+gamma*a1); equilibrium at each sample.
   --  gamma=1/2, beta=1/4: average; beta=1/6: linear acceleration.
   --  Units: gamma,beta dimensionless, dt time, p force/mass (length/time**2),
   --  init [length,length/time], Out_Rows [length,length/time,length/time**2].
   --  Errors, in order: positive finite gamma,beta,dt; nonempty finite p;
   --  finite u0,v0; output length >= p length. Errors precede all writes.
   --  Sys must be valid. Extra rows stay unchanged. No allocation.
   function Newmark
     (Sys             : Sdof;
      Gamma, Beta, Dt : Real;
      P               : Load_Array;
      Init            : Initial_State;
      Out_Rows        : in out History) return Status;
end Ricemath_Dynamics.Newmark;
