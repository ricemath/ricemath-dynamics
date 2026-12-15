with Ada.Characters.Latin_1;
with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Doc_Example;

procedure Doc_Tests is
   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   use Line_Vectors;

   Doc_Path      : constant String := "../docs/ada.md";
   Code_Marker   : constant String :=
     "<!-- example code: ada/examples/doc_example.adb -->";
   Output_Marker : constant String := "<!-- example output -->";
   LF            : constant Character := Ada.Characters.Latin_1.LF;

   function Read_Lines (Path : String) return Vector is
      File  : Ada.Text_IO.File_Type;
      Lines : Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Lines.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Lines;
   end Read_Lines;

   function Split (S : String) return Vector is
      Lines : Vector;
      First : Positive := S'First;
   begin
      for I in S'Range loop
         if S (I) = LF then
            Lines.Append (S (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      if First <= S'Last then
         Lines.Append (S (First .. S'Last));
      end if;
      return Lines;
   end Split;

   function Image (N : Integer) return String
   is (Ada.Strings.Fixed.Trim (Integer'Image (N), Ada.Strings.Left));

   function Contains (V : Vector; Text : String) return Boolean is
   begin
      for L of V loop
         if Ada.Strings.Fixed.Index (L, Text) /= 0 then
            return True;
         end if;
      end loop;
      return False;
   end Contains;

   --  The first code line: marker, blank line, fence, then code.
   function Block_First (Doc : Vector; Marker : String) return Natural is
   begin
      for K in Doc.First_Index .. Doc.Last_Index loop
         if Doc (K) = Marker then
            return K + 3;
         end if;
      end loop;
      return 0;
   end Block_First;

   --  Empty when the block equals Expected. Else the line of the document.
   function Compare
     (Doc : Vector; Marker : String; Expected : Vector) return String
   is
      First : constant Natural := Block_First (Doc, Marker);
   begin
      if First = 0 then
         return "docs/ada.md has no marker " & Marker;
      end if;
      for K in 0 .. Natural (Expected.Length) - 1 loop
         declare
            At_Line : constant Natural := First + K;
            Want    : constant String := Expected (Expected.First_Index + K);
         begin
            if At_Line > Doc.Last_Index or else Doc (At_Line) /= Want then
               return
                 "docs/ada.md line "
                 & Image (At_Line)
                 & " differs; expected: "
                 & Want;
            end if;
         end;
      end loop;
      if First + Natural (Expected.Length) > Doc.Last_Index
        or else Doc (First + Natural (Expected.Length)) /= "```"
      then
         return
           "docs/ada.md line "
           & Image (First + Natural (Expected.Length))
           & " is an extra line";
      end if;
      return "";
   end Compare;

   --  Given the example files, when compared, then the page shows them.
   procedure Example_Equals_Page is
      Doc      : constant Vector := Read_Lines (Doc_Path);
      Code     : constant String :=
        Compare (Doc, Code_Marker, Read_Lines ("examples/doc_example.adb"));
      Out_Text : constant String :=
        Compare (Doc, Output_Marker, Split (Doc_Example.Output));
   begin
      Assert (Code = "", Code);
      Assert (Out_Text = "", Out_Text);
   end Example_Equals_Page;

   --  Given one changed output line, when compared, then the line is named.
   procedure Changed_Line_Is_Named is
      Doc   : Vector := Read_Lines (Doc_Path);
      First : constant Natural := Block_First (Doc, Output_Marker);
   begin
      Assert (First > 0, "output block exists");
      Doc.Replace_Element (First + 1, "harmonic rd = 0.000000");
      declare
         Msg : constant String :=
           Compare (Doc, Output_Marker, Split (Doc_Example.Output));
      begin
         Assert (Msg /= "", "a changed line fails");
         Assert
           (Ada.Strings.Fixed.Index (Msg, "line " & Image (First + 1)) /= 0,
            "the message names the line: " & Msg);
      end;
   end Changed_Line_Is_Named;

   --  Given the library specs, when scanned, then each public function and
   --  procedure has its name in backticks in the page.
   procedure Every_Function_Is_Listed is
      Doc    : constant Vector := Read_Lines (Doc_Path);
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
   begin
      Ada.Directories.Start_Search
        (Search,
         "src",
         "*.ads",
         [Ada.Directories.Ordinary_File => True, others => False]);
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         for L of Read_Lines (Ada.Directories.Full_Name (Item)) loop
            for Idx in 1 .. 2 loop
               declare
                  Kind : constant String :=
                    (if Idx = 1 then "function " else "procedure ");
               begin
                  if L'Length > 3 + Kind'Length
                    and then L (L'First .. L'First + 2) = "   "
                    and then L (L'First + 3 .. L'First + 2 + Kind'Length)
                             = Kind
                  then
                     declare
                        Rest : constant String :=
                          L (L'First + 3 + Kind'Length .. L'Last);
                        Stop : Natural := Rest'First;
                     begin
                        while Stop <= Rest'Last
                          and then Rest (Stop) not in ' ' | '(' | ';'
                        loop
                           Stop := Stop + 1;
                        end loop;
                        Count := Count + 1;
                        Assert
                          (Contains
                             (Doc, "`" & Rest (Rest'First .. Stop - 1) & "`"),
                           "docs/ada.md does not name "
                           & Rest (Rest'First .. Stop - 1));
                     end;
                  end if;
               end;
            end loop;
         end loop;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count > 30, "the scan found the public subprograms");
   end Every_Function_Is_Listed;

   --  Given the Alire file, when read, then it has each field of the index.
   procedure Alire_Fields is
      Lines : constant Vector := Read_Lines ("alire.toml");
      Desc  : constant String := "description = """;
   begin
      for L of Lines loop
         if L'Length > Desc'Length
           and then L (L'First .. L'First + Desc'Length - 1) = Desc
         then
            Assert
              (L'Length - Desc'Length - 1 in 1 .. 72,
               "description has 1 to 72 characters");
         end if;
      end loop;
      Assert (Contains (Lines, Desc), "description");
      Assert (Contains (Lines, "long-description = """), "long-description");
      Assert
        (Contains (Lines, "https://ricemath.com/dynamics"),
         "link to the page");
      Assert
        (Contains (Lines, "website = ""https://ricemath.com/dynamics"""),
         "website");
      Assert (Contains (Lines, "authors = [""Kevin J. Rice""]"), "authors");
      Assert
        (Contains
           (Lines, "maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         "maintainers");
      Assert
        (Contains (Lines, "maintainers-logins = [""justanyone""]"),
         "maintainers-logins");
      Assert (Contains (Lines, "licenses = "), "licenses");
      Assert (Contains (Lines, "tags = ["), "tags");
   end Alire_Fields;
begin
   Example_Equals_Page;
   Changed_Line_Is_Named;
   Every_Function_Is_Listed;
   Alire_Fields;
end Doc_Tests;
