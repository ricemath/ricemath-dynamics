Imports System.Globalization
Imports RiceMath.Dynamics

Module Example
    Function F4(x As Double) As String
        Return x.ToString("F4", CultureInfo.InvariantCulture)
    End Function

    Sub Main()
        Dim tank As Sdof = Dynamics.SdofFromPeriod(0.5, 0.05)
        Dim state As Double() = Dynamics.FreeResponse(tank, 1.0, 0.0, 0.25)
        Console.WriteLine("omega = " & F4(tank.Omega))
        Console.WriteLine("u = " & F4(state(0)) & ", v = " & F4(state(1)) & ", a = " & F4(state(2)))
        Try
            Dynamics.SdofFromPeriod(-1.0, 0.05)
        Catch e As DynamicsException
            Console.WriteLine("kind = " & e.Kind.ToString() & ", field = " & e.Field)
        End Try

        Dim plain As Double = Dynamics.RayleighRatio(0.5, 0.002, 10.0)
        Dim reading As Uncertain = Dynamics.RayleighRatio(New Measured(0.5, 0.01), Measured.Exact(0.002), Measured.Exact(10.0))
        Console.WriteLine("plain = " & F4(plain))
        Console.WriteLine("measured = " & F4(reading.Value) & " +/- " & F4(reading.StdDev))
        Dim near As Uncertain = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), New Measured(1.0, 0.6))
        Console.WriteLine("warning = " & near.Warnings(0))
    End Sub
End Module
