pragma Ada_2022;

generic
package Ricemath_Dynamics.Modes with
    SPARK_Mode => Off  --  float arithmetic and math functions
is
   type Vector is array (Integer range <>) of Real;

   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  Length of the work array that Modes needs: 3*n*n scalar slots.
   --  Units: counts. Requires 3*n*n to fit in Natural; no result error.
   function Modes_Work_Len (N : Natural) return Natural
   is (3 * N * N);

   --  Solves K phi = omega2 M phi for symmetric K and positive definite M.
   --  Method: Cholesky M = L L', reduction to a standard problem, cyclic
   --  Jacobi (at most 30 sweeps), back substitution. Row-major n by n
   --  arrays; omega2 in rad**2/time**2, sorted up; phi holds one mode in
   --  each row with M-orthonormal scaling; the first large entry is positive.
   --  Errors in order: n (positive, fits), k, m finite, lengths of omega2,
   --  phi, work, then Not_Positive_Definite (column) and Not_Converged (30).
   function Modes
     (K, M   : Vector;
      N      : Natural;
      Omega2 : in out Vector;
      Phi    : in out Vector;
      Work   : in out Vector) return Status;
end Ricemath_Dynamics.Modes;
