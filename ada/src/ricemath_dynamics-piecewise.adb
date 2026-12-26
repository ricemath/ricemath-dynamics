with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Dynamics.Free;

package body Ricemath_Dynamics.Piecewise
  with SPARK_Mode => Off  --  exact time-step float arithmetic
is
   package Motion is new Ricemath_Dynamics.Free;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   type Step is record
      EC, ES, S, W2, Dt : Real;
   end record;
   function Make_Step (Sys : Sdof; Dt : Real) return Step is
      EC, ES : Real;
   begin
      Motion.Transition (Sys, Dt, EC, ES);
      return (EC, ES, Sys.Zeta * Sys.Omega, Sys.Omega * Sys.Omega, Dt);
   end Make_Step;
   procedure Advance (C : Step; Prev, Next : Real; U, V : in out Real) is
      DP  : constant Real := Next - Prev;
      UP0 : constant Real :=
        Prev / C.W2 - Two * C.S * DP / (C.Dt * C.W2 * C.W2);
      VP  : constant Real := DP / (C.Dt * C.W2);
      X0  : constant Real := U - UP0;
      Y0  : constant Real := V - VP;
   begin
      U := UP0 + DP / C.W2 + (C.EC * X0 + C.ES * (Y0 + C.S * X0));
      V := VP + (C.EC * Y0 - C.ES * (C.S * Y0 + C.W2 * X0));
   end Advance;
   function Check_Load (Dt : Real; P : Load_Array) return Status is
   begin
      if not Is_Finite (Dt) or else Dt <= Zero then
         return
           (Ok      => False,
            Failure => Invalid ("dt", "must be finite and greater than 0"));
      elsif P'Length = 0 then
         return (Ok => False, Failure => Invalid ("p", "must not be empty"));
      end if;
      for V of P loop
         if not Is_Finite (V) then
            return (Ok => False, Failure => Invalid ("p", "must be finite"));
         end if;
      end loop;
      return (Ok => True);
   end Check_Load;
   function Piecewise_Exact
     (Sys      : Sdof;
      Dt       : Real;
      P        : Load_Array;
      Init     : Initial_State;
      Out_Rows : in out History) return Status
   is
      Checked : constant Status := Check_Load (Dt, P);
   begin
      if not Checked.Ok then
         return Checked;
      elsif not Is_Finite (Init (1)) then
         return (Ok => False, Failure => Invalid ("u0", "must be finite"));
      elsif not Is_Finite (Init (2)) then
         return (Ok => False, Failure => Invalid ("v0", "must be finite"));
      elsif Out_Rows'Length < P'Length then
         return
           (Ok      => False,
            Failure =>
              Invalid ("out", "must have at least one row per sample"));
      elsif not Is_Finite (Sys.Omega * Sys.Omega) then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "omega squared must be finite"));
      end if;
      declare
         C    : constant Step := Make_Step (Sys, Dt);
         U    : Real := Init (1);
         V    : Real := Init (2);
         Prev : Real := P (P'First);
         Slot : Integer := Out_Rows'First;
      begin
         for I in P'Range loop
            if I /= P'First then
               Advance (C, Prev, P (I), U, V);
               Slot := Slot + 1;
            end if;
            Out_Rows (Slot) := [U, V, P (I) - Two * C.S * V - C.W2 * U];
            Prev := P (I);
         end loop;
      end;
      return (Ok => True);
   end Piecewise_Exact;
   function Piecewise_Peak
     (Sys : Sdof; Dt : Real; P : Load_Array) return Peak_Result
   is
      Checked : constant Status := Check_Load (Dt, P);
   begin
      if not Checked.Ok then
         return (Ok => False, Failure => Checked.Failure);
      elsif not Is_Finite (Sys.Omega * Sys.Omega) then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "omega squared must be finite"));
      end if;
      declare
         C          : constant Step := Make_Step (Sys, Dt);
         U, V, Peak : Real := Zero;
         Prev       : Real := P (P'First);
      begin
         for I in P'Range loop
            if I /= P'First then
               Advance (C, Prev, P (I), U, V);
               Peak := Max (Peak, abs U);
            end if;
            Prev := P (I);
         end loop;
         return (Ok => True, Value => Peak);
      end;
   end Piecewise_Peak;

   function Bad (Name, Reason : String) return Status
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Check_Ag (Ag : Load_Array) return Status is
   begin
      if Ag'Length = 0 then
         return Bad ("ag", "must not be empty");
      end if;
      for V of Ag loop
         if not Is_Finite (V) then
            return Bad ("ag", "must be finite");
         end if;
      end loop;
      return (Ok => True);
   end Check_Ag;

   function Check_Dt (Dt : Real) return Status
   is (if Is_Finite (Dt) and then Dt > Zero
       then (Ok => True)
       else Bad ("dt", "must be finite and greater than 0"));

   --  Walks the record. Stores every row in Out_Rows when Store is true.
   --  Peak is the largest E_I; it starts at 0.
   procedure Energy_Walk
     (Sys      : Sdof;
      Dt       : Real;
      Ag       : Load_Array;
      Store    : Boolean;
      Out_Rows : in out Row4_Array;
      Peak     : out Real)
   is
      C       : constant Step := Make_Step (Sys, Dt);
      Damping : constant Real := Two * C.S;
      U, V    : Real := Zero;
      ED, EI  : Real := Zero;
      PG, PV  : Real := Zero;
      Slot    : Integer := Out_Rows'First;
      First   : Boolean := True;
      EK, ES  : Real;
   begin
      Peak := Zero;
      for G of Ag loop
         if not First then
            Advance (C, -PG, -G, U, V);
            ED := ED + Dt * (Damping * PV * PV + Damping * V * V) / Two;
            EI := EI - Dt * (PG * PV + G * V) / Two;
         end if;
         EK := V * V / Two;
         ES := C.W2 * U * U / Two;
         if Store then
            Out_Rows (Slot) := [EK, ED, ES, EI];
            Slot := Slot + 1;
         end if;
         Peak := Max (Peak, EI);
         PG := G;
         PV := V;
         First := False;
      end loop;
   end Energy_Walk;

   function Energy_History
     (Sys : Sdof; Dt : Real; Ag : Load_Array; Out_Rows : in out Row4_Array)
      return Status
   is
      S    : Status := Check_Dt (Dt);
      Peak : Real;
   begin
      if S.Ok then
         S := Check_Ag (Ag);
      end if;
      if not S.Ok then
         return S;
      elsif Out_Rows'Length < Ag'Length then
         return Bad ("out", "must have at least one row per sample");
      end if;
      Energy_Walk (Sys, Dt, Ag, True, Out_Rows, Peak);
      return (Ok => True);
   end Energy_History;

   --  Sdof::from_period: period, zeta, then omega = 2 pi / period.
   function From_Period (Period, Zeta : Real) return Sdof_Result is
      Omega : constant Real := Tau / Period;
   begin
      if not (Is_Finite (Period) and then Period > Zero) then
         return
           (Ok      => False,
            Failure =>
              Invalid ("period", "must be finite and greater than 0"));
      elsif not (Is_Finite (Zeta) and then Zeta >= Zero) then
         return
           (Ok      => False,
            Failure => Invalid ("zeta", "must be finite and not negative"));
      elsif not (Is_Finite (Omega) and then Omega > Zero) then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "must be finite and greater than 0"));
      elsif Omega < Min_Positive then
         return
           (Ok      => False,
            Failure => Invalid ("omega", "must not be subnormal"));
      end if;
      return (Ok => True, Value => (Omega => Omega, Zeta => Zeta));
   end From_Period;

   function Input_Energy_Spectrum
     (Ag       : Load_Array;
      Dt, Zeta : Real;
      Periods  : Load_Array;
      Out_Rows : in out Row2_Array) return Status
   is
      S    : Status := Check_Ag (Ag);
      J    : Integer := Out_Rows'First;
      None : Row4_Array (1 .. 0);
      Peak : Real;
   begin
      if S.Ok then
         S := Check_Dt (Dt);
      end if;
      if S.Ok and then not (Is_Finite (Zeta) and then Zeta >= Zero) then
         S := Bad ("zeta", "must be finite and not negative");
      end if;
      if S.Ok and then Periods'Length = 0 then
         S := Bad ("periods", "must not be empty");
      end if;
      if S.Ok then
         for Period of Periods loop
            if not (Is_Finite (Period) and then Period > Zero) then
               S := Bad ("periods", "must be finite and greater than 0");
               exit;
            end if;
         end loop;
      end if;
      if not S.Ok then
         return S;
      elsif Out_Rows'Length < Periods'Length then
         return Bad ("out", "must have at least one row per period");
      end if;
      for Period of Periods loop
         declare
            Sys : constant Sdof_Result := From_Period (Period, Zeta);
         begin
            if not Sys.Ok then
               return (Ok => False, Failure => Sys.Failure);
            end if;
            Energy_Walk (Sys.Value, Dt, Ag, False, None, Peak);
            Out_Rows (J) := [Peak, Math.Sqrt (Two * Peak)];
            J := J + 1;
         end;
      end loop;
      return (Ok => True);
   end Input_Energy_Spectrum;
end Ricemath_Dynamics.Piecewise;
