Imports System
Imports System.Globalization
Imports RiceMath.HepSpectral

Module Program
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture

        ' Pileup: on average 2 particles, each deposits 1 or 2 units with equal chance.
        Dim deposits As Double() = {0.0, 0.5, 0.5}
        Dim p As Double() = HepSpectral.CompoundPoisson(2.0, deposits, 6)
        Console.WriteLine(String.Join(" ", Array.ConvertAll(p, Function(v As Double) v.ToString("F4", inv))))

        ' Most probable energy loss of the Landau-Gauss shape.
        Dim mode As Double = HepSpectral.LangausMode(New Langaus(Of Double)(1.0, 0.1, 0.05))
        Console.WriteLine(mode.ToString("F4", inv))
    End Sub
End Module
