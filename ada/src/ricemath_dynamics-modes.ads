generic
package Ricemath_Dynamics.Modes with
    SPARK_Mode => Off  --  float arithmetic and math functions
is
   type Vector is array (Integer range <>) of Real;
   subtype Status is Ricemath_Dynamics.Status;
   --  3*n*n scalar slots; counts. Requires representable Natural, no error result.
   function Modes_Work_Len (N : Natural) return Natural
   is (3 * N * N);
   --  K*phi=omega2*M*phi: Cholesky, cyclic Jacobi (30 sweeps), back substitution.
   --  Row-major arrays; omega2 in rad**2/time**2, sorted; M-orthonormal modes
   --  in phi rows, first large entry positive. M must be positive definite.
   --  Errors: valid n, finite k, m, sufficient omega2, phi, work, then
   --  Not_Positive_Definite (column) or Not_Converged (30), in that order.
   function Modes
     (K, M   : Vector;
      N      : Natural;
      Omega2 : in out Vector;
      Phi    : in out Vector;
      Work   : in out Vector) return Status;
end Ricemath_Dynamics.Modes;
