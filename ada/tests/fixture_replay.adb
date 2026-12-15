pragma Ada_2022;

with Ada.Unchecked_Conversion;

package body Fixture_Replay
  with SPARK_Mode => Off  --  IEEE nonfinite values in fixture tests
is

   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_32;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function To_Bits32 is new
     Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);

   function Bits (X : Long_Float) return Interfaces.Unsigned_64
   is (To_Bits (X));

   function Bits32 (X : Float) return Interfaces.Unsigned_32
   is (To_Bits32 (X));

   --  Two parameters, so the compiler does not fold the test X /= X.
   function Is_NaN (X, Y : Long_Float) return Boolean
   is (X /= Y);

   function Same_Bits (A, B : Long_Float) return Boolean
   is (Bits (A) = Bits (B) or else (Is_NaN (A, A) and then Is_NaN (B, B)));

   function Same_Bits32 (A, B : Float) return Boolean
   is (Bits32 (A) = Bits32 (B)
       or else (Is_NaN (Long_Float (A), Long_Float (A))
                and then Is_NaN (Long_Float (B), Long_Float (B))));

   function Route_O (Y, O, Scale, K, Eps : Long_Float) return Boolean
   is (not Is_NaN (Y, Y) and then not (abs (Y - O) > K * Eps * Scale));

   function Route_X (Y, X, O, Scale, K, Eps : Long_Float) return Boolean
   is (not Is_NaN (Y, Y)
       and then not (abs (Y - X) > K * Eps * Scale + abs (X - O)));

end Fixture_Replay;
