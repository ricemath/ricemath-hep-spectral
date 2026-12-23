/* Adapt a Python out-pointer callback to the C struct-return callback. */
#include "ricemath_hep_spectral.h"
typedef void (*PythonPhi)(double, void *, double *);
typedef struct PythonContext {
    PythonPhi phi;
    void *context;
} PythonContext;
typedef struct PythonInversion {
    PythonPhi phi;
    void *context;
    double x;
    Limits64 limits;
    Inverted64 *result;
} PythonInversion;
int32_t rm_hepspectral_python_density_at(PythonInversion args, Detail *detail);
int32_t rm_hepspectral_python_distribution_at(PythonInversion args, Detail *detail);
static Pair64 evaluate(double t, void *context) {
    PythonContext *state = context;
    double pair[2] = {0.0, 0.0};
    state->phi(t, state->context, pair);
    Pair64 result = {pair[0], pair[1]};
    return result;
}
int32_t rm_hepspectral_python_density_at(PythonInversion args, Detail *detail) {
    PythonContext state = {args.phi, args.context};
    DensityAt64 call = {evaluate, &state, args.x, args.limits, args.result};
    return rm_hepspectral_density_at(call, detail);
}
int32_t rm_hepspectral_python_distribution_at(PythonInversion args, Detail *detail) {
    PythonContext state = {args.phi, args.context};
    DistributionAt64 call = {evaluate, &state, args.x, args.limits, args.result};
    return rm_hepspectral_distribution_at(call, detail);
}
