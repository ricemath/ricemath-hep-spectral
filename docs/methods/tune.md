# Methods: tune

## beam_tune

What it calculates: the fractional tune of a beam from turn-by-turn positions.

Equation: the largest line of the symmetric Hann-windowed power spectrum in `[0, 0.5]` per turn.

Steps: window the turns; evaluate the power on a half-bin grid; take the largest line (the lower frequency on a tie); refine by a safeguarded Newton search.

Range and errors: no mean is removed, so a dominant DC line can return zero. Unresolved nearby lines can move the peak. Cost O(n^2); `work` has the length of `turns`.

Source: Laskar 1990 (key laskar1990). Not read; stays in the gap list.
