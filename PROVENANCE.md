# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

Landau 1944, Koelbig and Schorr 1984 (the paper), Panjer 1981, Gil-Pelaez 1951, Fox and Wolfram 1978, Gatti and Manfredi 1986, Cleland and Stern 1994, Ogata 2005, Laskar 1990, as recalled (`read: none`).

`read: none` means that no text of the source was read for the seed.

## Not permitted

ROOT and RooFit (LGPL), FFTW and `mcfit` (GPL), and the CERNLIB programs: do not read, run or copy them. `hankel`: its licence is not checked, so do not read it.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| mpmath | BSD-3-Clause | called by the fixture generator |
| numpy | BSD-3-Clause | called by the fixture generator |
