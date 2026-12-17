generic
package Ricemath_Dynamics.Spectrum with
    SPARK_Mode => Off  --  float arithmetic over sampled records
is
   type Load_Array is array (Integer range <>) of Real;
   type Row3 is array (Positive range 1 .. 3) of Real;
   type Row3_Array is array (Integer range <>) of Row3;
   type Row2 is array (Positive range 1 .. 2) of Real;
   type Row2_Array is array (Integer range <>) of Row2;

   --  For each period Tj: omega = 2 pi / Tj, SD = Piecewise_Peak (omega, zeta,
   --  dt, ag), PSV = omega SD, PSA = omega (omega SD). Row j of Out_Rows is
   --  replaced by [SD, PSV, PSA]; later rows stay. Units: ag acceleration,
   --  dt and periods time, SD length, PSV length/time, PSA acceleration.
   --  Errors in order: Invalid_Input "ag" (empty or not finite), "dt" (finite,
   --  > 0), "zeta" (finite, >= 0), "periods" (empty, or not finite and > 0),
   --  "out" (fewer rows than periods), then the inner names. Allocates nothing.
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
end Ricemath_Dynamics.Spectrum;
