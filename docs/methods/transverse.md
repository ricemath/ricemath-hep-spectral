# Methods: transverse

## transverse_momentum

What it calculates: the order-zero Hankel integral of transverse-momentum physics, with an error value.

Equation: `integral from 0 to infinity of b f(b) J_0(q b) db`.

Steps: Ogata's double exponential rule; two sums with step `step` and `step/2`, each with at most `terms` nodes; return the finer sum; the error value adds the gap between the sums, the absolute last eight terms and a rounding term. Work is in f64.

Range and errors: `q` and `step` finite and positive; `terms` a positive limit; the callback is finite and decays enough. The error value is not a bound for arbitrary callbacks.

Source: Ogata 2005 (key ogata2005). Not read; stays in the gap list.
