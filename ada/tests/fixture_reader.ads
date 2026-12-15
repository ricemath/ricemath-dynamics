pragma Ada_2022;

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Reader for the .tsv fixture files of tests/fixtures/ (test code).
--  Comment lines start with '#'. The first other line holds the column names.
--  A row with another field count raises Bad_Row, and the message names
--  the file and the line.

package Fixture_Reader
  with SPARK_Mode => Off  --  IEEE nonfinite values in fixture tests
is

   use Ada.Strings.Unbounded;

   Bad_Row : exception;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   subtype Row is Field_Vectors.Vector;

   package Row_Vectors is new
     Ada.Containers.Vectors (Positive, Row, Field_Vectors."=");

   type Table is record
      Columns : Row;
      Rows    : Row_Vectors.Vector;
   end record;

   function Read (Path : String) return Table;

   --  Column index (1 based), or 0 when the name is absent.
   function Column (T : Table; Name : String) return Natural;

   --  A number field as in tests/common: "-" and "nan" give a NaN, "inf" and
   --  "-inf" the infinities. Other text that is not a number raises Bad_Row.
   function Number (Field : String; Where : String := "") return Long_Float;

end Fixture_Reader;
