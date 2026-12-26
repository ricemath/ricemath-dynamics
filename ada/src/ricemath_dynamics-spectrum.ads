generic
package Ricemath_Dynamics.Spectrum with
    SPARK_Mode => Off  --  float arithmetic over sampled records
is
   type Load_Array is array (Integer range <>) of Real;
   type Row3 is array (Positive range 1 .. 3) of Real;
   type Row3_Array is array (Integer range <>) of Row3;
   type Row2 is array (Positive range 1 .. 2) of Real;
   type Row2_Array is array (Integer range <>) of Row2;
   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  For each period Tj: omega = 2 pi / Tj, SD = Piecewise_Peak (omega, zeta,
   --  dt, ag), PSV = omega SD, PSA = omega (omega SD). Row j of Out_Rows is
   --  replaced by [SD, PSV, PSA]; later rows stay. Units: ag acceleration,
   --  dt and periods time, SD length, PSV length/time, PSA acceleration.
   --  Errors in order: Invalid_Input "ag" (empty or not finite), "dt" (finite,
   --  > 0), "zeta" (finite, >= 0), "periods" (empty, or not finite and > 0),
   --  "out" (fewer rows than periods), then "omega" when omega or omega**2
   --  overflows and any inner names. Allocates nothing.
   function Response_Spectrum
     (Ag       : Load_Array;
      Dt, Zeta : Real;
      Periods  : Load_Array;
      Out_Rows : in out Row3_Array) return Status;

   --  Peaks of the total motion for each period: SV = max |v| and
   --  SA = max |a + ag| from the exact piecewise step; Work holds
   --  [u, v, a] per sample. Out_Rows (j) = [SV, SA]. Units: SV length/time,
   --  SA acceleration. Errors in order: "ag", "dt", "zeta", "periods", then
   --  "work" (fewer rows than samples), then "out" (fewer rows than periods).
   function Response_Spectrum_Total
     (Ag       : Load_Array;
      Dt, Zeta : Real;
      Periods  : Load_Array;
      Work     : in out Row3_Array;
      Out_Rows : in out Row2_Array) return Status;

   --  Peak |u| of Newmark_Bilinear from rest under Ag (used as the load),
   --  divided by the yield displacement Yield_Force / omega**2. Work holds
   --  [u, v, a, fs] per sample. Units: Yield_Force and Ag length/time**2,
   --  Hardening dimensionless in [0, 1], Dt time; the result is dimensionless.
   --  Errors in order: "yield_force" (finite, > 0), "hardening", "dt", "ag",
   --  "work" (fewer rows than samples). Checks precede writes.
   function Ductility_Demand
     (Sys                        : Sdof;
      Yield_Force, Hardening, Dt : Real;
      Ag                         : Load_Array;
      Work                       : in out Row4_Array) return Real_Result;

   --  Yield force per unit mass for the target ductility Mu >= 1. With
   --  f0 = ductility demand 1 elastic peak (omega**2 times peak |u|): Mu = 1
   --  gives f0; otherwise scan f0 (1 - j/200), j = 1 .. 199, and bisect the
   --  first crossing (60 halvings or width <= 4 eps f0). Errors in order:
   --  "mu" (finite, >= 1), "hardening", "dt", "ag", "work", then those of
   --  Ductility_Demand. Not_Converged (0) for a zero or nonfinite elastic
   --  peak, Not_Converged (199) when no grid point reaches Mu.
   function Yield_Strength_For_Ductility
     (Sys               : Sdof;
      Mu, Hardening, Dt : Real;
      Ag                : Load_Array;
      Work              : in out Row4_Array) return Real_Result;

   --  Row j of Out_Rows is [fy, fy/omega**2, f0/fy] for Periods (j), where fy
   --  is Yield_Strength_For_Ductility and f0 the elastic strength. Units: fy
   --  length/time**2, fy/omega**2 length, f0/fy dimensionless. Errors in
   --  order: "ag", "dt", "zeta", "mu", "hardening", "periods", "work", "out",
   --  then the inner errors. Completed rows stay when a period fails.
   function Constant_Ductility_Spectrum
     (Ag           : Load_Array;
      Dt, Zeta, Mu : Real;
      Hardening    : Real;
      Periods      : Load_Array;
      Work         : in out Row4_Array;
      Out_Rows     : in out Row3_Array) return Status;
end Ricemath_Dynamics.Spectrum;
