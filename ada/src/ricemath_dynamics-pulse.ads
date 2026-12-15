generic
package Ricemath_Dynamics.Pulse with
    SPARK_Mode => Off  --  closed-form float arithmetic and math functions
is
   --  Each function gives [u, v] at time T from rest, u per unit static
   --  deflection p0/k (dimensionless), v in 1/time. T and the durations are
   --  in the time unit of Sys.Omega. Sys must be valid.

   --  [1 + uf, vf] with [uf, vf] = Free_Response (Sys, -1, 0, T).
   --  Errors: Invalid_Input "t" (finite, >= 0), or a nonfinite response.
   function Step_Response (Sys : Sdof; T : Real) return Pair_Result;

   --  Step_Response for T <= Td; else the free vibration from the state at Td
   --  run for T - Td. Errors in order: "td" (finite, > 0), "t" (finite, >= 0),
   --  then the names of the inner calls.
   function Rectangular_Pulse_Response
     (Sys : Sdof; Td, T : Real) return Pair_Result;

   --  For T <= Tr: [(T - 2 zeta / omega) / Tr + uf, 1 / Tr + vf] with the free
   --  response from [2 zeta / (omega Tr), -1 / Tr]; else [1 + uf, vf] with the
   --  free response from [u(Tr) - 1, v(Tr)] run for T - Tr.
   --  Errors in order: "tr" (finite, > 0), "t" (finite, >= 0), then inner calls.
   function Ramp_Step_Response (Sys : Sdof; Tr, T : Real) return Pair_Result;

   --  Load sin (pi t / Td) on 0 <= t <= Td. For zeta > 0 the steady forced part
   --  of Harmonic_Response plus the free vibration that cancels its start; for
   --  zeta = 0 a form without cancellation near r = 1. After Td, free vibration.
   --  Errors in order: "td" (finite, > 0), "t" (finite, >= 0), then inner calls.
   function Half_Sine_Pulse_Response
     (Sys : Sdof; Td, T : Real) return Pair_Result;

   --  Triangle load, 0 to 1 at Td / 2 and back to 0 at Td. Ramp_Step_Response
   --  with rise Td / 2 up to Td / 2; then the falling load 1 + b s, b = -2 / Td,
   --  adds the free vibration of the mismatch; after Td, free vibration.
   --  Errors in order: "td" (finite, > 0), "t" (finite, >= 0), then inner calls.
   function Triangular_Pulse_Response
     (Sys : Sdof; Td, T : Real) return Pair_Result;
end Ricemath_Dynamics.Pulse;
