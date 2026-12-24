/* .Call wrappers for the f64 C library of capi/. Each wrapper returns a number or a list.
 * On a library error it returns list(kind, name, reason); the R code turns that into a condition. */
#include <R.h>
#include <Rinternals.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_hep_spectral.h"

static Input64 in(SEXP x)
{
    Input64 r;
    r.data = REAL(x);
    r.len = (size_t)XLENGTH(x);
    return r;
}

static Triples64 tri(SEXP x)
{
    Triples64 r;
    r.data = (const double(*)[3])REAL(x);
    r.len = (size_t)XLENGTH(x) / 3U;
    return r;
}

static Output64 outbuf(size_t n)
{
    Output64 o;
    size_t m = n > 0U ? n : 1U;
    o.data = (double *)R_alloc(m, sizeof(double));
    o.staging = (double *)R_alloc(m, sizeof(double));
    memset(o.data, 0, m * sizeof(double));
    memset(o.staging, 0, m * sizeof(double));
    o.len = n;
    return o;
}

static size_t cnt(SEXP x)
{
    double v = asReal(x);
    return (v >= 0.0 && v < 9.0e15) ? (size_t)v : (size_t)0;
}

static SEXP copy(const Output64 *o)
{
    SEXP r = PROTECT(allocVector(REALSXP, (R_xlen_t)o->len));
    if (o->len > 0U) {
        memcpy(REAL(r), o->data, o->len * sizeof(double));
    }
    UNPROTECT(1);
    return r;
}

static SEXP fail(int32_t status, const Detail *d)
{
    SEXP r = PROTECT(allocVector(VECSXP, 3));
    SEXP nm = PROTECT(allocVector(STRSXP, 3));
    SET_VECTOR_ELT(r, 0, ScalarInteger((int)status));
    SET_VECTOR_ELT(r, 1, ScalarString(mkCharLenCE((const char *)d->name, (int)d->name_len, CE_UTF8)));
    SET_VECTOR_ELT(r, 2, ScalarString(mkCharLenCE((const char *)d->reason, (int)d->reason_len, CE_UTF8)));
    SET_STRING_ELT(nm, 0, mkChar("kind"));
    SET_STRING_ELT(nm, 1, mkChar("name"));
    SET_STRING_ELT(nm, 2, mkChar("reason"));
    setAttrib(r, R_NamesSymbol, nm);
    UNPROTECT(2);
    return r;
}


static SEXP fail_text(int32_t status, const char *name, const char *reason)
{
    Detail d;
    memset(&d, 0, sizeof d);
    d.name_len = strlen(name) < sizeof d.name ? strlen(name) : sizeof d.name;
    memcpy(d.name, name, d.name_len);
    d.reason_len = strlen(reason) < sizeof d.reason ? strlen(reason) : sizeof d.reason;
    memcpy(d.reason, reason, d.reason_len);
    return fail(status, &d);
}

static SEXP pair(Pair64 p)
{
    SEXP r = PROTECT(allocVector(REALSXP, 2));
    REAL(r)[0] = p.first;
    REAL(r)[1] = p.second;
    UNPROTECT(1);
    return r;
}

static SEXP two(const Output64 *a, const Output64 *b)
{
    SEXP r = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(r, 0, copy(a));
    SET_VECTOR_ELT(r, 1, copy(b));
    UNPROTECT(1);
    return r;
}

static SEXP length_result(int32_t st, const Detail *d, size_t v)
{
    return st != 0 ? fail(st, d) : ScalarReal((double)v);
}

SEXP hs_smear_scratch_len(SEXP n, SEXP step, SEXP res)
{
    Detail d;
    size_t v = 0;
    SmearScratchLen64 a = {cnt(n), asReal(step), asReal(res), &v};
    int32_t st = rm_hepspectral_smear_scratch_len(a, &d);
    return length_result(st, &d, v);
}

SEXP hs_smear_kernel_scratch_len(SEXP n, SEXP k)
{
    Detail d;
    size_t v = 0;
    SmearKernelScratchLen64 a = {cnt(n), cnt(k), &v};
    int32_t st = rm_hepspectral_smear_kernel_scratch_len(a, &d);
    return length_result(st, &d, v);
}

SEXP hs_cp_scratch_len(SEXP n, SEXP k)
{
    Detail d;
    size_t v = 0;
    CompoundPoissonScratchLen64 a = {cnt(n), cnt(k), &v};
    int32_t st = rm_hepspectral_compound_poisson_scratch_len(a, &d);
    return length_result(st, &d, v);
}

SEXP hs_smear(SEXP x, SEXP step, SEXP res, SEXP scr)
{
    Detail d;
    Output64 o = outbuf((size_t)XLENGTH(x));
    Smear64 a = {in(x), asReal(step), asReal(res), o, outbuf(cnt(scr))};
    int32_t st = rm_hepspectral_smear(a, &d);
    return st != 0 ? fail(st, &d) : copy(&o);
}

SEXP hs_smear_u(SEXP x, SEXP sd, SEXP step, SEXP res, SEXP scr)
{
    Detail d;
    Output64 o = outbuf((size_t)XLENGTH(x));
    Output64 e = outbuf((size_t)XLENGTH(x));
    SmearU64 a = {in(x), in(sd), asReal(step), asReal(res), o, e, outbuf(cnt(scr))};
    int32_t st = rm_hepspectral_smear_u(a, &d);
    return st != 0 ? fail(st, &d) : two(&o, &e);
}

SEXP hs_smear_kernel(SEXP x, SEXP k, SEXP scr)
{
    Detail d;
    Output64 o = outbuf((size_t)XLENGTH(x));
    SmearKernel64 a = {in(x), in(k), o, outbuf(cnt(scr))};
    int32_t st = rm_hepspectral_smear_kernel(a, &d);
    return st != 0 ? fail(st, &d) : copy(&o);
}

SEXP hs_smear_kernel_u(SEXP x, SEXP sd, SEXP k, SEXP scr)
{
    Detail d;
    Output64 o = outbuf((size_t)XLENGTH(x));
    Output64 e = outbuf((size_t)XLENGTH(x));
    SmearKernelU64 a = {in(x), in(sd), in(k), o, e, outbuf(cnt(scr))};
    int32_t st = rm_hepspectral_smear_kernel_u(a, &d);
    return st != 0 ? fail(st, &d) : two(&o, &e);
}

static int langaus_params(SEXP p, Langaus64 *out)
{
    if (XLENGTH(p) != 3) {
        return 0;
    }
    out->location = REAL(p)[0];
    out->width = REAL(p)[1];
    out->sigma = REAL(p)[2];
    return 1;
}

/* which: 0 pdf, 1 cdf. sd is NULL or three numbers. */
SEXP hs_langaus(SEXP which, SEXP x, SEXP p, SEXP sd)
{
    Detail d;
    Langaus64 par;
    Langaus64 sdp;
    int32_t st;
    int cdf = asInteger(which) == 1;
    if (!langaus_params(p, &par)) {
        return fail_text(RM_HEPSPECTRAL_LENGTH, "parameters", "needs location, width and sigma");
    }
    if (sd == R_NilValue) {
        double v = 0.0;
        if (cdf) {
            LangausCdf64 a = {asReal(x), par, &v};
            st = rm_hepspectral_langaus_cdf(a, &d);
        } else {
            LangausPdf64 a = {asReal(x), par, &v};
            st = rm_hepspectral_langaus_pdf(a, &d);
        }
        return st != 0 ? fail(st, &d) : ScalarReal(v);
    }
    if (!langaus_params(sd, &sdp)) {
        return fail_text(RM_HEPSPECTRAL_LENGTH, "std_dev", "needs three parameter uncertainties");
    }
    {
        Pair64 v = {0.0, 0.0};
        if (cdf) {
            LangausCdfU64 a = {asReal(x), par, sdp, &v};
            st = rm_hepspectral_langaus_cdf_u(a, &d);
        } else {
            LangausPdfU64 a = {asReal(x), par, sdp, &v};
            st = rm_hepspectral_langaus_pdf_u(a, &d);
        }
        return st != 0 ? fail(st, &d) : pair(v);
    }
}

SEXP hs_langaus_mode(SEXP p)
{
    Detail d;
    Langaus64 par;
    double v = 0.0;
    int32_t st;
    LangausMode64 a;
    if (!langaus_params(p, &par)) {
        return fail_text(RM_HEPSPECTRAL_LENGTH, "parameters", "needs location, width and sigma");
    }
    a.parameters = par;
    a.result = &v;
    st = rm_hepspectral_langaus_mode(a, &d);
    return st != 0 ? fail(st, &d) : ScalarReal(v);
}

SEXP hs_fox_wolfram(SEXP mom, SEXP moments)
{
    Detail d;
    Output64 o = outbuf(cnt(moments));
    FoxWolfram64 a = {tri(mom), o};
    int32_t st = rm_hepspectral_fox_wolfram(a, &d);
    return st != 0 ? fail(st, &d) : copy(&o);
}

SEXP hs_fox_wolfram_u(SEXP mom, SEXP sd, SEXP moments)
{
    Detail d;
    Output64 o = outbuf(cnt(moments));
    Output64 e = outbuf(cnt(moments));
    FoxWolframU64 a = {tri(mom), tri(sd), o, e};
    int32_t st = rm_hepspectral_fox_wolfram_u(a, &d);
    return st != 0 ? fail(st, &d) : two(&o, &e);
}

static void shape2(SEXP s, size_t out[2])
{
    out[0] = cnt(ScalarReal(REAL(s)[0]));
    out[1] = cnt(ScalarReal(REAL(s)[1]));
}

SEXP hs_jet(SEXP img, SEXP shape, SEXP ker, SEXP kshape)
{
    Detail d;
    Output64 o = outbuf((size_t)XLENGTH(img));
    JetImageFilter64 a;
    int32_t st;
    memset(&a, 0, sizeof a);
    a.image = in(img);
    shape2(shape, a.shape);
    a.kernel = in(ker);
    shape2(kshape, a.kernel_shape);
    a.out = o;
    a.scratch = outbuf(a.shape[1]);
    st = rm_hepspectral_jet_image_filter(a, &d);
    return st != 0 ? fail(st, &d) : copy(&o);
}

SEXP hs_jet_u(SEXP img, SEXP sd, SEXP shape, SEXP ker, SEXP kshape)
{
    Detail d;
    Output64 o = outbuf((size_t)XLENGTH(img));
    Output64 e = outbuf((size_t)XLENGTH(img));
    JetImageFilterU64 a;
    int32_t st;
    memset(&a, 0, sizeof a);
    a.image = in(img);
    a.std_dev = in(sd);
    shape2(shape, a.shape);
    a.kernel = in(ker);
    shape2(kshape, a.kernel_shape);
    a.out = o;
    a.out_std_dev = e;
    a.scratch = outbuf(a.shape[1]);
    st = rm_hepspectral_jet_image_filter_u(a, &d);
    return st != 0 ? fail(st, &d) : two(&o, &e);
}

SEXP hs_cp(SEXP mean, SEXP single, SEXP n, SEXP scr)
{
    Detail d;
    Output64 o = outbuf(cnt(n));
    CompoundPoisson64 a = {asReal(mean), in(single), o, outbuf(cnt(scr))};
    int32_t st = rm_hepspectral_compound_poisson(a, &d);
    return st != 0 ? fail(st, &d) : copy(&o);
}

SEXP hs_cp_panjer(SEXP mean, SEXP single, SEXP n)
{
    Detail d;
    Output64 o = outbuf(cnt(n));
    CompoundPoissonPanjer64 a = {asReal(mean), in(single), o};
    int32_t st = rm_hepspectral_compound_poisson_panjer(a, &d);
    return st != 0 ? fail(st, &d) : copy(&o);
}

SEXP hs_cp_u(SEXP mean, SEXP single, SEXP std_mean, SEXP std_single, SEXP n, SEXP scr)
{
    Detail d;
    Output64 o = outbuf(cnt(n));
    Output64 e = outbuf(cnt(n));
    CompoundPoissonU64 a = {asReal(mean), in(single), asReal(std_mean), in(std_single), o, e, outbuf(cnt(scr))};
    int32_t st = rm_hepspectral_compound_poisson_u(a, &d);
    return st != 0 ? fail(st, &d) : two(&o, &e);
}

SEXP hs_wiener(SEXP data, SEXP resp, SEXP noise, SEXP sig)
{
    Detail d;
    size_t n = (size_t)XLENGTH(data);
    Output64 o = outbuf(n);
    WienerDeconvolve64 a = {in(data), in(resp), in(noise), in(sig), o, outbuf(6U * n)};
    int32_t st = rm_hepspectral_wiener_deconvolve(a, &d);
    return st != 0 ? fail(st, &d) : copy(&o);
}

SEXP hs_wiener_u(SEXP data, SEXP resp, SEXP noise, SEXP sig, SEXP sd)
{
    Detail d;
    size_t n = (size_t)XLENGTH(data);
    Output64 o = outbuf(n);
    Output64 e = outbuf(n);
    WienerDeconvolveU64 a = {in(data), in(resp), in(noise), in(sig), in(sd), o, e, outbuf(6U * n)};
    int32_t st = rm_hepspectral_wiener_deconvolve_u(a, &d);
    return st != 0 ? fail(st, &d) : two(&o, &e);
}

SEXP hs_optimal_filter(SEXP pulse, SEXP slope, SEXP cov)
{
    Detail d;
    size_t n = (size_t)XLENGTH(pulse);
    Output64 aw = outbuf(n);
    Output64 tw = outbuf(n);
    Pair64 v = {0.0, 0.0};
    OptimalFilter64 a = {in(pulse), in(slope), in(cov), aw, tw, outbuf(n * n + 2U * n), &v};
    int32_t st = rm_hepspectral_optimal_filter(a, &d);
    SEXP r;
    if (st != 0) {
        return fail(st, &d);
    }
    r = PROTECT(allocVector(VECSXP, 3));
    SET_VECTOR_ELT(r, 0, copy(&aw));
    SET_VECTOR_ELT(r, 1, copy(&tw));
    SET_VECTOR_ELT(r, 2, pair(v));
    UNPROTECT(1);
    return r;
}

SEXP hs_apply_filter(SEXP s, SEXP aw, SEXP tw)
{
    Detail d;
    Pair64 v = {0.0, 0.0};
    ApplyFilter64 a = {in(s), in(aw), in(tw), &v};
    int32_t st = rm_hepspectral_apply_filter(a, &d);
    return st != 0 ? fail(st, &d) : pair(v);
}

SEXP hs_apply_filter_u(SEXP s, SEXP aw, SEXP tw, SEXP sd)
{
    Detail d;
    Quad64 v;
    ApplyFilterU64 a = {in(s), in(aw), in(tw), in(sd), &v};
    int32_t st;
    SEXP r;
    memset(&v, 0, sizeof v);
    st = rm_hepspectral_apply_filter_u(a, &d);
    if (st != 0) {
        return fail(st, &d);
    }
    r = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(r, 0, pair(v.value));
    SET_VECTOR_ELT(r, 1, pair(v.std_dev));
    UNPROTECT(1);
    return r;
}

SEXP hs_beam_tune(SEXP turns)
{
    Detail d;
    double v = 0.0;
    BeamTune64 a = {in(turns), outbuf((size_t)XLENGTH(turns)), &v};
    int32_t st = rm_hepspectral_beam_tune(a, &d);
    return st != 0 ? fail(st, &d) : ScalarReal(v);
}

SEXP hs_beam_tune_u(SEXP turns, SEXP sd)
{
    Detail d;
    Pair64 v = {0.0, 0.0};
    BeamTuneU64 a = {in(turns), in(sd), outbuf((size_t)XLENGTH(turns)), &v};
    int32_t st = rm_hepspectral_beam_tune_u(a, &d);
    return st != 0 ? fail(st, &d) : pair(v);
}

/* Callbacks into R. An R error is caught here, so it never unwinds through the C library. */
typedef struct Callback {
    SEXP fn;
    SEXP rho;
    int failed;
} Callback;

static int eval_number(Callback *cb, double arg, double *re, double *im)
{
    SEXP call;
    SEXP val;
    int bad = 0;
    *re = NAN;
    *im = NAN;
    if (cb->failed) {
        return 0;
    }
    call = PROTECT(lang2(cb->fn, ScalarReal(arg)));
    val = R_tryEvalSilent(call, cb->rho, &bad);
    if (bad) {
        cb->failed = 1;
        UNPROTECT(1);
        return 0;
    }
    PROTECT(val);
    if (XLENGTH(val) != 1 || (TYPEOF(val) != CPLXSXP && TYPEOF(val) != REALSXP && TYPEOF(val) != INTSXP)) {
        cb->failed = 2;
    } else if (TYPEOF(val) == CPLXSXP) {
        *re = COMPLEX(val)[0].r;
        *im = COMPLEX(val)[0].i;
    } else {
        *re = asReal(val);
        *im = 0.0;
    }
    UNPROTECT(2);
    return cb->failed == 0;
}

static Pair64 phi_callback(double t, void *ctx)
{
    Pair64 p = {NAN, NAN};
    double re;
    double im;
    if (eval_number((Callback *)ctx, t, &re, &im)) {
        p.first = re;
        p.second = im;
    }
    return p;
}

static double integrand_callback(double b, void *ctx)
{
    double re;
    double im;
    return eval_number((Callback *)ctx, b, &re, &im) ? re : NAN;
}

static SEXP callback_failure(const Callback *cb)
{
    return fail_text(cb->failed == 1 ? -1 : -2, "callback", cb->failed == 1 ? "the R function raised an error" : "the R function must return one number");
}

static int limits_from(SEXP l, Limits64 *out)
{
    if (XLENGTH(l) != 3) {
        return 0;
    }
    out->tolerance = REAL(l)[0];
    out->t_max = REAL(l)[1];
    out->max_panels = cnt(ScalarReal(REAL(l)[2]));
    return 1;
}

/* which: 0 density, 1 distribution */
SEXP hs_inversion(SEXP which, SEXP fn, SEXP rho, SEXP x, SEXP limits)
{
    Detail d;
    Callback cb = {fn, rho, 0};
    Inverted64 v = {0.0, 0.0};
    Limits64 lim;
    int32_t st;
    if (!limits_from(limits, &lim)) {
        return fail_text(RM_HEPSPECTRAL_LENGTH, "limits", "needs tolerance, t_max and max_panels");
    }
    if (asInteger(which) == 0) {
        DensityAt64 a = {phi_callback, &cb, asReal(x), lim, &v};
        st = rm_hepspectral_density_at(a, &d);
    } else {
        DistributionAt64 a = {phi_callback, &cb, asReal(x), lim, &v};
        st = rm_hepspectral_distribution_at(a, &d);
    }
    if (cb.failed) {
        return callback_failure(&cb);
    }
    if (st != 0) {
        return fail(st, &d);
    }
    return pair((Pair64){v.value, v.error});
}

SEXP hs_transverse(SEXP fn, SEXP rho, SEXP q, SEXP step, SEXP terms)
{
    Detail d;
    Callback cb = {fn, rho, 0};
    Inverted64 v = {0.0, 0.0};
    TransverseMomentum64 a = {integrand_callback, &cb, asReal(q), asReal(step), cnt(terms), &v};
    int32_t st = rm_hepspectral_transverse_momentum(a, &d);
    if (cb.failed) {
        return callback_failure(&cb);
    }
    return st != 0 ? fail(st, &d) : pair((Pair64){v.value, v.error});
}

#define ENTRY(name, n) {#name, (DL_FUNC)&name, n}

/* Event shapes: the C struct holds plain pointers, so the result buffers are R vectors. */
#define EVENT_SHAPE(fname, ufname, ty, uty, cfn, ucfn, nout, nerr) \
    SEXP fname(SEXP mom) \
    { \
        Detail d; \
        SEXP r = PROTECT(allocVector(REALSXP, (nout))); \
        ty a = {tri(mom), REAL(r)}; \
        int32_t st = cfn(a, &d); \
        SEXP res = st != 0 ? fail(st, &d) : r; \
        UNPROTECT(1); \
        return res; \
    } \
    SEXP ufname(SEXP mom, SEXP sd) \
    { \
        Detail d; \
        SEXP r = PROTECT(allocVector(REALSXP, (nout))); \
        SEXP e = PROTECT(allocVector(REALSXP, (nerr))); \
        uty a = {tri(mom), tri(sd), REAL(r), REAL(e)}; \
        int32_t st = ucfn(a, &d); \
        SEXP res; \
        if (st != 0) { \
            res = fail(st, &d); \
        } else { \
            res = PROTECT(allocVector(VECSXP, 2)); \
            SET_VECTOR_ELT(res, 0, r); \
            SET_VECTOR_ELT(res, 1, e); \
            UNPROTECT(1); \
        } \
        UNPROTECT(2); \
        return res; \
    }

EVENT_SHAPE(hs_thrust, hs_thrust_u, ThrustArgs64, ThrustUArgs64, rm_hepspectral_thrust, rm_hepspectral_thrust_u, 12, 1)
EVENT_SHAPE(hs_sphericity, hs_sphericity_u, SphericityArgs64, SphericityUArgs64, rm_hepspectral_sphericity,
            rm_hepspectral_sphericity_u, 5, 2)
EVENT_SHAPE(hs_linear_tensor, hs_linear_tensor_u, LinearTensorArgs64, LinearTensorUArgs64,
            rm_hepspectral_linear_tensor, rm_hepspectral_linear_tensor_u, 5, 2)

SEXP hs_iso_work_len(SEXP n)
{
    Detail d;
    size_t v = 0;
    IsoLen64 a = {cnt(n), &v};
    int32_t st = rm_hepspectral_event_isotropy_work_len(a, &d);
    return length_result(st, &d, v);
}

SEXP hs_isotropy(SEXP mom, SEXP ring, SEXP work_len)
{
    Detail d;
    double v = 0.0;
    size_t n = cnt(work_len);
    double *w = (double *)R_alloc(n > 0U ? n : 1U, sizeof(double));
    Iso64 a = {tri(mom), cnt(ring), w, n, &v};
    int32_t st = rm_hepspectral_event_isotropy(a, &d);
    return st != 0 ? fail(st, &d) : ScalarReal(v);
}

static const R_CallMethodDef calls[] = {
    ENTRY(hs_smear_scratch_len, 3), ENTRY(hs_smear_kernel_scratch_len, 2), ENTRY(hs_cp_scratch_len, 2),
    ENTRY(hs_smear, 4), ENTRY(hs_smear_u, 5), ENTRY(hs_smear_kernel, 3), ENTRY(hs_smear_kernel_u, 4),
    ENTRY(hs_langaus, 4), ENTRY(hs_langaus_mode, 1), ENTRY(hs_fox_wolfram, 2), ENTRY(hs_fox_wolfram_u, 3),
    ENTRY(hs_jet, 4), ENTRY(hs_jet_u, 5), ENTRY(hs_cp, 4), ENTRY(hs_cp_panjer, 3), ENTRY(hs_cp_u, 6),
    ENTRY(hs_wiener, 4), ENTRY(hs_wiener_u, 5), ENTRY(hs_optimal_filter, 3), ENTRY(hs_apply_filter, 3),
    ENTRY(hs_apply_filter_u, 4), ENTRY(hs_beam_tune, 1), ENTRY(hs_beam_tune_u, 2), ENTRY(hs_inversion, 5),
    ENTRY(hs_transverse, 5),
    ENTRY(hs_thrust, 1), ENTRY(hs_thrust_u, 2), ENTRY(hs_sphericity, 1), ENTRY(hs_sphericity_u, 2),
    ENTRY(hs_linear_tensor, 1), ENTRY(hs_linear_tensor_u, 2), ENTRY(hs_iso_work_len, 1), ENTRY(hs_isotropy, 3), {NULL, NULL, 0}};

void R_init_hepspectral(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
