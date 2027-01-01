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
   --  Coupled average-acceleration Newmark, with row-major M, C and K.
   --  P contains complete load rows (force); U0 and V0 have N entries.
   --  Each output sample stores N displacements, N velocities, N accelerations.
   --  Work needs Newmark_Mdof_Work_Len(N) elements; output needs 3*P'Length.
   --  Units: M mass, C mass/time, K mass/time**2, Dt time, U0 length,
   --  V0 length/time. Inputs are checked before workspace or output writes.
   --  Factor failures may change Work; extra workspace/output stays unchanged.
   function Newmark_Mdof
     (M, C, K      : Load_Array;
      N            : Natural;
      Dt           : Real;
      P, U0, V0    : Load_Array;
      Work, Output : in out Load_Array) return Status;
   --  u1=u+dt*v+dt**2*((1/2-beta)*a+beta*a1),
   --  v1=v+dt*((1-gamma)*a+gamma*a1); equilibrium at each sample.
   --  gamma=1/2, beta=1/4: average; beta=1/6: linear acceleration.
   --  Units: gamma,beta dimensionless, dt time, p force/mass (length/time**2),
   --  init [length,length/time], Out_Rows [length,length/time,length/time**2].
   --  Errors, in order: positive finite gamma,beta,dt; nonempty finite p;
   --  finite u0,v0; output length >= p length; finite omega**2 ("omega").
   --  Errors precede all writes.
   --  Sys must be valid. Extra rows stay unchanged. No allocation.
   function Newmark
     (Sys             : Sdof;
      Gamma, Beta, Dt : Real;
      P               : Load_Array;
      Init            : Initial_State;
      Out_Rows        : in out History) return Status;

   --  Average-acceleration Newmark from rest for a bilinear kinematic spring:
   --  initial stiffness omega**2, yield force per unit mass Yield_Force,
   --  post-yield stiffness Hardening*omega**2; elastic unloading. Row i of
   --  Out_Rows is [u, v, a, fs]; row 1 is [0, 0, p(1), 0]. Units: Yield_Force
   --  and p length/time**2, Hardening dimensionless in [0, 1], dt time, rows
   --  length, length/time, length/time**2, length/time**2.
   --  Invalid_Input in order: "yield_force" (finite, > 0), "hardening"
   --  (finite, in [0, 1]), "dt" (finite, > 0), "p" (empty or not finite),
   --  "out" (fewer rows than p). Errors precede writes. Extra rows stay.
   --  Sys must be valid. No allocation.
   function Newmark_Bilinear
     (Sys                        : Sdof;
      Yield_Force, Hardening, Dt : Real;
      P                          : Load_Array;
      Out_Rows                   : in out Row4_Array) return Status;
end Ricemath_Dynamics.Newmark;
