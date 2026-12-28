Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Dynamics

' A plain test program: no test package. One function of each form of the C# class is called from
' Visual Basic and compared with the data that the C# tests replay, at the tolerance of the C# test.
Module Program
    Private failures As Integer

    Function Main() As Integer
        Run("numbers only", AddressOf NumbersOnly)
        Run("single", AddressOf SingleForm)
        Run("array", AddressOf ArrayForm)
        Run("structure", AddressOf StructureForm)
        Run("measured number", AddressOf MeasuredForm)
        Run("rejected input", AddressOf Rejected)
        Run("page function names", AddressOf PageNames)
        Run("page example", AddressOf PageExample)
        Console.WriteLine(If(failures = 0, "ALL OK", failures.ToString(CultureInfo.InvariantCulture) & " test(s) failed"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok " & name)
        Catch e As Exception
            failures += 1
            Console.WriteLine("FAIL " & name & ": " & e.ToString())
        End Try
    End Sub

    Private Sub That(ok As Boolean, message As String)
        If Not ok Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function Root() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_dynamics.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then
            Throw New InvalidOperationException("repository root not found")
        End If
        Return dir
    End Function

    Private Function Parse(s As String) As Double
        Select Case s
            Case "nan", "-"
                Return Double.NaN
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case Else
                Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Nums(s As String) As Double()
        If s = "-" OrElse s = "" Then
            Return New Double() {}
        End If
        Return s.Split(","c).Select(AddressOf Parse).ToArray()
    End Function

    Private Function Rows(file As String, fn As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In System.IO.File.ReadLines(Path.Combine(Root(), "tests", "fixtures", file))
            If line.StartsWith("#"c) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c As String() = line.Split(vbTab(0))
            If c(0) = fn Then
                result.Add(c)
            End If
        Next
        Return result
    End Function

    Private Function Bound(c As String(), wide As Boolean) As Double
        Dim eps As Double = If(wide, Math.BitIncrement(1.0) - 1.0, CDbl(MathF.BitIncrement(1.0F) - 1.0F))
        Return Parse(c(9)) * eps * Parse(c(8))
    End Function

    Private Function Records() As Dictionary(Of String, Double())
        Dim result As New Dictionary(Of String, Double())
        For Each line As String In System.IO.File.ReadLines(Path.Combine(Root(), "tests", "fixtures", "records.tsv"))
            Dim c As String() = line.Split(vbTab(0))
            If Not line.StartsWith("#"c) AndAlso c.Length = 2 AndAlso c(0) <> "record" Then
                result(c(0)) = Nums(c(1))
            End If
        Next
        Return result
    End Function

    ' Compares one value or throws. Rows with an error are checked in Rejected.
    Private Sub Check(c As String(), got As Double, wide As Boolean)
        Dim o As Double = Parse(c(7))
        Dim b As Double = Bound(c, wide)
        That(Math.Abs(got - o) <= b, c(0) & " " & c(2) & " index " & c(5) & ": got " & got.ToString("R", CultureInfo.InvariantCulture) & " oracle " & c(7))
    End Sub

    Private Sub NumbersOnly()
        Dim n As Integer = 0
        For Each c As String() In Rows("cases.tsv", "rayleigh_ratio")
            If c(6) <> "-" Then
                Continue For
            End If
            Dim a As Double() = Nums(c(3))
            Check(c, Dynamics.RayleighRatio(a(0), a(1), a(2)), True)
            n += 1
        Next
        That(n > 1, "rows " & n.ToString(CultureInfo.InvariantCulture))
    End Sub

    Private Sub SingleForm()
        Dim n As Integer = 0
        For Each c As String() In Rows("cases_f32.tsv", "rayleigh_ratio")
            If c(6) <> "-" Then
                Continue For
            End If
            Dim a As Double() = Nums(c(3))
            Dim r As Single = Dynamics.RayleighRatio(CSng(a(0)), CSng(a(1)), CSng(a(2)))
            Check(c, CDbl(r), False)
            n += 1
        Next
        That(n > 1, "rows " & n.ToString(CultureInfo.InvariantCulture))
    End Sub

    Private Sub ArrayForm()
        Dim n As Integer = 0
        For Each c As String() In Rows("cases.tsv", "srss")
            If c(6) <> "-" Then
                Continue For
            End If
            Dim a As Double() = Nums(c(3))
            Check(c, Dynamics.Srss(a), True)
            n += 1
        Next
        That(n > 1, "rows " & n.ToString(CultureInfo.InvariantCulture))
    End Sub

    Private Sub StructureForm()
        Dim n As Integer = 0
        For Each c As String() In Rows("cases.tsv", "free_response")
            If c(6) <> "-" Then
                Continue For
            End If
            Dim a As Double() = Nums(c(3))
            Dim sys As New Sdof(a(0), a(1))
            Dim y As Double() = Dynamics.FreeResponse(sys, a(2), a(3), a(4))
            Check(c, y(Integer.Parse(c(5), CultureInfo.InvariantCulture)), True)
            n += 1
        Next
        That(n > 1, "rows " & n.ToString(CultureInfo.InvariantCulture))
    End Sub

    Private Function Close(a As Double, b As Double) As Boolean
        Return Math.Abs(a - b) <= 1.0E-9 * Math.Max(Math.Max(Math.Abs(a), Math.Abs(b)), 1.0E-12)
    End Function

    Private Sub MeasuredForm()
        Dim n As Integer = 0
        For Each line As String In System.IO.File.ReadLines(Path.Combine(Root(), "tests", "data", "uncertain_reference.tsv"))
            If line.Length = 0 OrElse line(0) = "#"c Then
                Continue For
            End If
            Dim c As String() = line.Split(vbTab(0))
            If c(0) <> "rayleigh_ratio" Then
                Continue For
            End If
            Dim x As Double() = Nums(c(2))
            Dim grad As Double() = Nums(c(4))
            Dim u As Uncertain = Dynamics.RayleighRatioPropagate(x, New Double(x.Length - 1) {}, Nothing)(Integer.Parse(c(1), CultureInfo.InvariantCulture))
            That(Close(u.Value, Parse(c(3))), line & ": value " & u.Value.ToString("R", CultureInfo.InvariantCulture))
            For i As Integer = 0 To grad.Length - 1
                Dim tiny As Boolean = Math.Abs(u.Gradient(i)) < 1.0E-13 AndAlso Math.Abs(grad(i)) < 1.0E-13
                That(Close(u.Gradient(i), grad(i)) OrElse tiny, line & ": gradient " & i.ToString(CultureInfo.InvariantCulture))
            Next
            n += 1
        Next
        That(n > 2, "rows " & n.ToString(CultureInfo.InvariantCulture))
        Dim m As Uncertain = Dynamics.RayleighRatio(New Measured(0.5, 0.01), Measured.Exact(0.002), Measured.Exact(10.0))
        That(m.StdDev > 0.0 AndAlso m.IsAvailable, "standard deviation of a measured input")
        Dim near As Uncertain = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), New Measured(1.0, 0.6))
        That(near.Warnings.Count = 1 AndAlso near.Warnings(0) = "near_limit: omega", "warning " & near.ToString())
    End Sub

    Private Function KindOf(s As String) As ErrorKind
        Return CType([Enum].Parse(GetType(ErrorKind), s), ErrorKind)
    End Function

    Private Sub Rejected()
        Dim n As Integer = 0
        For Each c As String() In Rows("cases.tsv", "rayleigh_ratio")
            If c(6) = "-" Then
                Continue For
            End If
            Dim want As String() = c(6).Split(":"c)
            Dim a As Double() = Nums(c(3))
            Dim caught As DynamicsException = Nothing
            Try
                Dynamics.RayleighRatio(a(0), a(1), a(2))
            Catch e As DynamicsException
                caught = e
            End Try
            That(caught IsNot Nothing, c(2) & ": no exception")
            That(caught.Kind = KindOf(want(0)), c(2) & ": kind " & caught.Kind.ToString())
            That(want.Length < 2 OrElse caught.Field = want(1), c(2) & ": field " & caught.Field)
            n += 1
        Next
        That(n > 0, "no error rows")
        Dim e2 As DynamicsException = Nothing
        Try
            Dynamics.SdofFromPeriod(-1.0, 0.05)
        Catch e As DynamicsException
            e2 = e
        End Try
        That(e2 IsNot Nothing AndAlso e2.Kind = ErrorKind.InvalidInput AndAlso e2.Field = "period", "SdofFromPeriod error")
    End Sub

    Private Function PageText() As String
        Return File.ReadAllText(Path.Combine(Root(), "vb", "README.md"))
    End Function

    Private Sub PageNames()
        Dim text As String = PageText()
        Dim skip As New HashSet(Of String)
        For Each m As Match In Regex.Matches(text, "(?m)^Not in this language:(.*)$")
            For Each part As String In Regex.Split(m.Groups(1).Value.Replace("`", ""), "[,\s]+")
                skip.Add(part.Trim("."c))
            Next
        Next
        Dim names As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Dynamics).GetMethods(BindingFlags.Public Or BindingFlags.Static Or BindingFlags.DeclaredOnly)
            names.Add(m.Name)
        Next
        Dim found As Integer = 0
        Dim inFunctions As Boolean = False
        For Each line As String In text.Split(ChrW(10))
            If line.StartsWith("## ", StringComparison.Ordinal) Then
                inFunctions = line.Trim() = "## Functions"
            ElseIf inFunctions AndAlso line.StartsWith("### ", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Trim().Trim("`"c)
                That(names.Contains(name), "the page names " & name & ", the assembly has no such function")
                found += 1
            End If
        Next
        That(found > 40, "functions on the page: " & found.ToString(CultureInfo.InvariantCulture))
    End Sub

    Private Sub PageExample()
        Dim path1 As String = Path.Combine(Root(), "target", "vb", "example.out")
        Dim m As Match = Regex.Match(PageText(), "This is what it prints:\n\n```text\n(.*?)```", RegexOptions.Singleline)
        That(m.Success, "no output block in vb/README.md")
        That(File.Exists(path1), "the gate writes target/vb/example.out before the tests")
        That(File.ReadAllText(path1).Replace(vbCrLf, vbLf) = m.Groups(1).Value, "the output of the example differs from the page")
        Dim code As Match = Regex.Match(PageText(), "```vb\n(.*?)```", RegexOptions.Singleline)
        That(code.Success, "no vb block in vb/README.md")
        Dim file1 As String = File.ReadAllText(Path.Combine(Root(), "vb", "example", "Program.vb")).Replace(vbCrLf, vbLf)
        That(file1 = code.Groups(1).Value, "vb/example/Program.vb differs from the first vb block of the page")
    End Sub
End Module
