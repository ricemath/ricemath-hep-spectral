package com.ricemath.hepspectral;

import java.util.Arrays;

/** The example of java/README.md. The gate checks that its output is the output in the page. */
public final class Example {
    private Example() {
    }

    /**
     * Prints the example output.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double[] density = {0.0, 0.0, 1.0, 0.0, 0.0};
        double[] smeared = HepSpectral.smear(density, 1.0, 1.0);
        System.out.println("smeared: " + Arrays.toString(smeared));
        HepSpectral.Uncertain u = HepSpectral.smearU(density, new double[] {0.1, 0.1, 0.1, 0.1, 0.1}, 1.0, 1.0);
        System.out.println("uncertainty: " + Arrays.toString(u.stdDev()));
        System.out.println("tune: " + HepSpectral.beamTune(new double[] {1, 0, -1, 0, 1, 0, -1, 0}));
        try {
            HepSpectral.smear(density, 0.0, 1.0);
        } catch (HepSpectralException e) {
            System.out.println("error: " + e.kind() + " " + e.name() + ": " + e.reason());
        }
    }
}
