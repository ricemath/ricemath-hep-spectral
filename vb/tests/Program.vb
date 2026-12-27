Imports System
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.HepSpectral

' Replay test in plain Visual Basic. It calls one function of each form of the C# class
' and compares with tests/fixtures/values.tsv at the tolerance of csharp/tests/Program.cs.
Module Program
    Private ReadOnly Eps As Double = Math.BitIncrement(1.0) - 1.0
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture
    Private Failures As Integer

    Private Function FindRoot() As String
        Dim dir As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
        Do While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir.FullName, "tests", "fixtures", "values.tsv"))
            dir = dir.Parent
        Loop
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir.FullName
    End Function

    Private Function Num(s As String) As Double
        Return Double.Parse(s, Inv)
    End Function

    Private Function ListOf(s As String) As Double()
        Return s.Split(","c).Where(Function(t As String) t.Length > 0).Select(Function(t As String) Num(t)).ToArray()
    End Function

    Private Function Rows(root As String, name As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv"))
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) = name AndAlso c(2).Length = 0 Then result.Add(c)
        Next
        Check(result.Count > 0, "no fixture rows for " & name)
        Return result
    End Function

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Sub Close(got As Double(), want As Double(), limit As Double, label As String)
        Check(got.Length = want.Length, label & ": length " & got.Length.ToString(Inv) & " vs " & want.Length.ToString(Inv))
        For i As Integer = 0 To want.Length - 1
            Check(Math.Abs(got(i) - want(i)) <= limit, label & "[" & i.ToString(Inv) & "]: " & got(i).ToString("R", Inv) & " vs " & want(i).ToString("R", Inv))
        Next
    End Sub

    Private Sub Run(name As String, body As Action)
        Try
            body()
            Console.WriteLine("ok " & name)
        Catch e As Exception
            Failures += 1
            Console.WriteLine("FAIL " & name & ": " & e.Message)
        End Try
    End Sub

    Private Function Main() As Integer
        Dim root As String = FindRoot()

        Run("numbers only: LangausPdf and LangausCdf fixtures", Sub()
                                                                    For Each r As String() In Rows(root, "langaus")
                                                                        Dim a As String() = r(1).Split(";"c)
                                                                        Dim x As Double = Num(a(0))
                                                                        Dim q As New Langaus(Of Double)(0.0, 1.0, Num(a(1)))
                                                                        Close({HepSpectral.LangausPdf(x, q), HepSpectral.LangausCdf(x, q)}, ListOf(r(3)), 256 * Eps * Num(r(4)), "langaus")
                                                                    Next
                                                                End Sub)

        Run("array: Smear fixtures", Sub()
                                         For Each r As String() In Rows(root, "smear")
                                             Dim a As String() = r(1).Split(";"c)
                                             Close(HepSpectral.Smear(ListOf(a(2)), Num(a(0)), Num(a(1))), ListOf(r(3)), 256 * Eps * Num(r(4)), "smear")
                                         Next
                                     End Sub)

        Run("Single: Smear agrees with the Double form", Sub()
                                                            Dim d As Double() = HepSpectral.Smear(New Double() {0.1, 0.5, 1.0, 0.5, 0.1}, 1.0, 0.7)
                                                            Dim f As Single() = HepSpectral.Smear(New Single() {0.1F, 0.5F, 1.0F, 0.5F, 0.1F}, 1.0F, 0.7F)
                                                            Check(f.Length = d.Length, "length")
                                                            For i As Integer = 0 To d.Length - 1
                                                                Check(Math.Abs(d(i) - CDbl(f(i))) < 0.00001, "smear f32 " & i.ToString(Inv))
                                                            Next
                                                        End Sub)

        Run("record: Thrust fixtures", Sub()
                                           Dim count As Integer = 0
                                           For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "event_shapes.tsv")).Skip(2)
                                               Dim c As String() = line.Split(ControlChars.Tab)
                                               If c(0) = "thrust" AndAlso c(2).Length = 0 Then
                                                   count += 1
                                                   Dim t As ThrustResult(Of Double) = HepSpectral.Thrust(ListOf(c(1).Split(";"c)(0)))
                                                   Close({t.Thrust, t.Major, t.Minor}, ListOf(c(3)), 256 * Eps, "thrust")
                                               End If
                                           Next
                                           Check(count > 0, "no thrust rows")
                                       End Sub)

        Run("measured number with standard deviation: SmearU", Sub()
                                                                   Dim u As Uncertain(Of Double) = HepSpectral.SmearU(New Double() {0.1, 0.5, 1.0, 0.5, 0.1}, New Double() {0.01, 0.01, 0.01, 0.01, 0.01}, 1.0, 0.7)
                                                                   Dim plain As Double() = HepSpectral.Smear(New Double() {0.1, 0.5, 1.0, 0.5, 0.1}, 1.0, 0.7)
                                                                   Close(u.Value, plain, 256 * Eps, "value of SmearU")
                                                                   Check(u.StdDev.Length = 5 AndAlso u.StdDev.All(Function(v As Double) v >= 0.0), "std dev")
                                                               End Sub)

        Run("rejected input throws an exception with kind and field", Sub()
                                                                          Dim caught As HepSpectralException = Nothing
                                                                          Try
                                                                              HepSpectral.Smear(New Double() {1.0, 2.0, 3.0}, -1.0, 0.1)
                                                                          Catch e As HepSpectralException
                                                                              caught = e
                                                                          End Try
                                                                          Check(caught IsNot Nothing, "no exception")
                                                                          Check(caught.Kind = HepSpectralErrorKind.Invalid, "kind " & caught.Kind.ToString())
                                                                          Check(caught.Name = "step", "name " & caught.Name)
                                                                          Check(caught.Reason.Length > 0, "reason")
                                                                      End Sub)

        Run("each function name on the page is a method of the assembly", Sub()
                                                                              Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
                                                                              Dim names As New HashSet(Of String)(GetType(HepSpectral).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m As MethodInfo) m.Name))
                                                                              Dim count As Integer = 0
                                                                              For Each line As String In page.Split(ControlChars.Lf)
                                                                                  Dim m As Match = Regex.Match(line, "^\| `([A-Za-z0-9]+)\(")
                                                                                  If m.Success Then
                                                                                      count += 1
                                                                                      Check(names.Contains(m.Groups(1).Value), "not in the assembly: " & m.Groups(1).Value)
                                                                                  End If
                                                                              Next
                                                                              Check(count > 0, "the page has no function table")
                                                                          End Sub)

        If Failures > 0 Then
            Console.WriteLine(Failures.ToString(Inv) & " test(s) failed")
            Return 1
        End If
        Console.WriteLine("Visual Basic: all tests passed")
        Return 0
    End Function
End Module
