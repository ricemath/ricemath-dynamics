pragma Ada_2022;

with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader
  with SPARK_Mode => Off  --  IEEE nonfinite values in fixture tests
is

   Tab : constant Character := Character'Val (9);

   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Infinity     : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);
   Not_A_Number : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);

   function Split (Line : String; Sep : Character) return Row is
      Result : Row;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            Result.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      use type Ada.Containers.Count_Type;
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : Row;
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            else
               Fields := Split (Line, Tab);
               if Result.Columns.Is_Empty then
                  Result.Columns := Fields;
               elsif Fields.Length /= Result.Columns.Length then
                  raise Bad_Row
                    with
                      Path
                      & ":"
                      & Natural'Image (Number)
                      & ": row has"
                      & Ada.Containers.Count_Type'Image (Fields.Length)
                      & " fields; want"
                      & Ada.Containers.Count_Type'Image
                          (Result.Columns.Length);
               else
                  Result.Rows.Append (Fields);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Number (Field : String; Where : String := "") return Long_Float is
   begin
      if Field = "-" or else Field = "nan" or else Field = "NaN" then
         return Not_A_Number;
      elsif Field = "inf" or else Field = "+inf" then
         return Infinity;
      elsif Field = "-inf" then
         return -Infinity;
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Bad_Row with Where & ": bad number """ & Field & """";
   end Number;

end Fixture_Reader;
