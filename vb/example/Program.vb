Imports RiceMath.Dynamics

Module Example
    Sub Main()
        Dim tank As Sdof = Dynamics.SdofFromPeriod(0.5, 0.05)
        Dim state As Double() = Dynamics.FreeResponse(tank, 1.0, 0.0, 0.25)
        Console.WriteLine("omega = " & tank.Omega.ToString("F4", Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine("u = " & state(0).ToString("F4", Globalization.CultureInfo.InvariantCulture) &
            ", v = " & state(1).ToString("F4", Globalization.CultureInfo.InvariantCulture) &
            ", a = " & state(2).ToString("F4", Globalization.CultureInfo.InvariantCulture))
        Try
            Dynamics.SdofFromPeriod(-1.0, 0.05)
        Catch e As DynamicsException
            Console.WriteLine("kind = " & e.Kind.ToString() & ", field = " & e.Field)
        End Try

        Dim plain As Double = Dynamics.RayleighRatio(0.5, 0.002, 10.0)
        Dim measured As Uncertain = Dynamics.RayleighRatio(New Measured(0.5, 0.01), Measured.Exact(0.002), Measured.Exact(10.0))
        Console.WriteLine("plain = " & plain.ToString("F4", Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine("measured = " & measured.Value.ToString("F4", Globalization.CultureInfo.InvariantCulture) &
            " +/- " & measured.StdDev.ToString("F4", Globalization.CultureInfo.InvariantCulture))
        Dim near As Uncertain = Dynamics.RayleighRatio(Measured.Exact(0.5), Measured.Exact(0.002), New Measured(1.0, 0.6))
        Console.WriteLine("warning = " & near.Warnings(0))
    End Sub
End Module
