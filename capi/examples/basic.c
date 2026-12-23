#include "ricemath_hep_spectral.h"
#include <stdio.h>

int main(void)
{
    const double samples[] = {2.0, -0.5};
    const double amplitude[] = {1.0, 0.0};
    const double time[] = {0.0, -1.0};
    Pair64 result = {0.0, 0.0};
    const ApplyFilter64 args = {{samples, 2}, {amplitude, 2}, {time, 2}, &result};
    if (rm_hepspectral_apply_filter(args, NULL) != RM_HEPSPECTRAL_OK) {
        return 1;
    }
    printf("%.1f %.1f\n", result.first, result.second);
    return 0;
}
