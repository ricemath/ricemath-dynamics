with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Piecewise;

package body Ricemath_Dynamics.Spectrum
  with SPARK_Mode => Off  --  float arithmetic over sampled records
is
   package Motion is new Ricemath_Dynamics.Free;
   package Steps is new Ricemath_Dynamics.Piecewise;

   function Bad (Name, Reason : String) return Status
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Check_Dt (Dt : Real) return Status
   is (if Is_Finite (Dt) and then Dt > Zero
       then (Ok => True)
       else Bad ("dt", "must be finite and greater than 0"));

   function Check_Zeta (Name : String; Zeta : Real) return Status
   is (if Is_Finite (Zeta) and then Zeta >= Zero
       then (Ok => True)
       else Bad (Name, "must be finite and not negative"));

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

   function Check_Periods (Periods : Load_Array) return Status is
   begin
      if Periods'Length = 0 then
         return Bad ("periods", "must not be empty");
      end if;
      for V of Periods loop
         if not (Is_Finite (V) and then V > Zero) then
            return Bad ("periods", "must be finite and greater than 0");
         end if;
      end loop;
      return (Ok => True);
   end Check_Periods;

   --  The checks that both functions make first, in the Rust order.
   function Check_Common
     (Ag : Load_Array; Dt, Zeta : Real; Periods : Load_Array) return Status
   is
      S : Status := Check_Ag (Ag);
   begin
      if S.Ok then
         S := Check_Dt (Dt);
      end if;
      if S.Ok then
         S := Check_Zeta ("zeta", Zeta);
      end if;
      return (if S.Ok then Check_Periods (Periods) else S);
   end Check_Common;

   --  Sdof::from_period: period, zeta, then omega = 2 pi / period.
   function From_Period (Period, Zeta : Real) return Sdof_Result is
      Omega : constant Real := Tau / Period;
   begin
      if not (Is_Finite (Period) and then Period > Zero) then
         return
           (Ok      => False,
            Failure => Invalid ("period", "must be finite and greater than 0"));
      end if;
      declare
         S : constant Status := Check_Zeta ("zeta", Zeta);
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         elsif not (Is_Finite (Omega) and then Omega > Zero) then
            return
              (Ok      => False,
               Failure =>
                 Invalid ("omega", "must be finite and greater than 0"));
         elsif Omega < Min_Positive then
            return
              (Ok      => False,
               Failure => Invalid ("omega", "must not be subnormal"));
         end if;
         return (Ok => True, Value => (Omega => Omega, Zeta => Zeta));
      end;
   end From_Period;

   function Response_Spectrum
     (Ag       : Load_Array;
      Dt, Zeta : Real;
      Periods  : Load_Array;
      Out_Rows : in out Row3_Array) return Status
   is
      S : constant Status := Check_Common (Ag, Dt, Zeta, Periods);
      J : Integer := Out_Rows'First;
   begin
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
            declare
               Peak : constant Steps.Peak_Result :=
                 Steps.Piecewise_Peak
                   (Sys.Value, Dt, Steps.Load_Array (Ag));
               W    : constant Real := Sys.Value.Omega;
            begin
               if not Peak.Ok then
                  return (Ok => False, Failure => Peak.Failure);
               end if;
               Out_Rows (J) :=
                 [Peak.Value, W * Peak.Value, W * (W * Peak.Value)];
               J := J + 1;
            end;
         end;
      end loop;
      return (Ok => True);
   end Response_Spectrum;

   --  One exact step of the total-motion state (u, v) over Dt.
   procedure Advance
     (U, V : in out Real; Prev, Ground, Dt, Zeta, Omega, EC, ES : Real)
   is
      W2  : constant Real := Omega * Omega;
      Dp  : constant Real := -Ground + Prev;
      Up0 : constant Real :=
        -Prev / W2 - Two * (Zeta * Omega) * Dp / (Dt * W2 * W2);
      Vp  : constant Real := Dp / (Dt * W2);
      X0  : constant Real := U - Up0;
      Y0  : constant Real := V - Vp;
      Un  : constant Real :=
        Up0 + Dp / W2 + (EC * X0 + ES * (Y0 + Zeta * Omega * X0));
      Vn  : constant Real :=
        Vp + (EC * Y0 - ES * (Zeta * Omega * Y0 + W2 * X0));
   begin
      U := Un;
      V := Vn;
   end Advance;

   --  Peaks [SV, SA] of one system over the whole record; fills Work.
   function Total_Peaks
     (Sys  : Sdof;
      Ag   : Load_Array;
      Dt   : Real;
      Work : in out Row3_Array) return Row2
   is
      Omega        : constant Real := Sys.Omega;
      W2           : constant Real := Omega * Omega;
      Damping      : constant Real := Two * Sys.Zeta * Omega;
      EC, ES       : Real;
      U, V, SV, SA : Real := Zero;
      Prev         : Real := Ag (Ag'First);
      Acc          : Real;
      J            : Integer := Work'First;
   begin
      Motion.Transition (Sys, Dt, EC, ES);
      for I in Ag'Range loop
         if I > Ag'First then
            Advance (U, V, Prev, Ag (I), Dt, Sys.Zeta, Omega, EC, ES);
         end if;
         Acc := -Ag (I) - Damping * V - W2 * U;
         Work (J) := [U, V, Acc];
         SV := Max (SV, Abs_Value (V));
         SA := Max (SA, Abs_Value (Acc + Ag (I)));
         Prev := Ag (I);
         J := J + 1;
      end loop;
      return [SV, SA];
   end Total_Peaks;

   function Response_Spectrum_Total
     (Ag       : Load_Array;
      Dt, Zeta : Real;
      Periods  : Load_Array;
      Work     : in out Row3_Array;
      Out_Rows : in out Row2_Array) return Status
   is
      S : constant Status := Check_Common (Ag, Dt, Zeta, Periods);
      J : Integer := Out_Rows'First;
   begin
      if not S.Ok then
         return S;
      elsif Work'Length < Ag'Length then
         return Bad ("work", "must have at least one row per sample");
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
            Out_Rows (J) := Total_Peaks (Sys.Value, Ag, Dt, Work);
            J := J + 1;
         end;
      end loop;
      return (Ok => True);
   end Response_Spectrum_Total;
end Ricemath_Dynamics.Spectrum;
