package body Ricemath_Dynamics.Central
  with SPARK_Mode => Off  --  time-step float arithmetic
is
   procedure March
     (Sys      : Sdof;
      Dt       : Real;
      P        : Load_Array;
      Init     : Initial_State;
      Out_Rows : in out History)
   is
      Sigma  : constant Real := Sys.Zeta * Sys.Omega;
      Omega2 : constant Real := Sys.Omega * Sys.Omega;
      U0     : constant Real := Init (1);
      V0     : constant Real := Init (2);
      Accel0 : constant Real := P (P'First) - Two * Sigma * V0 - Omega2 * U0;
      Step2  : constant Real := Dt * Dt;
      Prior  : Real := U0 - Dt * V0 + Step2 / Two * Accel0;
      KH     : constant Real := One / Step2 + Sigma / Dt;
      CA     : constant Real := One / Step2 - Sigma / Dt;
      CB     : constant Real := Omega2 - Two / Step2;
      U      : Real := U0;
      Ahead  : Real;
      Slot   : Integer := Out_Rows'First;
   begin
      Out_Rows (Slot) := [U0, V0, Accel0];
      for I in P'Range loop
         Ahead := (P (I) - CA * Prior - CB * U) / KH;
         if I > P'First then
            Out_Rows (Slot) :=
              [U,
               (Ahead - Prior) / (Two * Dt),
               (Ahead - Two * U + Prior) / Step2];
         end if;
         Prior := U;
         U := Ahead;
         if I < P'Last then
            Slot := Slot + 1;
         end if;
      end loop;
   end March;

   function Central_Difference
     (Sys      : Sdof;
      Dt       : Real;
      P        : Load_Array;
      Init     : Initial_State;
      Out_Rows : in out History) return Step_Result is
   begin
      if not Is_Finite (Dt) or else Dt <= Zero then
         return
           (Ok      => False,
            Failure => Invalid ("dt", "must be finite and greater than 0"));
      elsif P'Length = 0 then
         return (Ok => False, Failure => Invalid ("p", "must not be empty"));
      end if;
      for Sample of P loop
         if not Is_Finite (Sample) then
            return (Ok => False, Failure => Invalid ("p", "must be finite"));
         end if;
      end loop;
      if not Is_Finite (Init (1)) then
         return (Ok => False, Failure => Invalid ("u0", "must be finite"));
      elsif not Is_Finite (Init (2)) then
         return (Ok => False, Failure => Invalid ("v0", "must be finite"));
      elsif Out_Rows'Length < P'Length then
         return
           (Ok      => False,
            Failure => Invalid ("out", "must hold one row per load sample"));
      elsif Sys.Omega * Dt >= Two then
         return
           (Ok      => False,
            Failure => (Kind => Unstable, Limit => Two / Sys.Omega));
      elsif not Is_Finite (Sys.Omega * Sys.Omega) then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "omega squared must be finite"));
      end if;
      March (Sys, Dt, P, Init, Out_Rows);
      return (Ok => True);
   end Central_Difference;
end Ricemath_Dynamics.Central;
