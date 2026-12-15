generic
package Ricemath_Dynamics.Modal with
    SPARK_Mode => Off  --  float arithmetic and math functions
is
   type Vector is array (Integer range <>) of Real;
   type Row3 is array (Positive range 1 .. 3) of Real;
   type Work_Array is array (Integer range <>) of Row3;
   type Pair_Array is array (Integer range <>) of Pair;
   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Returns [gamma, m_eff]: gamma = phi'M iota / phi'M phi; m_eff = gamma *
   --  phi'M iota. M is row by row; only n*n and n values are read.
   --  Units: m mass; iota dimensionless; gamma 1/unit of phi; m_eff mass.
   --  Invalid_Input in order: n (zero); m, phi, iota (short or nonfinite,
   --  one slice after the other); phi (modal mass not positive).
   function Participation
     (M : Vector; N : Natural; Phi, Iota : Vector) return Pair_Result;

   --  sqrt (sum r(i)**2), scaled by the largest magnitude. Units of r.
   --  Invalid_Input r: empty or nonfinite.
   function Srss (R : Vector) return Real_Result;

   --  8 z**2 (1+b) b**1.5 / ((1-b**2)**2 + 4 z**2 b (1+b)**2), b = wj/wi.
   --  Dimensionless. Invalid_Input in order: beta, zeta (finite, > 0), zeta
   --  (coefficient not representable).
   function Cqc_Correlation (Beta, Zeta : Real) return Real_Result;

   --  sqrt (max (sum_ij rho_ij r_i r_j, 0)), scaled. Units of r; omega
   --  radians/time (ratios only); zeta dimensionless.
   --  Invalid_Input in order: r, omega (length, then each > 0), zeta.
   function Cqc (R, Omega : Vector; Zeta : Real) return Real_Result;

   --  out(k) = -sum_j phi(j*n+dof) gamma(j) D_j(t_k), D_j from rest with
   --  omega_j = sqrt (omega2(j)). Units: ag length/time**2; dt time;
   --  out length. Dof counts from 0. Work holds the last mode (3 rows each).
   --  Invalid_Input in order: n; omega2, phi, gamma (short); ag (empty);
   --  work, out (short); omega2 (> 0); dof; phi, gamma (finite); zeta; ag; dt.
   --  A failed call writes nothing. Places past the record stay unchanged.
   function Modal_Time_History
     (Omega2   : Vector;
      Phi      : Vector;
      N        : Natural;
      Gamma    : Vector;
      Zeta     : Real;
      Ag       : Vector;
      Dt       : Real;
      Dof      : Natural;
      Work     : in out Work_Array;
      Out_Data : in out Vector) return Status;

   --  Complex displacement for a force proportional to exp (i w t):
   --  sum_j phi_j (phi_j'f) / (omega_j**2 - w**2 + i 2 zeta omega_j w).
   --  Units: w radians/time; omega2 radians**2/time**2; phi 1/sqrt(mass).
   --  Out pairs are [re, im] in length. Invalid_Input in order: n; omega2,
   --  phi, force, out (short); omega2 (> 0); phi, force (finite); zeta, w
   --  (finite, >= 0); w (undamped resonance). A failed call writes nothing.
   function Modal_Force_Frf
     (Omega2   : Vector;
      Phi      : Vector;
      N        : Natural;
      Zeta     : Real;
      Force    : Vector;
      W        : Real;
      Out_Data : in out Pair_Array) return Status;

   --  Relative displacement per unit ground acceleration (time**2):
   --  -sum_j phi_j gamma_j / (omega_j**2 - w**2 + i 2 zeta omega_j w).
   --  Errors as Modal_Force_Frf, with gamma in the place of force.
   function Modal_Ground_Frf
     (Omega2   : Vector;
      Phi      : Vector;
      N        : Natural;
      Gamma    : Vector;
      Zeta     : Real;
      W        : Real;
      Out_Data : in out Pair_Array) return Status;
end Ricemath_Dynamics.Modal;
