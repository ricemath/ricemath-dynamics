generic
package Ricemath_Dynamics.Piecewise with
    SPARK_Mode => Off  --  exact time-step float arithmetic
is
   type Load_Array is array (Integer range <>) of Real;
   type Initial_State is array (Positive range 1 .. 2) of Real;
   type State is array (Positive range 1 .. 3) of Real;
   type History is array (Integer range <>) of State;
   type Row4 is array (Positive range 1 .. 4) of Real;
   type Row4_Array is array (Integer range <>) of Row4;
   type Row2 is array (Positive range 1 .. 2) of Real;
   type Row2_Array is array (Integer range <>) of Row2;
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
   --  dt time; p length/time**2; init [length,length/time].
   --  Out_Rows [u,v,a] in length, length/time, length/time**2.
   --  Invalid_Input in order: positive finite dt, nonempty finite p,
   --  finite u0, finite v0, then out with one row per sample.
   --  Sys must be valid. Checks preserve output; extra rows stay. No allocation.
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

   --  Row i of Out_Rows is [E_K, E_D, E_S, E_I] at sample i (per unit mass):
   --  E_K = v**2/2, E_S = omega**2 u**2/2, E_D and E_I trapezoid sums of
   --  2 zeta omega v**2 and -ag v. Row 1 is all zero. Ag is the ground
   --  acceleration. Units: dt time, ag length/time**2, energies
   --  length**2/time**2. Invalid_Input in order: "dt" (finite, > 0), "ag"
   --  (empty or not finite), "out" (fewer rows than samples). Out_Rows is
   --  unchanged on an error; extra rows stay. Sys must be valid. No allocation.
   function Energy_History
     (Sys      : Sdof;
      Dt       : Real;
      Ag       : Load_Array;
      Out_Rows : in out Row4_Array) return Status;

   --  Row j of Out_Rows is [max E_I, sqrt (2 max E_I)] of Energy_History for
   --  Periods (j) and Zeta; the peak starts at 0. Units: ag length/time**2,
   --  dt and periods time, E_I length**2/time**2, equivalent velocity
   --  length/time. Invalid_Input in order: "ag", "dt", "zeta" (finite, >= 0),
   --  "periods" (empty, or not finite and > 0), "out" (fewer rows than
   --  periods); a period with overflowing omega is "omega". Earlier rows may
   --  change on a later error. No allocation.
   function Input_Energy_Spectrum
     (Ag       : Load_Array;
      Dt, Zeta : Real;
      Periods  : Load_Array;
      Out_Rows : in out Row2_Array) return Status;
end Ricemath_Dynamics.Piecewise;
