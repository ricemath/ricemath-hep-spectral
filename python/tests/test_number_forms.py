"""Number-form dispatch and coverage of the public Python functions."""

import unittest
from fractions import Fraction

import pyrmathhepspectral as hs


class NumberForms(unittest.TestCase):
    """Real arguments select the matching native number form."""

    def test_rounded_integer_rejection(self) -> None:
        """Given 2**53 + 1, when a rounded form runs, then it rejects the integer."""
        with self.assertRaises(hs.HepSpectralError):
            hs.langaus_pdf(2**53 + 1, [0.0, 1.0, 0.5])
        with self.assertRaises(hs.HepSpectralError):
            hs.smear_scratch_len(4, 2**53 + 1, 0.0)

    def test_ratio_and_bool(self) -> None:
        """Given exact inputs, when dispatched, then ratios work and bool is refused."""
        self.assertEqual(hs.smear_scratch_len(4, Fraction(1), Fraction(0)), 0)
        with self.assertRaises(hs.HepSpectralError):
            hs.langaus_pdf(True, [0.0, 1.0, 0.5])
        with self.assertRaises(ZeroDivisionError):
            hs.langaus_pdf(Fraction(1, 0), [0.0, 1.0, 0.5])
