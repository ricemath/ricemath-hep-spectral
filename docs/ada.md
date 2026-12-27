# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-hep-spectral/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-hep-spectral/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-hep-spectral/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-hep-spectral/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-hep-spectral/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-hep-spectral/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-hep-spectral/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-hep-spectral/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-hep-spectral/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-hep-spectral/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This crate is a native Ada 2022 port of every function of the Rust crate. It smears curves like a detector, models energy loss and pileup, and reads pulses and beam tunes from noisy samples. Many functions have a `_U` form that also gives the uncertainty. An error is a value, not an exception. The crate is generic over the float type.

## Install

The Alire crate is `ricemath_hep_spectral`. You need Ada 2022 (GNAT 13 or newer) and Alire. The crate is not in the Alire index yet. When it is, add it to your crate with:

```sh
alr with ricemath_hep_spectral
```

From a clone of the repository, point Alire at the folder `ada/`:

```sh
alr with ricemath_hep_spectral --use=../ricemath-hep-spectral/ada
```

Then write `with Ricemath_Hep_Spectral.Types;` and the units that you need.

## Quick start

Each unit is a generic package. First make an instance of `Types` for your float type, then an instance of each unit. The first part is the setup that all examples use. The second part calls `Pdf` with good input. The third part gives a bad width and reads the error.

<!-- example: Setup -->

```ada
with Ada.Long_Float_Text_IO;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ricemath_Hep_Spectral.Energy_Loss;
with Ricemath_Hep_Spectral.Event_Shapes;
with Ricemath_Hep_Spectral.Fox_Wolfram;
with Ricemath_Hep_Spectral.Inversion;
with Ricemath_Hep_Spectral.Jet_Image;
with Ricemath_Hep_Spectral.Pileup;
with Ricemath_Hep_Spectral.Pulse;
with Ricemath_Hep_Spectral.Smear;
with Ricemath_Hep_Spectral.Transverse;
with Ricemath_Hep_Spectral.Tune;
with Ricemath_Hep_Spectral.Types;
with Ricemath_Hep_Spectral.Waveform;

package body Doc_Example is
   use Ada.Text_IO;
   use Ricemath_Hep_Spectral;

   package Kinds is new Ricemath_Hep_Spectral.Types (Long_Float);
   package Loss is new Ricemath_Hep_Spectral.Energy_Loss (Long_Float, Kinds);
   package Shapes is new Ricemath_Hep_Spectral.Event_Shapes (Long_Float, Kinds);
   package Fox is new Ricemath_Hep_Spectral.Fox_Wolfram (Long_Float, Kinds);
   package Inv is new Ricemath_Hep_Spectral.Inversion (Long_Float, Kinds);
   package Jet is new Ricemath_Hep_Spectral.Jet_Image (Long_Float, Kinds, Fox);
   package Pile is new Ricemath_Hep_Spectral.Pileup (Long_Float, Kinds);
   package Pul is new Ricemath_Hep_Spectral.Pulse (Long_Float, Kinds);
   package Sm is new Ricemath_Hep_Spectral.Smear (Long_Float, Kinds);
   package Tv is new Ricemath_Hep_Spectral.Transverse (Long_Float, Kinds);
   package Tn is new Ricemath_Hep_Spectral.Tune (Long_Float, Kinds);
   package Wf is new Ricemath_Hep_Spectral.Waveform (Long_Float, Kinds);

   procedure Show (Label : String; Item : Long_Float) is
   begin
      Put (Label & ": ");
      Ada.Long_Float_Text_IO.Put (Item, Fore => 1, Aft => 8, Exp => 0);
      New_Line;
   end Show;

   function Failed (Error : Error_Value) return Boolean is
   begin
      if Error.Kind = Ok then
         return False;
      end if;
      Put_Line ("error: " & Message (Error));
      return True;
   end Failed;
```

<!-- example: Pdf -->

```ada
   procedure Example_Pdf is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Pdf (-3.0, P);
   begin
      if not Failed (R.Error) then
         Show ("density at -3", R.Value);
      end if;
   end Example_Pdf;
```

<!-- output: Pdf -->

```text
density at -3: 0.00067373
```

<!-- example: Error -->

```ada
   procedure Example_Error is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 0.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Pdf (1.0, P);
   begin
      case R.Error.Kind is
         when Ok =>
            Show ("density", R.Value);

         when Invalid_Input =>
            Put_Line ("argument: " & Names.To_String (R.Error.Input_Name));
            Put_Line ("reason: " & Names.To_String (R.Error.Input_Reason));
            Put_Line ("text: " & Message (R.Error));

         when others =>
            Put_Line ("error: " & Message (R.Error));
      end case;
   end Example_Error;
```

<!-- output: Error -->

```text
argument: width
reason: must be finite and positive
text: width: must be finite and positive
```

## Functions

The Ada name is the Rust name in `Mixed_Case`. Each unit is a generic package with the formal parameters `Real` (a float type) and `Kinds` (an instance of `Ricemath_Hep_Spectral.Types`). A function that gives one result returns a record with an `Error` field. A procedure has an `Error` parameter. The `Error` has kind `Ok` when the call is good. A list of values is a `Kinds.Real_List`, an array with any lower bound. The examples run with `Long_Float`.


| Ada function | Rust function |
|---|---|
| [`Pdf`](#pdf) | `langaus_pdf` |
| [`Cdf`](#cdf) | `langaus_cdf` |
| [`Pdf_U`](#pdf_u) | `langaus_pdf_u` |
| [`Cdf_U`](#cdf_u) | `langaus_cdf_u` |
| [`Mode`](#mode) | `langaus_mode` |
| [`Fox_Wolfram`](#fox_wolfram) | `fox_wolfram` |
| [`Fox_Wolfram_U`](#fox_wolfram_u) | `fox_wolfram_u` |
| [`Jet_Image_Filter`](#jet_image_filter) | `jet_image_filter` |
| [`Jet_Image_Filter_U`](#jet_image_filter_u) | `jet_image_filter_u` |
| [`Density_At`](#density_at) | `density_at` |
| [`Distribution_At`](#distribution_at) | `distribution_at` |
| [`Compound_Poisson`](#compound_poisson) | `compound_poisson` |
| [`Compound_Poisson_Panjer`](#compound_poisson_panjer) | `compound_poisson_panjer` |
| [`Compound_Poisson_Scratch_Len`](#compound_poisson_scratch_len) | `compound_poisson_scratch_len` |
| [`Compound_Poisson_U`](#compound_poisson_u) | `compound_poisson_u` |
| [`Smear`](#smear) | `smear` |
| [`Smear_Kernel`](#smear_kernel) | `smear_kernel` |
| [`Smear_Kernel_Scratch_Len`](#smear_kernel_scratch_len) | `smear_kernel_scratch_len` |
| [`Smear_Kernel_U`](#smear_kernel_u) | `smear_kernel_u` |
| [`Smear_Scratch_Len`](#smear_scratch_len) | `smear_scratch_len` |
| [`Smear_U`](#smear_u) | `smear_u` |
| [`Apply_Filter`](#apply_filter) | `apply_filter` |
| [`Apply_Filter_U`](#apply_filter_u) | `apply_filter_u` |
| [`Optimal_Filter`](#optimal_filter) | `optimal_filter` |
| [`Wiener_Deconvolve`](#wiener_deconvolve) | `wiener_deconvolve` |
| [`Wiener_Deconvolve_U`](#wiener_deconvolve_u) | `wiener_deconvolve_u` |
| [`Transverse_Momentum`](#transverse_momentum) | `transverse_momentum` |
| [`Beam_Tune`](#beam_tune) | `beam_tune` |
| [`Beam_Tune_U`](#beam_tune_u) | `beam_tune_u` |
| [`Thrust`](#thrust) | `thrust` |
| [`Thrust_U`](#thrust_u) | `thrust_u` |
| [`Sphericity`](#sphericity) | `sphericity` |
| [`Sphericity_U`](#sphericity_u) | `sphericity_u` |
| [`Linear_Tensor`](#linear_tensor) | `linear_tensor` |
| [`Linear_Tensor_U`](#linear_tensor_u) | `linear_tensor_u` |
| [`Event_Isotropy_Work_Len`](#event_isotropy_work_len) | `event_isotropy_work_len` |
| [`Event_Isotropy`](#event_isotropy) | `event_isotropy` |

### `Pdf`

**In plain words:** Gives the density of the Landau law with Gaussian blur at one point. (Rust `langaus_pdf`.)

**Call:** in the package `Ricemath_Hep_Spectral.Energy_Loss`.

```ada
function Pdf (X : Real; P : Kinds.Langaus) return Kinds.Real_Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | unit of X | Point of evaluation | finite |
| `P` | `Kinds.Langaus` | unit of X | Location (of the standard Landau variable), Width, Sigma | Width > 0 and finite, Sigma >= 0 and finite, Location finite |

**Result:** `Real_Result`: the density, in 1 / unit of X.

**Errors:** `Invalid_Input` (`location`, `x`, `width`, `sigma`, `std_dev`) or `Overflow`. Cause: an input breaks a limit, or a value does not fit `Real`. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Pdf -->

```ada
   procedure Example_Pdf is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Pdf (-3.0, P);
   begin
      if not Failed (R.Error) then
         Show ("density at -3", R.Value);
      end if;
   end Example_Pdf;
```

<!-- output: Pdf -->

```text
density at -3: 0.00067373
```

**Method:** The steps are the steps of the Rust function `langaus_pdf`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Cdf`

**In plain words:** Gives the probability below one point for the same law. (Rust `langaus_cdf`.)

**Call:** in the package `Ricemath_Hep_Spectral.Energy_Loss`.

```ada
function Cdf (X : Real; P : Kinds.Langaus) return Kinds.Real_Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | unit of X | Point of evaluation | finite |
| `P` | `Kinds.Langaus` | unit of X | Location (of the standard Landau variable), Width, Sigma | Width > 0 and finite, Sigma >= 0 and finite, Location finite |

**Result:** `Real_Result`: the probability, no unit.

**Errors:** `Invalid_Input` (`location`, `x`, `width`, `sigma`, `std_dev`) or `Overflow`. Cause: an input breaks a limit, or a value does not fit `Real`. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Cdf -->

```ada
   procedure Example_Cdf is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Cdf (-3.0, P);
   begin
      if not Failed (R.Error) then
         Show ("probability below -3", R.Value);
      end if;
   end Example_Cdf;
```

<!-- output: Cdf -->

```text
probability below -3: 0.00008592
```

**Method:** The steps are the steps of the Rust function `langaus_cdf`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Pdf_U`

**In plain words:** Gives the density and its uncertainty from the standard deviations of the parameters. (Rust `langaus_pdf_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Energy_Loss`.

```ada
function Pdf_U (X : Real; P, Std_Dev : Kinds.Langaus) return Kinds.Pair_Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | unit of X | Point of evaluation | finite |
| `P` | `Kinds.Langaus` | unit of X | Location (of the standard Landau variable), Width, Sigma | Width > 0 and finite, Sigma >= 0 and finite, Location finite |
| `Std_Dev` | `Kinds.Langaus` | unit of each field | Standard deviation of Location, Width and Sigma | not negative, finite |

**Result:** `Pair_Result`: `Value` is the density and `Uncertainty` its standard deviation. X is exact.

**Errors:** `Invalid_Input` (`location`, `x`, `width`, `sigma`, `std_dev`) or `Overflow`. Cause: an input breaks a limit, or a value does not fit `Real`. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Pdf_U -->

```ada
   procedure Example_Pdf_U is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      S : constant Kinds.Langaus := (Location => 0.1, Width => 0.05, Sigma => 0.0);
      R : constant Kinds.Pair_Result := Loss.Pdf_U (-3.0, P, S);
   begin
      if not Failed (R.Error) then
         Show ("density", R.Value);
         Show ("uncertainty", R.Uncertainty);
      end if;
   end Example_Pdf_U;
```

<!-- output: Pdf_U -->

```text
density: 0.00067373
uncertainty: 0.00080953
```

**Method:** The steps are the steps of the Rust function `langaus_pdf_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Cdf_U`

**In plain words:** Gives the probability and its uncertainty. (Rust `langaus_cdf_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Energy_Loss`.

```ada
function Cdf_U (X : Real; P, Std_Dev : Kinds.Langaus) return Kinds.Pair_Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `X` | `Real` | unit of X | Point of evaluation | finite |
| `P` | `Kinds.Langaus` | unit of X | Location (of the standard Landau variable), Width, Sigma | Width > 0 and finite, Sigma >= 0 and finite, Location finite |
| `Std_Dev` | `Kinds.Langaus` | unit of each field | Standard deviation of Location, Width and Sigma | not negative, finite |

**Result:** `Pair_Result`: the probability and its standard deviation.

**Errors:** `Invalid_Input` (`location`, `x`, `width`, `sigma`, `std_dev`) or `Overflow`. Cause: an input breaks a limit, or a value does not fit `Real`. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Cdf_U -->

```ada
   procedure Example_Cdf_U is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      S : constant Kinds.Langaus := (Location => 0.1, Width => 0.05, Sigma => 0.0);
      R : constant Kinds.Pair_Result := Loss.Cdf_U (-3.0, P, S);
   begin
      if not Failed (R.Error) then
         Show ("probability", R.Value);
         Show ("uncertainty", R.Uncertainty);
      end if;
   end Example_Cdf_U;
```

<!-- output: Cdf_U -->

```text
probability: 0.00008592
uncertainty: 0.00012146
```

**Method:** The steps are the steps of the Rust function `langaus_cdf_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Mode`

**In plain words:** Gives the place of the highest density. (Rust `langaus_mode`.)

**Call:** in the package `Ricemath_Hep_Spectral.Energy_Loss`.

```ada
function Mode (P : Kinds.Langaus) return Kinds.Real_Result;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `P` | `Kinds.Langaus` | unit of X | Location (of the standard Landau variable), Width, Sigma | Width > 0 and finite, Sigma >= 0 and finite, Location finite |

**Result:** `Real_Result`: the most probable value, in the unit of Location.

**Errors:** `Invalid_Input` (`location`, `x`, `width`, `sigma`, `std_dev`) or `Overflow`. Cause: an input breaks a limit, or a value does not fit `Real`. Fix: change the input. `Overflow` name is `langaus_mode`.

**Example:** the program prints the lines below.

<!-- example: Mode -->

```ada
   procedure Example_Mode is
      P : constant Kinds.Langaus := (Location => 0.0, Width => 1.0, Sigma => 0.0);
      R : constant Kinds.Real_Result := Loss.Mode (P);
   begin
      if not Failed (R.Error) then
         Show ("most probable value", R.Value);
      end if;
   end Example_Mode;
```

<!-- output: Mode -->

```text
most probable value: -0.22278298
```

**Method:** The steps are the steps of the Rust function `langaus_mode`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Fox_Wolfram`

**In plain words:** Gives the Fox-Wolfram moments of the momenta of an event. (Rust `fox_wolfram`.)

**Call:** in the package `Ricemath_Hep_Spectral.Fox_Wolfram`.

```ada
procedure Fox_Wolfram (Momenta : Kinds.Momentum_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz] | at least 1 item, finite, not all 0 |
| `Moments` | `Kinds.Real_List` (in out) | none | Receives H_0, H_1, ... | 1 to 65535 items |

**Result:** `Moments` holds H_l for l = 0 .. Moments'Length - 1. It is unchanged on error.

**Errors:** `Length` (empty list or too many moments) or `Invalid_Input` (`momenta`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Fox_Wolfram -->

```ada
   procedure Example_Fox_Wolfram is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
      Moments : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error   : Error_Value;
   begin
      Fox.Fox_Wolfram (Momenta, Moments, Error);
      if not Failed (Error) then
         for K in Moments'Range loop
            Show ("H" & Image (K - 1), Moments (K));
         end loop;
      end if;
   end Example_Fox_Wolfram;
```

<!-- output: Fox_Wolfram -->

```text
H0: 1.00000000
H1: 0.25000000
H2: 0.25000000
```

**Method:** The steps are the steps of the Rust function `fox_wolfram`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Fox_Wolfram_U`

**In plain words:** Gives the moments and their uncertainty. (Rust `fox_wolfram_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Jet_Image`.

```ada
procedure Fox_Wolfram_U (Momenta    : Kinds.Momentum_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz] | at least 1 item, finite, not all 0 |
| `Std_Dev` | `Kinds.Momentum_List` | momentum | Standard deviation of each component | one entry, or one for each momentum |
| `Output` | `Kinds.Real_List` (in out) | none | Receives the moments |  |
| `Output_Std` | `Kinds.Real_List` (in out) | none | Receives their standard deviations | same length as Output |

**Result:** The moments and their standard deviations, in `Output` and `Output_Std`.

**Errors:** `Length`, `Invalid_Input` (`momenta`, `std_dev`) or `Overflow` (`fox_wolfram_u`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Fox_Wolfram_U -->

```ada
   procedure Example_Fox_Wolfram_U is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
      Std_Dev : constant Kinds.Momentum_List := [[0.01, 0.01, 0.01]];
      Moments : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Spread  : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error   : Error_Value;
   begin
      Jet.Fox_Wolfram_U (Momenta, Std_Dev, Moments, Spread, Error);
      if not Failed (Error) then
         for K in Moments'Range loop
            Show ("H" & Image (K - 1), Moments (K));
            Show ("uncertainty", Spread (K));
         end loop;
      end if;
   end Example_Fox_Wolfram_U;
```

<!-- output: Fox_Wolfram_U -->

```text
H0: 1.00000000
uncertainty: 0.00000000
H1: 0.25000000
uncertainty: 0.00414578
H2: 0.25000000
uncertainty: 0.00000000
```

**Method:** The steps are the steps of the Rust function `fox_wolfram_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Jet_Image_Filter`

**In plain words:** Filters a jet image with a kernel. Phi is periodic. Pixels outside the image in eta count as zero. (Rust `jet_image_filter`.)

**Call:** in the package `Ricemath_Hep_Spectral.Jet_Image`.

```ada
procedure Jet_Image_Filter (Image       : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Image` | `Kinds.Real_List` | image unit | Pixels, row by row | length = Rows * Cols, finite |
| `Rows`, `Cols` | `Natural` | pixels | Shape of the image (eta, phi) | > 0 |
| `Kernel` | `Kinds.Real_List` | none | Kernel pixels, row by row | length = Kernel_Rows * Kernel_Cols, finite |
| `Kernel_Rows`, `Kernel_Cols` | `Natural` | pixels | Shape of the kernel | odd |
| `Output` | `Kinds.Real_List` (in out) | image unit | Receives the result | length Rows * Cols |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | at least Cols items |

**Result:** The filtered image, in `Output`.

**Errors:** `Invalid_Input` (`shape`, `kernel_shape`, `image`, `kernel`, `std_dev`), `Length` or `Overflow`. Cause: an input breaks a limit above. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Jet_Image_Filter -->

```ada
   procedure Example_Jet_Image_Filter is
      Image_In : constant Kinds.Real_List := [0.0, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0, 0.0];
      Kernel   : constant Kinds.Real_List := [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
      Output   : Kinds.Real_List (1 .. 9) := [others => 0.0];
      Scratch  : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error    : Error_Value;
   begin
      Jet.Jet_Image_Filter (Image_In, 3, 3, Kernel, 3, 3, Output, Scratch, Error);
      if not Failed (Error) then
         Show ("corner pixel", Output (1));
         Show ("centre pixel", Output (5));
      end if;
   end Example_Jet_Image_Filter;
```

<!-- output: Jet_Image_Filter -->

```text
corner pixel: 9.00000000
centre pixel: 9.00000000
```

**Method:** The steps are the steps of the Rust function `jet_image_filter`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Jet_Image_Filter_U`

**In plain words:** Filters a jet image and gives the uncertainty of each pixel. (Rust `jet_image_filter_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Jet_Image`.

```ada
procedure Jet_Image_Filter_U (Image       : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Image` | `Kinds.Real_List` | image unit | Pixels, row by row | length = Rows * Cols, finite |
| `Std_Dev` | `Kinds.Real_List` | image unit | Standard deviation of each pixel | one value, or one for each pixel |
| `Rows`, `Cols` | `Natural` | pixels | Shape of the image (eta, phi) | > 0 |
| `Kernel` | `Kinds.Real_List` | none | Kernel pixels, row by row | length = Kernel_Rows * Kernel_Cols, finite |
| `Kernel_Rows`, `Kernel_Cols` | `Natural` | pixels | Shape of the kernel | odd |
| `Output` | `Kinds.Real_List` (in out) | image unit | Receives the result | length Rows * Cols |
| `Output_Std` | `Kinds.Real_List` (in out) | image unit | Receives the standard deviations | same length as Output |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | at least Cols items |

**Result:** The image and its standard deviations, in `Output` and `Output_Std`.

**Errors:** `Invalid_Input` (`shape`, `kernel_shape`, `image`, `kernel`, `std_dev`), `Length` or `Overflow`. Cause: an input breaks a limit above. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Jet_Image_Filter_U -->

```ada
   procedure Example_Jet_Image_Filter_U is
      Image_In   : constant Kinds.Real_List := [0.0, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0, 0.0];
      Std_Dev    : constant Kinds.Real_List := [0.5];
      Kernel     : constant Kinds.Real_List := [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
      Output     : Kinds.Real_List (1 .. 9) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 9) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 3) := [others => 0.0];
      Error      : Error_Value;
   begin
      Jet.Jet_Image_Filter_U
        (Image_In, Std_Dev, 3, 3, Kernel, 3, 3, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("centre pixel", Output (5));
         Show ("uncertainty", Output_Std (5));
      end if;
   end Example_Jet_Image_Filter_U;
```

<!-- output: Jet_Image_Filter_U -->

```text
centre pixel: 9.00000000
uncertainty: 1.50000000
```

**Method:** The steps are the steps of the Rust function `jet_image_filter_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Density_At`

**In plain words:** Gives the density of a law at one point, when you know only its characteristic function. (Rust `density_at`.)

**Call:** in the package `Ricemath_Hep_Spectral.Inversion`.

```ada
function Density_At (Phi    : not null access function (T : Real) return Kinds.Phi_Value;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Phi` | access function (T : Real) return Kinds.Phi_Value | none | Characteristic function for t >= 0 | finite values |
| `X` | `Real` | unit of X | Point of evaluation | finite |
| `Limits` | `Kinds.Inversion_Limits` | t: 1 / unit of X | Tolerance, T_Max and Max_Panels of the integral | Tolerance and T_Max finite and > 0, Max_Panels > 0 |

**Result:** `Inverted_Result`: `Item.Value` is the density, in 1 / unit of X. `Item.Error` is an error estimate.

**Errors:** `Invalid_Input` (`x`, `limits` or `phi`). Cause: an input breaks a limit, or `Phi` gives a value that is not finite. Fix: change the input or `Phi`.

**Example:** the program prints the lines below.

<!-- example: Density_At -->

```ada
   procedure Example_Density_At is
      Limits : constant Kinds.Inversion_Limits :=
        (Tolerance => 1.0E-10, T_Max => 40.0, Max_Panels => 200);
      R      : constant Kinds.Inverted_Result := Inv.Density_At (Normal_Phi'Access, 0.0, Limits);
   begin
      if not Failed (R.Error) then
         Show ("density at 0", R.Item.Value);
         Put_Line ("error estimate below 1e-8: " & Boolean'Image (R.Item.Error < 1.0E-8));
      end if;
   end Example_Density_At;
```

<!-- output: Density_At -->

```text
density at 0: 0.39894228
error estimate below 1e-8: TRUE
```

**Method:** The steps are the steps of the Rust function `density_at`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Distribution_At`

**In plain words:** Gives the cumulative probability at one point from a characteristic function. (Rust `distribution_at`.)

**Call:** in the package `Ricemath_Hep_Spectral.Inversion`.

```ada
function Distribution_At (Phi    : not null access function (T : Real) return Kinds.Phi_Value;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Phi` | access function (T : Real) return Kinds.Phi_Value | none | Characteristic function for t >= 0 | finite values |
| `X` | `Real` | unit of X | Point of evaluation | finite |
| `Limits` | `Kinds.Inversion_Limits` | t: 1 / unit of X | Tolerance, T_Max and Max_Panels of the integral | Tolerance and T_Max finite and > 0, Max_Panels > 0 |

**Result:** `Inverted_Result`: the probability (no unit) and an error estimate.

**Errors:** `Invalid_Input` (`x`, `limits` or `phi`). Cause: an input breaks a limit, or `Phi` gives a value that is not finite. Fix: change the input or `Phi`.

**Example:** the program prints the lines below.

<!-- example: Distribution_At -->

```ada
   procedure Example_Distribution_At is
      Limits : constant Kinds.Inversion_Limits :=
        (Tolerance => 1.0E-10, T_Max => 40.0, Max_Panels => 200);
      R      : constant Kinds.Inverted_Result :=
        Inv.Distribution_At (Normal_Phi'Access, 1.0, Limits);
   begin
      if not Failed (R.Error) then
         Show ("distribution at 1", R.Item.Value);
      end if;
   end Example_Distribution_At;
```

<!-- output: Distribution_At -->

```text
distribution at 1: 0.84134475
```

**Method:** The steps are the steps of the Rust function `distribution_at`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Compound_Poisson`

**In plain words:** Gives the probability that the total of a random number of deposits is 0, 1, 2, ... (pileup), by FFT. (Rust `compound_poisson`.)

**Call:** in the package `Ricemath_Hep_Spectral.Pileup`.

```ada
procedure Compound_Poisson (Mean    : Real;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Mean` | `Real` | count | Mean number of deposits | finite, >= 0 |
| `Single` | `Kinds.Real_List` | probability | Probabilities of 0, 1, 2, ... for one deposit | not empty, finite, >= 0 |
| `Output` | `Kinds.Real_List` (in out) | probability | Receives the probabilities | not empty |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | length from `Compound_Poisson_Scratch_Len` |

**Result:** `Output (k)` is the probability that the sum is k - 1, no unit.

**Errors:** `Invalid_Input` (`mean`, `single`, `std_dev`), `Length` or `Overflow` (`compound_poisson`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Compound_Poisson -->

```ada
   procedure Example_Compound_Poisson is
      Single  : constant Kinds.Real_List := [0.0, 0.5, 0.5];
      Output  : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Scratch : Kinds.Real_List (1 .. 64) := [others => 0.0];
      Error   : Error_Value;
   begin
      Pile.Compound_Poisson (1.5, Single, Output, Scratch, Error);
      if not Failed (Error) then
         for K in Output'Range loop
            Show ("P(sum = " & Image (K - 1) & ")", Output (K));
         end loop;
      end if;
   end Example_Compound_Poisson;
```

<!-- output: Compound_Poisson -->

```text
P(sum = 0): 0.22313016
P(sum = 1): 0.16734762
P(sum = 2): 0.23010298
P(sum = 3): 0.14119955
```

**Method:** The steps are the steps of the Rust function `compound_poisson`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Compound_Poisson_Panjer`

**In plain words:** Gives the same probabilities with the Panjer recursion. It needs no work space. (Rust `compound_poisson_panjer`.)

**Call:** in the package `Ricemath_Hep_Spectral.Pileup`.

```ada
procedure Compound_Poisson_Panjer (Mean   : Real;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Mean` | `Real` | count | Mean number of deposits | finite, >= 0 |
| `Single` | `Kinds.Real_List` | probability | Probabilities of 0, 1, 2, ... for one deposit | not empty, finite, >= 0 |
| `Output` | `Kinds.Real_List` (in out) | probability | Receives the probabilities | not empty |

**Result:** As `Compound_Poisson`.

**Errors:** `Invalid_Input` (`mean`, `single`, `std_dev`), `Length` or `Overflow` (`compound_poisson`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Compound_Poisson_Panjer -->

```ada
   procedure Example_Compound_Poisson_Panjer is
      Single : constant Kinds.Real_List := [0.0, 0.5, 0.5];
      Output : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Error  : Error_Value;
   begin
      Pile.Compound_Poisson_Panjer (1.5, Single, Output, Error);
      if not Failed (Error) then
         for K in Output'Range loop
            Show ("P(sum = " & Image (K - 1) & ")", Output (K));
         end loop;
      end if;
   end Example_Compound_Poisson_Panjer;
```

<!-- output: Compound_Poisson_Panjer -->

```text
P(sum = 0): 0.22313016
P(sum = 1): 0.16734762
P(sum = 2): 0.23010298
P(sum = 3): 0.14119955
```

**Method:** The steps are the steps of the Rust function `compound_poisson_panjer`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Compound_Poisson_Scratch_Len`

**In plain words:** Gives the length of the work space that `Compound_Poisson` needs. (Rust `compound_poisson_scratch_len`.)

**Call:** in the package `Ricemath_Hep_Spectral.Pileup`.

```ada
procedure Compound_Poisson_Scratch_Len (N          : Natural;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `N` | `Natural` | count | Length of the output | > 0 |
| `Single_Len` | `Natural` | count | Length of `Single` | > 0 |
| `Length` | `Natural` (out) | count | The length |  |
| `Error` | `Error_Value` (out) | none | Kind Ok when the call is good |  |

**Result:** `Length`, in items of `Real`.

**Errors:** `Length` (N or Single_Len is 0) or `Overflow` (grid above 2**30 points). Fix: change the lengths.

**Example:** the program prints the lines below.

<!-- example: Compound_Poisson_Scratch_Len -->

```ada
   procedure Example_Compound_Poisson_Scratch_Len is
      Length : Natural;
      Error  : Error_Value;
   begin
      Pile.Compound_Poisson_Scratch_Len (40, 4, Length, Error);
      if not Failed (Error) then
         Put_Line ("scratch length: " & Image (Length));
      end if;
   end Example_Compound_Poisson_Scratch_Len;
```

<!-- output: Compound_Poisson_Scratch_Len -->

```text
scratch length: 512
```

**Method:** The steps are the steps of the Rust function `compound_poisson_scratch_len`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Compound_Poisson_U`

**In plain words:** Gives the probabilities and their uncertainty. (Rust `compound_poisson_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Pileup`.

```ada
procedure Compound_Poisson_U (Mean       : Real;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Mean` | `Real` | count | Mean number of deposits | finite, >= 0 |
| `Single` | `Kinds.Real_List` | probability | Probabilities of 0, 1, 2, ... for one deposit | not empty, finite, >= 0 |
| `Std_Mean` | `Real` | count | Standard deviation of Mean | finite, >= 0 |
| `Std_Single` | `Kinds.Real_List` | probability | Standard deviations of Single | one value, or one for each probability |
| `Output`, `Output_Std` | `Kinds.Real_List` (in out) | probability | Receive the result | same length |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | as `Compound_Poisson` |

**Result:** The probabilities and their standard deviations.

**Errors:** `Invalid_Input` (`mean`, `single`, `std_dev`), `Length` or `Overflow` (`compound_poisson`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Compound_Poisson_U -->

```ada
   procedure Example_Compound_Poisson_U is
      Single     : constant Kinds.Real_List := [0.0, 0.5, 0.5];
      Std_Single : constant Kinds.Real_List := [0.01];
      Output     : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 64) := [others => 0.0];
      Error      : Error_Value;
   begin
      Pile.Compound_Poisson_U (1.5, Single, 0.1, Std_Single, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("P(sum = 2)", Output (3));
         Show ("uncertainty", Output_Std (3));
      end if;
   end Example_Compound_Poisson_U;
```

<!-- output: Compound_Poisson_U -->

```text
P(sum = 2): 0.23010298
uncertainty: 0.00644759
```

**Method:** The steps are the steps of the Rust function `compound_poisson_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Smear`

**In plain words:** Blurs a density on a grid with a Gauss kernel, like a detector with limited resolution. (Rust `smear`.)

**Call:** in the package `Ricemath_Hep_Spectral.Smear`.

```ada
procedure Smear (Density    : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Density` | `Kinds.Real_List` | any | Values on a regular grid | not empty, finite |
| `Step` | `Real` | unit of the grid | Grid spacing | finite, > 0 |
| `Resolution` | `Real` | unit of the grid | Gauss width | finite, >= 0 |
| `Output` | `Kinds.Real_List` (in out) | unit of Density | Receives the result | at least N items |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | length from the scratch function |

**Result:** The blurred density, in `Output`.

**Errors:** `Invalid_Input` (`density`, `step`, `resolution`, `kernel`, `std_dev`), `Length` or `Overflow` (`smear`). Cause: an input breaks a limit. Fix: change the input. `Output` is unchanged on error.

**Example:** the program prints the lines below.

<!-- example: Smear -->

```ada
   procedure Example_Smear is
      Density : constant Kinds.Real_List (1 .. 16) := [8 => 1.0, others => 0.0];
      Output  : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Scratch : Kinds.Real_List (1 .. 256) := [others => 0.0];
      Error   : Error_Value;
   begin
      Sm.Smear (Density, 1.0, 1.0, Output, Scratch, Error);
      if not Failed (Error) then
         Show ("output 8", Output (8));
         Show ("output 9", Output (9));
      end if;
   end Example_Smear;
```

<!-- output: Smear -->

```text
output 8: 0.39824893
output 9: 0.24261944
```

**Method:** The steps are the steps of the Rust function `smear`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Smear_Kernel`

**In plain words:** Blurs a density with a kernel that you give. (Rust `smear_kernel`.)

**Call:** in the package `Ricemath_Hep_Spectral.Smear`.

```ada
procedure Smear_Kernel (Density : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Density` | `Kinds.Real_List` | any | Values on a regular grid | not empty, finite |
| `Kernel` | `Kinds.Real_List` | none | Kernel values | odd length, finite |
| `Output` | `Kinds.Real_List` (in out) | unit of Density | Receives the result | at least N items |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | length from the scratch function |

**Result:** The blurred density, in `Output`.

**Errors:** `Invalid_Input` (`density`, `step`, `resolution`, `kernel`, `std_dev`), `Length` or `Overflow` (`smear`). Cause: an input breaks a limit. Fix: change the input. `Output` is unchanged on error.

**Example:** the program prints the lines below.

<!-- example: Smear_Kernel -->

```ada
   procedure Example_Smear_Kernel is
      Density : constant Kinds.Real_List (1 .. 16) := [8 => 1.0, others => 0.0];
      Kernel  : constant Kinds.Real_List := [0.25, 0.5, 0.25];
      Output  : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Scratch : Kinds.Real_List (1 .. 256) := [others => 0.0];
      Error   : Error_Value;
   begin
      Sm.Smear_Kernel (Density, Kernel, Output, Scratch, Error);
      if not Failed (Error) then
         Show ("output 7", Output (7));
         Show ("output 8", Output (8));
      end if;
   end Example_Smear_Kernel;
```

<!-- output: Smear_Kernel -->

```text
output 7: 0.25000000
output 8: 0.50000000
```

**Method:** The steps are the steps of the Rust function `smear_kernel`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Smear_Kernel_Scratch_Len`

**In plain words:** Gives the length of the work space that `Smear_Kernel` and `Smear_Kernel_U` need. (Rust `smear_kernel_scratch_len`.)

**Call:** in the package `Ricemath_Hep_Spectral.Smear`.

```ada
procedure Smear_Kernel_Scratch_Len (N          : Natural;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `N` | `Natural` | count | Number of grid points |  |
| `Kernel_Len` | `Natural` | count | Length of the kernel |  |

**Result:** `Length`, in items of `Real`.

**Errors:** `Overflow` (grid above 2**30 points).

**Example:** the program prints the lines below.

<!-- example: Smear_Kernel_Scratch_Len -->

```ada
   procedure Example_Smear_Kernel_Scratch_Len is
      Length : Natural;
      Error  : Error_Value;
   begin
      Sm.Smear_Kernel_Scratch_Len (16, 3, Length, Error);
      if not Failed (Error) then
         Put_Line ("scratch length: " & Image (Length));
      end if;
   end Example_Smear_Kernel_Scratch_Len;
```

<!-- output: Smear_Kernel_Scratch_Len -->

```text
scratch length: 128
```

**Method:** The steps are the steps of the Rust function `smear_kernel_scratch_len`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Smear_Kernel_U`

**In plain words:** Blurs a density with your kernel and gives the uncertainty of each output. (Rust `smear_kernel_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Smear`.

```ada
procedure Smear_Kernel_U (Density    : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Density` | `Kinds.Real_List` | any | Values on a regular grid | not empty, finite |
| `Std_Dev` | `Kinds.Real_List` | unit of Density | Standard deviation of each sample | one value, or one for each sample |
| `Kernel` | `Kinds.Real_List` | none | Kernel values | odd length, finite |
| `Output` | `Kinds.Real_List` (in out) | unit of Density | Receives the result | at least N items |
| `Output_Std` | `Kinds.Real_List` (in out) | unit of Density | Receives the standard deviations | same length as Output |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | length from the scratch function |

**Result:** The blurred density and its standard deviations.

**Errors:** `Invalid_Input` (`density`, `step`, `resolution`, `kernel`, `std_dev`), `Length` or `Overflow` (`smear`). Cause: an input breaks a limit. Fix: change the input. `Output` is unchanged on error.

**Example:** the program prints the lines below.

<!-- example: Smear_Kernel_U -->

```ada
   procedure Example_Smear_Kernel_U is
      Density    : constant Kinds.Real_List (1 .. 16) := [8 => 1.0, others => 0.0];
      Std_Dev    : constant Kinds.Real_List := [0.1];
      Kernel     : constant Kinds.Real_List := [0.25, 0.5, 0.25];
      Output     : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 256) := [others => 0.0];
      Error      : Error_Value;
   begin
      Sm.Smear_Kernel_U (Density, Std_Dev, Kernel, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("output 8", Output (8));
         Show ("uncertainty", Output_Std (8));
      end if;
   end Example_Smear_Kernel_U;
```

<!-- output: Smear_Kernel_U -->

```text
output 8: 0.50000000
uncertainty: 0.06123724
```

**Method:** The steps are the steps of the Rust function `smear_kernel_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Smear_Scratch_Len`

**In plain words:** Gives the length of the work space that `Smear` and `Smear_U` need. (Rust `smear_scratch_len`.)

**Call:** in the package `Ricemath_Hep_Spectral.Smear`.

```ada
procedure Smear_Scratch_Len (N          : Natural;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `N` | `Natural` | count | Number of grid points |  |
| `Step` | `Real` | unit of the grid | Grid spacing | finite, > 0 |
| `Resolution` | `Real` | unit of the grid | Gauss width | finite, >= 0 |

**Result:** `Length`, in items of `Real`.

**Errors:** `Invalid_Input` (`step`, `resolution`) or `Overflow` (grid above 2**30 points).

**Example:** the program prints the lines below.

<!-- example: Smear_Scratch_Len -->

```ada
   procedure Example_Smear_Scratch_Len is
      Length : Natural;
      Error  : Error_Value;
   begin
      Sm.Smear_Scratch_Len (129, 0.25, 0.5, Length, Error);
      if not Failed (Error) then
         Put_Line ("scratch length: " & Image (Length));
      end if;
   end Example_Smear_Scratch_Len;
```

<!-- output: Smear_Scratch_Len -->

```text
scratch length: 1024
```

**Method:** The steps are the steps of the Rust function `smear_scratch_len`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Smear_U`

**In plain words:** Blurs a density with a Gauss kernel and gives the uncertainty of each output. (Rust `smear_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Smear`.

```ada
procedure Smear_U (Density    : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Density` | `Kinds.Real_List` | any | Values on a regular grid | not empty, finite |
| `Std_Dev` | `Kinds.Real_List` | unit of Density | Standard deviation of each sample | one value, or one for each sample |
| `Step` | `Real` | unit of the grid | Grid spacing | finite, > 0 |
| `Resolution` | `Real` | unit of the grid | Gauss width | finite, >= 0 |
| `Output` | `Kinds.Real_List` (in out) | unit of Density | Receives the result | at least N items |
| `Output_Std` | `Kinds.Real_List` (in out) | unit of Density | Receives the standard deviations | same length as Output |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | length from the scratch function |

**Result:** The blurred density and its standard deviations.

**Errors:** `Invalid_Input` (`density`, `step`, `resolution`, `kernel`, `std_dev`), `Length` or `Overflow` (`smear`). Cause: an input breaks a limit. Fix: change the input. `Output` is unchanged on error.

**Example:** the program prints the lines below.

<!-- example: Smear_U -->

```ada
   procedure Example_Smear_U is
      Density    : constant Kinds.Real_List (1 .. 16) := [8 => 1.0, others => 0.0];
      Std_Dev    : constant Kinds.Real_List := [0.1];
      Output     : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 16) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 256) := [others => 0.0];
      Error      : Error_Value;
   begin
      Sm.Smear_U (Density, Std_Dev, 1.0, 1.0, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("output 8", Output (8));
         Show ("uncertainty", Output_Std (8));
      end if;
   end Example_Smear_U;
```

<!-- output: Smear_U -->

```text
output 8: 0.39824893
uncertainty: 0.05311232
```

**Method:** The steps are the steps of the Rust function `smear_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Apply_Filter`

**In plain words:** Reads the amplitude and the time of a pulse with given weights. (Rust `apply_filter`.)

**Call:** in the package `Ricemath_Hep_Spectral.Pulse`.

```ada
procedure Apply_Filter (Samples           : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Samples` | `Kinds.Real_List` | signal unit | Pulse samples | not empty, finite |
| `Amplitude_Weights` | `Kinds.Real_List` | none | Weights for the amplitude | same length as Samples |
| `Time_Weights` | `Kinds.Real_List` | none | Weights for the time | same length as Samples |

**Result:** `Amplitude` and `Amplitude_Time`, in the unit of the samples.

**Errors:** `Invalid_Input`, `Length` or `Overflow` (`apply_filter`, `apply_filter_u`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Apply_Filter -->

```ada
   procedure Example_Apply_Filter is
      Samples : constant Kinds.Real_List := [0.0, 1.0, 2.0, 1.0];
      A       : constant Kinds.Real_List := [-0.1, -0.1, 0.3, -0.1];
      B       : constant Kinds.Real_List := [0.5, 0.0, -0.5, 0.0];
      Amplitude, Time : Long_Float;
      Error   : Error_Value;
   begin
      Pul.Apply_Filter (Samples, A, B, Amplitude, Time, Error);
      if not Failed (Error) then
         Show ("amplitude", Amplitude);
         Show ("time", Time);
      end if;
   end Example_Apply_Filter;
```

<!-- output: Apply_Filter -->

```text
amplitude: 0.40000000
time: -1.00000000
```

**Method:** The steps are the steps of the Rust function `apply_filter`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Apply_Filter_U`

**In plain words:** Reads the amplitude and the time and gives their uncertainty. (Rust `apply_filter_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Pulse`.

```ada
procedure Apply_Filter_U (Samples           : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Samples` | `Kinds.Real_List` | signal unit | Pulse samples | not empty, finite |
| `Amplitude_Weights` | `Kinds.Real_List` | none | Weights for the amplitude | same length as Samples |
| `Time_Weights` | `Kinds.Real_List` | none | Weights for the time | same length as Samples |
| `Std_Dev` | `Kinds.Real_List` | signal unit | Standard deviation of each sample | one value, or one for each sample |

**Result:** Amplitude, time and their standard deviations.

**Errors:** `Invalid_Input`, `Length` or `Overflow` (`apply_filter`, `apply_filter_u`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Apply_Filter_U -->

```ada
   procedure Example_Apply_Filter_U is
      Samples : constant Kinds.Real_List := [0.0, 1.0, 2.0, 1.0];
      A       : constant Kinds.Real_List := [-0.1, -0.1, 0.3, -0.1];
      B       : constant Kinds.Real_List := [0.5, 0.0, -0.5, 0.0];
      Std_Dev : constant Kinds.Real_List := [0.1];
      Amplitude, Time, Amplitude_Std, Time_Std : Long_Float;
      Error   : Error_Value;
   begin
      Pul.Apply_Filter_U (Samples, A, B, Std_Dev, Amplitude, Time, Amplitude_Std, Time_Std, Error);
      if not Failed (Error) then
         Show ("amplitude", Amplitude);
         Show ("amplitude uncertainty", Amplitude_Std);
         Show ("time uncertainty", Time_Std);
      end if;
   end Example_Apply_Filter_U;
```

<!-- output: Apply_Filter_U -->

```text
amplitude: 0.40000000
amplitude uncertainty: 0.03464102
time uncertainty: 0.07071068
```

**Method:** The steps are the steps of the Rust function `apply_filter_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Optimal_Filter`

**In plain words:** Computes the weights of the optimal filter from a pulse shape, its slope and the noise. (Rust `optimal_filter`.)

**Call:** in the package `Ricemath_Hep_Spectral.Pulse`.

```ada
procedure Optimal_Filter (Pulse             : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Pulse` | `Kinds.Real_List` | signal unit | Pulse shape | at least 2 items, finite |
| `Slope` | `Kinds.Real_List` | signal unit per sample | Slope of the shape | same length as Pulse, not parallel to Pulse |
| `Covariance` | `Kinds.Real_List` | signal unit squared | Noise covariance, row by row | n * n items, symmetric positive definite |
| `Amplitude_Weights`, `Time_Weights` | `Kinds.Real_List` (in out) | none | Receive the weights | n items each |
| `Work` | `Kinds.Real_List` (in out) | none | Work space | at least n * n + 2 * n items |

**Result:** The weights, and `Variance_A` and `Variance_B`, in signal unit squared.

**Errors:** `Invalid_Input` (`pulse`, `slope`, `covariance`), `Length` or `Overflow` (`optimal_filter`). Cause: an input breaks a limit. Fix: change the input. The weights are unchanged on error.

**Example:** the program prints the lines below.

<!-- example: Optimal_Filter -->

```ada
   procedure Example_Optimal_Filter is
      Pulse      : constant Kinds.Real_List := [0.0, 1.0, 2.0, 1.0];
      Slope      : constant Kinds.Real_List := [1.0, 1.0, 0.0, -1.0];
      Covariance : constant Kinds.Real_List :=
        [1.0, 0.0, 0.0, 0.0,
         0.0, 1.0, 0.0, 0.0,
         0.0, 0.0, 1.0, 0.0,
         0.0, 0.0, 0.0, 1.0];
      A, B       : Kinds.Real_List (1 .. 4) := [others => 0.0];
      Work       : Kinds.Real_List (1 .. 24) := [others => 0.0];
      Var_A, Var_B : Long_Float;
      Error      : Error_Value;
   begin
      Pul.Optimal_Filter (Pulse, Slope, Covariance, A, B, Work, Var_A, Var_B, Error);
      if not Failed (Error) then
         Show ("amplitude weight 3", A (3));
         Show ("variance of amplitude", Var_A);
         Show ("variance of time", Var_B);
      end if;
   end Example_Optimal_Filter;
```

<!-- output: Optimal_Filter -->

```text
amplitude weight 3: 0.33333333
variance of amplitude: 0.16666667
variance of time: 0.33333333
```

**Method:** The steps are the steps of the Rust function `optimal_filter`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Wiener_Deconvolve`

**In plain words:** Removes the response of a detector from a waveform. (Rust `wiener_deconvolve`.)

**Call:** in the package `Ricemath_Hep_Spectral.Waveform`.

```ada
procedure Wiener_Deconvolve (Data         : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Data` | `Kinds.Real_List` | signal unit | Measured waveform | not empty, finite |
| `Response` | `Kinds.Real_List` | none | Impulse response of the detector | same length as Data |
| `Noise_Power` | `Kinds.Real_List` | power | Noise power, in DFT order | >= 0, same length |
| `Signal_Power` | `Kinds.Real_List` | power | Signal power, in DFT order | > 0, same length |
| `Output` | `Kinds.Real_List` (in out) | signal unit | Receives the result | at least n items |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | at least 6 n items |

**Result:** The restored waveform, in `Output`.

**Errors:** `Length`, `Invalid_Input` (`noise_power`, `signal_power`, `response`, `std_dev`) or `Overflow` (`wiener_deconvolve`). Cause: an input breaks a limit. Fix: change the input. `Output` is unchanged on error.

**Example:** the program prints the lines below.

<!-- example: Wiener_Deconvolve -->

```ada
   procedure Example_Wiener_Deconvolve is
      Data     : constant Kinds.Real_List := [0.0, 0.0, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0];
      Response : constant Kinds.Real_List := [1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
      Noise    : constant Kinds.Real_List (1 .. 8) := [others => 0.0001];
      Signal   : constant Kinds.Real_List (1 .. 8) := [others => 1.0];
      Output   : Kinds.Real_List (1 .. 8) := [others => 0.0];
      Scratch  : Kinds.Real_List (1 .. 48) := [others => 0.0];
      Error    : Error_Value;
   begin
      Wf.Wiener_Deconvolve (Data, Response, Noise, Signal, Output, Scratch, Error);
      if not Failed (Error) then
         Show ("output 3", Output (3));
         Show ("output 4", Output (4));
      end if;
   end Example_Wiener_Deconvolve;
```

<!-- output: Wiener_Deconvolve -->

```text
output 3: 0.99986565
output 4: 0.00006795
```

**Method:** The steps are the steps of the Rust function `wiener_deconvolve`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Wiener_Deconvolve_U`

**In plain words:** Removes the response and gives the uncertainty of each output. (Rust `wiener_deconvolve_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Waveform`.

```ada
procedure Wiener_Deconvolve_U (Data         : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Data` | `Kinds.Real_List` | signal unit | Measured waveform | not empty, finite |
| `Response` | `Kinds.Real_List` | none | Impulse response of the detector | same length as Data |
| `Noise_Power` | `Kinds.Real_List` | power | Noise power, in DFT order | >= 0, same length |
| `Signal_Power` | `Kinds.Real_List` | power | Signal power, in DFT order | > 0, same length |
| `Std_Dev` | `Kinds.Real_List` | signal unit | Standard deviation of each sample | one value, or one for each sample |
| `Output`, `Output_Std` | `Kinds.Real_List` (in out) | signal unit | Receive the result | at least n items |
| `Scratch` | `Kinds.Real_List` (in out) | none | Work space | at least 6 n items |

**Result:** The restored waveform and its standard deviations.

**Errors:** `Length`, `Invalid_Input` (`noise_power`, `signal_power`, `response`, `std_dev`) or `Overflow` (`wiener_deconvolve`). Cause: an input breaks a limit. Fix: change the input. `Output` is unchanged on error.

**Example:** the program prints the lines below.

<!-- example: Wiener_Deconvolve_U -->

```ada
   procedure Example_Wiener_Deconvolve_U is
      Data       : constant Kinds.Real_List := [0.0, 0.0, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0];
      Response   : constant Kinds.Real_List := [1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
      Noise      : constant Kinds.Real_List (1 .. 8) := [others => 0.0001];
      Signal     : constant Kinds.Real_List (1 .. 8) := [others => 1.0];
      Std_Dev    : constant Kinds.Real_List := [0.01];
      Output     : Kinds.Real_List (1 .. 8) := [others => 0.0];
      Output_Std : Kinds.Real_List (1 .. 8) := [others => 0.0];
      Scratch    : Kinds.Real_List (1 .. 48) := [others => 0.0];
      Error      : Error_Value;
   begin
      Wf.Wiener_Deconvolve_U
        (Data, Response, Noise, Signal, Std_Dev, Output, Output_Std, Scratch, Error);
      if not Failed (Error) then
         Show ("output 3", Output (3));
         Show ("uncertainty", Output_Std (3));
      end if;
   end Example_Wiener_Deconvolve_U;
```

<!-- output: Wiener_Deconvolve_U -->

```text
output 3: 0.99986565
uncertainty: 0.01158953
```

**Method:** The steps are the steps of the Rust function `wiener_deconvolve_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Transverse_Momentum`

**In plain words:** Computes the order-zero Hankel integral of a function, the transverse-momentum transform. (Rust `transverse_momentum`.)

**Call:** in the package `Ricemath_Hep_Spectral.Transverse`.

```ada
function Transverse_Momentum (F     : not null access function (B : Real) return Real;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `F` | access function (B : Real) return Real | unit of F | Function to integrate | finite values |
| `Q` | `Real` | 1 / length | Transverse variable | finite, > 0 |
| `Step` | `Real` | none | Step h of the rule | finite, > 0 |
| `Terms` | `Natural` | count | Number of zeros of J_0 | > 0 |

**Result:** `Inverted_Result`: `Item.Value` has the unit of F times length squared. `Item.Error` is an error estimate.

**Errors:** `Invalid_Input` (`q`, `step`, `terms`, `f`) or `Overflow` (`transverse_momentum`). Cause: an input breaks a limit, or `F` gives a value that is not finite. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Transverse_Momentum -->

```ada
   procedure Example_Transverse_Momentum is
      R : constant Kinds.Inverted_Result :=
        Tv.Transverse_Momentum (Normal_Density'Access, 1.0, 0.001, 4096);
   begin
      if not Failed (R.Error) then
         Show ("transform at q = 1", R.Item.Value);
         Put_Line ("error estimate below 1e-6: " & Boolean'Image (R.Item.Error < 1.0E-6));
      end if;
   end Example_Transverse_Momentum;
```

<!-- output: Transverse_Momentum -->

```text
transform at q = 1: 0.60653066
error estimate below 1e-6: TRUE
```

**Method:** The steps are the steps of the Rust function `transverse_momentum`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Beam_Tune`

**In plain words:** Finds the tune of a beam from turn-by-turn readings. (Rust `beam_tune`.)

**Call:** in the package `Ricemath_Hep_Spectral.Tune`.

```ada
procedure Beam_Tune (Turns : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Turns` | `Kinds.Real_List` | position | One reading for each turn | at least 4 items, finite, not all 0 |
| `Work` | `Kinds.Real_List` (in out) | none | Work space | at least Turns'Length items |

**Result:** `Value`: the tune, in oscillations per turn, from 0 to 0.5.

**Errors:** `Invalid_Input` (`turns`) or `Length` (`work`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Beam_Tune -->

```ada
   procedure Example_Beam_Tune is
      Turns : constant Kinds.Real_List := Sine_Turns;
      Work  : Kinds.Real_List (1 .. 32) := [others => 0.0];
      Value : Long_Float;
      Error : Error_Value;
   begin
      Tn.Beam_Tune (Turns, Work, Value, Error);
      if not Failed (Error) then
         Show ("tune", Value);
      end if;
   end Example_Beam_Tune;
```

<!-- output: Beam_Tune -->

```text
tune: 0.19999859
```

**Method:** The steps are the steps of the Rust function `beam_tune`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Beam_Tune_U`

**In plain words:** Finds the tune and its uncertainty. (Rust `beam_tune_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Tune`.

```ada
procedure Beam_Tune_U (Turns       : Kinds.Real_List;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Turns` | `Kinds.Real_List` | position | One reading for each turn | as Beam_Tune |
| `Std_Dev` | `Kinds.Real_List` | position | Standard deviation of each reading | one value, or one for each turn |
| `Work` | `Kinds.Real_List` (in out) | none | Work space | at least Turns'Length items |

**Result:** `Value` and `Uncertainty`, in oscillations per turn.

**Errors:** `Invalid_Input` (`turns`, `std_dev`), `Length` or `Overflow` (`beam_tune_u`). Cause: an input breaks a limit, or the peak is on the boundary. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Beam_Tune_U -->

```ada
   procedure Example_Beam_Tune_U is
      Turns       : constant Kinds.Real_List := Sine_Turns;
      Std_Dev     : constant Kinds.Real_List := [0.01];
      Work        : Kinds.Real_List (1 .. 32) := [others => 0.0];
      Value       : Long_Float;
      Uncertainty : Long_Float;
      Error       : Error_Value;
   begin
      Tn.Beam_Tune_U (Turns, Std_Dev, Work, Value, Uncertainty, Error);
      if not Failed (Error) then
         Show ("tune", Value);
         Show ("uncertainty", Uncertainty);
      end if;
   end Example_Beam_Tune_U;
```

<!-- output: Beam_Tune_U -->

```text
tune: 0.19999859
uncertainty: 0.00006920
```

**Method:** The steps are the steps of the Rust function `beam_tune_u`; see its doc comment in `src/`. The comment of the spec in `ada/src/` names the rule.

### `Thrust`

**In plain words:** Gives the thrust of an event: how much of the momentum lies along one axis. It is near 1 for two jets and near 1/2 for a round event, and it also gives the thrust major and minor. (Rust `thrust`.)

**Call:** in the package `Ricemath_Hep_Spectral.Event_Shapes`.

```ada
procedure Thrust (Momenta : Kinds.Momentum_List;
                  Result  : out Thrust_Value;
                  Error   : out Error_Value);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz], one unit for all | at least 1 item, finite, not all 0 |
| `Result` | `Thrust_Value` (out) | none | Thrust, Axis, Major, Major_Axis, Minor, Minor_Axis | |
| `Error` | `Error_Value` (out) | none | Kind `Ok` when the call is good | |

**Result:** `Result.Thrust` is from 1/2 to 1. `Major` and `Minor` are from 0 to 1. The axes are unit vectors. The result has no unit.

**Errors:** `Length` (empty list) or `Invalid_Input` (`momenta`: not finite, all 0, or more than 24 particles). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Thrust -->

```ada
   procedure Example_Thrust is
      Momenta : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
      Result  : Shapes.Thrust_Value;
      Error   : Error_Value;
   begin
      Shapes.Thrust (Momenta, Result, Error);
      if not Failed (Error) then
         Show ("thrust", Result.Thrust);
         Show ("major", Result.Major);
      end if;
   end Example_Thrust;
```

<!-- output: Thrust -->

```text
thrust: 1.00000000
major: 0.00000000
```

**Method:** The steps are the steps of the Rust function `thrust`; see `docs/expansion/event-shapes-rs.md`. The comment of the spec in `ada/src/` names the rule.

### `Thrust_U`

**In plain words:** Gives the thrust and its standard uncertainty. (Rust `thrust_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Event_Shapes`.

```ada
procedure Thrust_U (Momenta : Kinds.Momentum_List;
                    Std_Dev : Kinds.Momentum_List;
                    Result  : out Thrust_Value;
                    Std     : out Real;
                    Error   : out Error_Value);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz], one unit for all | at least 1 item, finite, not all 0 |
| `Std_Dev` | `Kinds.Momentum_List` | momentum | Standard uncertainty of each component; one item for each momentum | finite, not negative |
| `Result` | `Thrust_Value` (out) | none | Same bits as `Thrust` | |
| `Std` | `Real` (out) | none | Uncertainty of the thrust | |
| `Error` | `Error_Value` (out) | none | Kind `Ok` when the call is good | |

**Result:** `Result` is the result of `Thrust`. `Std` is the standard uncertainty of the thrust; the major and the minor have none.

**Errors:** `Length` (`momenta` or `std_dev`) or `Invalid_Input` (`momenta`, `std_dev`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Thrust_U -->

```ada
   procedure Example_Thrust_U is
      Momenta : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 45.0], [0.0, 0.0, -45.0]];
      Std_Dev : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
      Result  : Shapes.Thrust_Value;
      Std     : Long_Float;
      Error   : Error_Value;
   begin
      Shapes.Thrust_U (Momenta, Std_Dev, Result, Std, Error);
      if not Failed (Error) then
         Show ("thrust", Result.Thrust);
         Show ("uncertainty", Std);
      end if;
   end Example_Thrust_U;
```

<!-- output: Thrust_U -->

```text
thrust: 1.00000000
uncertainty: 0.00000000
```

**Method:** The steps are the steps of the Rust function `thrust_u`; see `docs/expansion/event-shapes-rs.md`. The comment of the spec in `ada/src/` names the rule.

### `Sphericity`

**In plain words:** Gives the sphericity and the aplanarity of an event, and the three eigenvalues of its momentum tensor. (Rust `sphericity`.)

**Call:** in the package `Ricemath_Hep_Spectral.Event_Shapes`.

```ada
procedure Sphericity (Momenta : Kinds.Momentum_List;
                      Result  : out Sphericity_Value;
                      Error   : out Error_Value);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz], one unit for all | at least 1 item, finite, not all 0 |
| `Result` | `Sphericity_Value` (out) | none | Sphericity, Aplanarity, Eigenvalues | |
| `Error` | `Error_Value` (out) | none | Kind `Ok` when the call is good | |

**Result:** `Sphericity` is from 0 (two jets) to 1 (round). `Aplanarity` is from 0 to 1/2. `Eigenvalues` are largest first. The result has no unit.

**Errors:** `Length` (empty list) or `Invalid_Input` (`momenta`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Sphericity -->

```ada
   procedure Example_Sphericity is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Result  : Shapes.Sphericity_Value;
      Error   : Error_Value;
   begin
      Shapes.Sphericity (Momenta, Result, Error);
      if not Failed (Error) then
         Show ("sphericity", Result.Sphericity);
         Show ("aplanarity", Result.Aplanarity);
      end if;
   end Example_Sphericity;
```

<!-- output: Sphericity -->

```text
sphericity: 1.00000000
aplanarity: 0.50000000
```

**Method:** The steps are the steps of the Rust function `sphericity`; see `docs/expansion/event-shapes-rs.md`. The comment of the spec in `ada/src/` names the rule.

### `Sphericity_U`

**In plain words:** Gives the sphericity and the aplanarity, with their standard uncertainties. (Rust `sphericity_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Event_Shapes`.

```ada
procedure Sphericity_U (Momenta : Kinds.Momentum_List;
                        Std_Dev : Kinds.Momentum_List;
                        Result  : out Sphericity_Value;
                        Std     : out Real_Pair;
                        Error   : out Error_Value);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz], one unit for all | at least 1 item, finite, not all 0 |
| `Std_Dev` | `Kinds.Momentum_List` | momentum | Standard uncertainty of each component; one item for each momentum | finite, not negative |
| `Result` | `Sphericity_Value` (out) | none | Same bits as `Sphericity` | |
| `Std` | `Real_Pair` (out) | none | Uncertainty of [sphericity, aplanarity] | |
| `Error` | `Error_Value` (out) | none | Kind `Ok` when the call is good | |

**Result:** `Result` is the result of `Sphericity`. `Std (1)` is the uncertainty of the sphericity and `Std (2)` is that of the aplanarity.

**Errors:** `Length` (`momenta` or `std_dev`) or `Invalid_Input` (`momenta`, `std_dev`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Sphericity_U -->

```ada
   procedure Example_Sphericity_U is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Std_Dev : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
      Result  : Shapes.Sphericity_Value;
      Std     : Shapes.Real_Pair;
      Error   : Error_Value;
   begin
      Shapes.Sphericity_U (Momenta, Std_Dev, Result, Std, Error);
      if not Failed (Error) then
         Show ("sphericity", Result.Sphericity);
         Show ("uncertainty", Std (1));
      end if;
   end Example_Sphericity_U;
```

<!-- output: Sphericity_U -->

```text
sphericity: 1.00000000
uncertainty: 0.00000000
```

**Method:** The steps are the steps of the Rust function `sphericity_u`; see `docs/expansion/event-shapes-rs.md`. The comment of the spec in `ada/src/` names the rule.

### `Linear_Tensor`

**In plain words:** Gives the shapes C and D of an event, from the linear momentum tensor. C is large for a round event. (Rust `linear_tensor`.)

**Call:** in the package `Ricemath_Hep_Spectral.Event_Shapes`.

```ada
procedure Linear_Tensor (Momenta : Kinds.Momentum_List;
                         Result  : out Linear_Tensor_Value;
                         Error   : out Error_Value);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz], one unit for all | at least 1 item, finite, not all 0 |
| `Result` | `Linear_Tensor_Value` (out) | none | C, D, Eigenvalues | |
| `Error` | `Error_Value` (out) | none | Kind `Ok` when the call is good | |

**Result:** `C` and `D` are from 0 to 1. `Eigenvalues` are largest first. The result has no unit.

**Errors:** `Length` (empty list) or `Invalid_Input` (`momenta`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Linear_Tensor -->

```ada
   procedure Example_Linear_Tensor is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Result  : Shapes.Linear_Tensor_Value;
      Error   : Error_Value;
   begin
      Shapes.Linear_Tensor (Momenta, Result, Error);
      if not Failed (Error) then
         Show ("C", Result.C);
         Show ("D", Result.D);
      end if;
   end Example_Linear_Tensor;
```

<!-- output: Linear_Tensor -->

```text
C: 1.00000000
D: 1.00000000
```

**Method:** The steps are the steps of the Rust function `linear_tensor`; see `docs/expansion/event-shapes-rs.md`. The comment of the spec in `ada/src/` names the rule.

### `Linear_Tensor_U`

**In plain words:** Gives C and D with their standard uncertainties. (Rust `linear_tensor_u`.)

**Call:** in the package `Ricemath_Hep_Spectral.Event_Shapes`.

```ada
procedure Linear_Tensor_U (Momenta : Kinds.Momentum_List;
                           Std_Dev : Kinds.Momentum_List;
                           Result  : out Linear_Tensor_Value;
                           Std     : out Real_Pair;
                           Error   : out Error_Value);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz], one unit for all | at least 1 item, finite, not all 0 |
| `Std_Dev` | `Kinds.Momentum_List` | momentum | Standard uncertainty of each component; one item for each momentum | finite, not negative |
| `Result` | `Linear_Tensor_Value` (out) | none | Same bits as `Linear_Tensor` | |
| `Std` | `Real_Pair` (out) | none | Uncertainty of [C, D] | |
| `Error` | `Error_Value` (out) | none | Kind `Ok` when the call is good | |

**Result:** `Result` is the result of `Linear_Tensor`. `Std (1)` is the uncertainty of C and `Std (2)` is that of D.

**Errors:** `Length` (`momenta` or `std_dev`) or `Invalid_Input` (`momenta`, `std_dev`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Linear_Tensor_U -->

```ada
   procedure Example_Linear_Tensor_U is
      Momenta : constant Kinds.Momentum_List :=
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Std_Dev : constant Kinds.Momentum_List :=
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
      Result  : Shapes.Linear_Tensor_Value;
      Std     : Shapes.Real_Pair;
      Error   : Error_Value;
   begin
      Shapes.Linear_Tensor_U (Momenta, Std_Dev, Result, Std, Error);
      if not Failed (Error) then
         Show ("C", Result.C);
         Show ("uncertainty of C", Std (1));
      end if;
   end Example_Linear_Tensor_U;
```

<!-- output: Linear_Tensor_U -->

```text
C: 1.00000000
uncertainty of C: 0.00000000
```

**Method:** The steps are the steps of the Rust function `linear_tensor_u`; see `docs/expansion/event-shapes-rs.md`. The comment of the spec in `ada/src/` names the rule.

### `Event_Isotropy_Work_Len`

**In plain words:** Gives the number of work items that `Event_Isotropy` needs for a number of particles. (Rust `event_isotropy_work_len`.)

**Call:** in the package `Ricemath_Hep_Spectral.Event_Shapes`.

```ada
function Event_Isotropy_Work_Len (Particles : Natural) return Natural;
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Particles` | `Natural` | none | Number of momenta | |

**Result:** The function returns 2 times `Particles`.

**Errors:** None. The function raises no error.

**Example:** the program prints the lines below.

<!-- example: Event_Isotropy_Work_Len -->

```ada
   procedure Example_Event_Isotropy_Work_Len is
   begin
      Show ("work items for 4 particles",
            Long_Float (Shapes.Event_Isotropy_Work_Len (4)));
   end Example_Event_Isotropy_Work_Len;
```

<!-- output: Event_Isotropy_Work_Len -->

```text
work items for 4 particles: 8.00000000
```

**Method:** The steps are the steps of the Rust function `event_isotropy_work_len`; see `docs/expansion/event-shapes-rs.md`. The comment of the spec in `ada/src/` names the rule.

### `Event_Isotropy`

**In plain words:** Measures how far the transverse momenta of an event are from an even spread around the beam. The result is the Wasserstein-1 distance on the circle, in radians. (Rust `event_isotropy`.)

**Call:** in the package `Ricemath_Hep_Spectral.Event_Shapes`.

```ada
procedure Event_Isotropy (Momenta     : Kinds.Momentum_List;
                          Ring_Points : Natural;
                          Metric      : Ring_Metric;
                          Work        : in out Kinds.Real_List;
                          Result      : out Real;
                          Error       : out Error_Value);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `Momenta` | `Kinds.Momentum_List` | momentum | Three-vectors [px, py, pz], one unit for all | at least 1 item, finite, not all 0 |
| `Ring_Points` | `Natural` | none | Number of equal weights on the ring | 1 to 65536 |
| `Metric` | `Ring_Metric` | none | The ground distance; only `Arc` | |
| `Work` | `Kinds.Real_List` (in out) | none | Scratch space | at least `Event_Isotropy_Work_Len (Momenta'Length)` items |
| `Result` | `Real` (out) | radian | The distance | |
| `Error` | `Error_Value` (out) | none | Kind `Ok` when the call is good | |

**Result:** `Result` is from 0 to pi. The momenta are scaled by the largest transverse momentum; a particle with no transverse momentum has no weight.

**Errors:** `Length` (`work` too short, or empty `momenta`) or `Invalid_Input` (`ring_points`, `momenta`). Cause: an input breaks a limit. Fix: change the input.

**Example:** the program prints the lines below.

<!-- example: Event_Isotropy -->

```ada
   procedure Example_Event_Isotropy is
      Momenta : constant Kinds.Momentum_List :=
        [[3.0, 4.0, 2.0], [-4.0, 3.0, 6.0], [-7.0, 24.0, -2.0]];
      Work    : Kinds.Real_List
        (1 .. Shapes.Event_Isotropy_Work_Len (Momenta'Length));
      Result  : Long_Float;
      Error   : Error_Value;
   begin
      Shapes.Event_Isotropy (Momenta, 5, Shapes.Arc, Work, Result, Error);
      if not Failed (Error) then
         Show ("distance in radians", Result);
      end if;
   end Example_Event_Isotropy;
```

<!-- output: Event_Isotropy -->

```text
distance in radians: 1.40315567
```

**Method:** The steps are the steps of the Rust function `event_isotropy`; see `docs/expansion/event-shapes-rs.md`. The comment of the spec in `ada/src/` names the rule.

## Errors

An error is a value of the type `Ricemath_Hep_Spectral.Error_Value`. Read `Error.Kind` and use `Message (Error)` for the text. A function never raises an exception for a bad input.

| Kind | Fields | Text (as the Rust `Display`) |
|---|---|---|
| `Ok` | none | no error |
| `Invalid_Input` | `Input_Name`, `Input_Reason` | `name: reason` |
| `Length` | `Length_Name`, `Expected`, `Found` | `name: length 3, expected 4` |
| `Overflow` | `Function_Name` | `function: the value does not fit` |
| `Write` | none | `the writer reported an error` |

## Number types

Use `Float` or `Long_Float`, or any type that is `digits <>`. Both types are tested. The Landau functions do their inner work in `Long_Float` for every `Real`, as the Rust code does. The unit of each value is in the tables above.

## Accuracy

The Ada functions take the steps of the Rust code. The results are within the tolerance of each fixture row of `tests/fixtures/`, with the same bounds as the Rust tests. They are not bit-identical to the Rust results, because the compiler and its math library differ. The code builds with `-ffp-contract=off`, so no product is fused into a sum.

## Release notes

Parts 1 to 6 of the Ada port are done: all 29 functions, the fixture replays, the checked examples of this page, and the text for the Alire index.

## Help

Read the comment above each subprogram in `ada/src/`. It names the Rust function and the errors.

## Technical notes

**Tests.** `tools/gate.sh` builds the crate with warnings as errors, runs `gnatformat --check`, `gnatcheck` and `gnatprove` (level 2, silver), and runs the AUnit tests. The test `Doc_Tests` keeps the code and the output of every example above equal to `ada/examples/doc_example.adb`, checks that each public function has a section, and checks `ada/alire.toml`. To print all examples, build `ada/examples/doc_examples.gpr` and run `show_example`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-hep-spectral/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
