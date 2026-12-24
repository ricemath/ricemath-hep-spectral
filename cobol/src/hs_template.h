/* Template of the COBOL shim. hepspectral_cobol.c includes it twice: once for double (BITS 64)
 * and once for float (BITS 32). The C library takes each argument structure BY VALUE, and COBOL
 * cannot build such a structure. So each shim function takes plain scalars BY VALUE and arrays BY
 * REFERENCE, builds the structure, and calls the C library. The shim owns the staging and scratch
 * buffers of the C library. */
#define CAT_(a, b) a##b
#define XCAT_(a, b) CAT_(a, b)
#define TYP(x) XCAT_(x, BITS)
#define FN(name) XCAT_(XCAT_(hs_, name), SFX)
#define RMF(name) XCAT_(XCAT_(rm_hepspectral_, name), SFX)
#define SYM(x) XCAT_(XCAT_(x, _), BITS)
#define IN(p, n) ((TYP(Input)){(p), (n)})
#define OUT(p, s, n) ((TYP(Output)){(p), (s), (n)})
#define TRI(p, n) ((TYP(Triples)){(const T(*)[3])(const void *)(p), (n)})

typedef int (*SYM(callback))(T *, T *, T *);
static SYM(callback) SYM(active);

static TYP(Pair) SYM(phi_trampoline)(T x, void *context)
{
    T re = 0;
    T im = 0;
    (void)context;
    if (SYM(active) != NULL) {
        (void)SYM(active)(&x, &re, &im);
    }
    return (TYP(Pair)){re, im};
}

static T SYM(f_trampoline)(T x, void *context)
{
    T y = 0;
    T unused = 0;
    (void)context;
    if (SYM(active) != NULL) {
        (void)SYM(active)(&x, &y, &unused);
    }
    return y;
}

int32_t FN(langaus_pdf)(T x, const TYP(Langaus) *p, T *result, Detail *d)
{
    TYP(LangausPdf) a = {x, *p, result};
    return RMF(langaus_pdf)(a, d);
}
int32_t FN(langaus_cdf)(T x, const TYP(Langaus) *p, T *result, Detail *d)
{
    TYP(LangausCdf) a = {x, *p, result};
    return RMF(langaus_cdf)(a, d);
}
int32_t FN(langaus_pdf_u)(T x, const TYP(Langaus) *p, const TYP(Langaus) *sd, TYP(Pair) *result, Detail *d)
{
    TYP(LangausPdfU) a = {x, *p, *sd, result};
    return RMF(langaus_pdf_u)(a, d);
}
int32_t FN(langaus_cdf_u)(T x, const TYP(Langaus) *p, const TYP(Langaus) *sd, TYP(Pair) *result, Detail *d)
{
    TYP(LangausCdfU) a = {x, *p, *sd, result};
    return RMF(langaus_cdf_u)(a, d);
}
int32_t FN(langaus_mode)(const TYP(Langaus) *p, T *result, Detail *d)
{
    TYP(LangausMode) a = {*p, result};
    return RMF(langaus_mode)(a, d);
}

int32_t FN(fox_wolfram)(const T *momenta, size_t nvec, size_t moments, T *out, Detail *d)
{
    struct pool P = {{NULL}, 0};
    T *stg = (T *)pool_get(&P, moments, sizeof(T));
    TYP(FoxWolfram) a = {TRI(momenta, nvec), OUT(out, stg, moments)};
    int32_t st = stg == NULL ? out_of_memory(d) : RMF(fox_wolfram)(a, d);
    return pool_done(&P, st);
}
int32_t FN(fox_wolfram_u)(const T *momenta, size_t nvec, const T *sd, size_t nsd, size_t moments, T *out, T *out_sd, Detail *d)
{
    struct pool P = {{NULL}, 0};
    T *s1 = (T *)pool_get(&P, moments, sizeof(T));
    T *s2 = (T *)pool_get(&P, moments, sizeof(T));
    TYP(FoxWolframU) a = {TRI(momenta, nvec), TRI(sd, nsd), OUT(out, s1, moments), OUT(out_sd, s2, moments)};
    int32_t st = (s1 == NULL || s2 == NULL) ? out_of_memory(d) : RMF(fox_wolfram_u)(a, d);
    return pool_done(&P, st);
}

/* Event shapes. The result buffers are plain pointers in the C library, so there is no staging. */
int32_t FN(thrust)(const T *momenta, size_t nvec, T *out, Detail *d)
{
    TYP(ThrustArgs) a = {TRI(momenta, nvec), out};
    return RMF(thrust)(a, d);
}
int32_t FN(thrust_u)(const T *momenta, size_t nvec, const T *sd, size_t nsd, T *out, T *out_sd, Detail *d)
{
    TYP(ThrustUArgs) a = {TRI(momenta, nvec), TRI(sd, nsd), out, out_sd};
    return RMF(thrust_u)(a, d);
}
int32_t FN(sphericity)(const T *momenta, size_t nvec, T *out, Detail *d)
{
    TYP(SphericityArgs) a = {TRI(momenta, nvec), out};
    return RMF(sphericity)(a, d);
}
int32_t FN(sphericity_u)(const T *momenta, size_t nvec, const T *sd, size_t nsd, T *out, T *out_sd, Detail *d)
{
    TYP(SphericityUArgs) a = {TRI(momenta, nvec), TRI(sd, nsd), out, out_sd};
    return RMF(sphericity_u)(a, d);
}
int32_t FN(linear_tensor)(const T *momenta, size_t nvec, T *out, Detail *d)
{
    TYP(LinearTensorArgs) a = {TRI(momenta, nvec), out};
    return RMF(linear_tensor)(a, d);
}
int32_t FN(linear_tensor_u)(const T *momenta, size_t nvec, const T *sd, size_t nsd, T *out, T *out_sd, Detail *d)
{
    TYP(LinearTensorUArgs) a = {TRI(momenta, nvec), TRI(sd, nsd), out, out_sd};
    return RMF(linear_tensor_u)(a, d);
}
int32_t FN(event_isotropy_work_len)(size_t particles, size_t *result, Detail *d)
{
    TYP(IsoLen) a = {particles, result};
    return RMF(event_isotropy_work_len)(a, d);
}
int32_t FN(event_isotropy)(const T *momenta, size_t nvec, size_t ring_points, T *out, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t n = nvec <= SIZE_MAX / 2 ? 2 * nvec : 0;
    T *work = (T *)pool_get(&P, n, sizeof(T));
    TYP(Iso) a = {TRI(momenta, nvec), ring_points, work, n, out};
    int32_t st = work == NULL ? out_of_memory(d) : RMF(event_isotropy)(a, d);
    return pool_done(&P, st);
}

int32_t FN(jet_image_filter)(const T *image, size_t rows, size_t cols, const T *kernel, size_t krows, size_t kcols, T *out, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t n = rows * cols;
    T *s1 = (T *)pool_get(&P, n, sizeof(T));
    T *sc = (T *)pool_get(&P, cols, sizeof(T));
    T *s2 = (T *)pool_get(&P, cols, sizeof(T));
    TYP(JetImageFilter) a = {IN(image, n), {rows, cols}, IN(kernel, krows * kcols), {krows, kcols},
                             OUT(out, s1, n), OUT(sc, s2, cols)};
    int32_t st = (s1 == NULL || sc == NULL || s2 == NULL) ? out_of_memory(d) : RMF(jet_image_filter)(a, d);
    return pool_done(&P, st);
}
int32_t FN(jet_image_filter_u)(const T *image, size_t rows, size_t cols, const T *sd, size_t nsd, const T *kernel,
                               size_t krows, size_t kcols, T *out, T *out_sd, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t n = rows * cols;
    T *s1 = (T *)pool_get(&P, n, sizeof(T));
    T *s2 = (T *)pool_get(&P, n, sizeof(T));
    T *sc = (T *)pool_get(&P, cols, sizeof(T));
    T *s3 = (T *)pool_get(&P, cols, sizeof(T));
    TYP(JetImageFilterU) a = {IN(image, n), IN(sd, nsd), {rows, cols}, IN(kernel, krows * kcols), {krows, kcols},
                              OUT(out, s1, n), OUT(out_sd, s2, n), OUT(sc, s3, cols)};
    int32_t st = (s1 == NULL || s2 == NULL || sc == NULL || s3 == NULL) ? out_of_memory(d) : RMF(jet_image_filter_u)(a, d);
    return pool_done(&P, st);
}

/* phi: a COBOL program with three BY REFERENCE arguments: t (input), real part and imaginary part (outputs). */
int32_t FN(density_at)(SYM(callback) phi, T x, const TYP(Limits) *limits, TYP(Inverted) *result, Detail *d)
{
    TYP(DensityAt) a = {SYM(phi_trampoline), NULL, x, *limits, result};
    SYM(callback) saved = SYM(active);
    int32_t st;
    if (phi == NULL) {
        a.phi = NULL;
    }
    SYM(active) = phi;
    st = RMF(density_at)(a, d);
    SYM(active) = saved;
    return st;
}
int32_t FN(distribution_at)(SYM(callback) phi, T x, const TYP(Limits) *limits, TYP(Inverted) *result, Detail *d)
{
    TYP(DistributionAt) a = {SYM(phi_trampoline), NULL, x, *limits, result};
    SYM(callback) saved = SYM(active);
    int32_t st;
    if (phi == NULL) {
        a.phi = NULL;
    }
    SYM(active) = phi;
    st = RMF(distribution_at)(a, d);
    SYM(active) = saved;
    return st;
}
/* f: a COBOL program with three BY REFERENCE arguments: b (input), the integrand value (output) and a spare. */
int32_t FN(transverse_momentum)(SYM(callback) f, T q, T step, size_t terms, TYP(Inverted) *result, Detail *d)
{
    TYP(TransverseMomentum) a = {SYM(f_trampoline), NULL, q, step, terms, result};
    SYM(callback) saved = SYM(active);
    int32_t st;
    if (f == NULL) {
        a.f = NULL;
    }
    SYM(active) = f;
    st = RMF(transverse_momentum)(a, d);
    SYM(active) = saved;
    return st;
}

int32_t FN(compound_poisson_scratch_len)(size_t n, size_t single_len, size_t *result, Detail *d)
{
    TYP(CompoundPoissonScratchLen) a = {n, single_len, result};
    return RMF(compound_poisson_scratch_len)(a, d);
}
int32_t FN(compound_poisson)(T mean, const T *single, size_t nsingle, size_t n, T *out, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t sl = 0;
    TYP(CompoundPoissonScratchLen) la = {n, nsingle, &sl};
    int32_t st = RMF(compound_poisson_scratch_len)(la, d);
    if (st == 0) {
        T *s1 = (T *)pool_get(&P, n, sizeof(T));
        T *sc = (T *)pool_get(&P, sl, sizeof(T));
        T *s2 = (T *)pool_get(&P, sl, sizeof(T));
        TYP(CompoundPoisson) a = {mean, IN(single, nsingle), OUT(out, s1, n), OUT(sc, s2, sl)};
        st = (s1 == NULL || sc == NULL || s2 == NULL) ? out_of_memory(d) : RMF(compound_poisson)(a, d);
    }
    return pool_done(&P, st);
}
int32_t FN(compound_poisson_panjer)(T mean, const T *single, size_t nsingle, size_t n, T *out, Detail *d)
{
    struct pool P = {{NULL}, 0};
    T *s1 = (T *)pool_get(&P, n, sizeof(T));
    TYP(CompoundPoissonPanjer) a = {mean, IN(single, nsingle), OUT(out, s1, n)};
    int32_t st = s1 == NULL ? out_of_memory(d) : RMF(compound_poisson_panjer)(a, d);
    return pool_done(&P, st);
}
int32_t FN(compound_poisson_u)(T mean, const T *single, size_t nsingle, T std_mean, const T *std_single, size_t nstd,
                               size_t n, T *out, T *out_sd, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t sl = 0;
    TYP(CompoundPoissonScratchLen) la = {n, nsingle, &sl};
    int32_t st = RMF(compound_poisson_scratch_len)(la, d);
    if (st == 0) {
        T *s1 = (T *)pool_get(&P, n, sizeof(T));
        T *s2 = (T *)pool_get(&P, n, sizeof(T));
        T *sc = (T *)pool_get(&P, sl, sizeof(T));
        T *s3 = (T *)pool_get(&P, sl, sizeof(T));
        TYP(CompoundPoissonU) a = {mean, IN(single, nsingle), std_mean, IN(std_single, nstd),
                                   OUT(out, s1, n), OUT(out_sd, s2, n), OUT(sc, s3, sl)};
        st = (s1 == NULL || s2 == NULL || sc == NULL || s3 == NULL) ? out_of_memory(d) : RMF(compound_poisson_u)(a, d);
    }
    return pool_done(&P, st);
}

/* variances: a pair, amplitude variance then time variance. aw and tw have n elements, as pulse has. */
int32_t FN(optimal_filter)(const T *pulse, size_t n, const T *slope, size_t nslope, const T *cov, size_t ncov,
                           T *aw, T *tw, TYP(Pair) *variances, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t wn = n * n + 2 * n;
    T *s1 = (T *)pool_get(&P, n, sizeof(T));
    T *s2 = (T *)pool_get(&P, n, sizeof(T));
    T *w = (T *)pool_get(&P, wn, sizeof(T));
    T *s3 = (T *)pool_get(&P, wn, sizeof(T));
    TYP(OptimalFilter) a = {IN(pulse, n), IN(slope, nslope), IN(cov, ncov), OUT(aw, s1, n), OUT(tw, s2, n),
                            OUT(w, s3, wn), variances};
    int32_t st = (s1 == NULL || s2 == NULL || w == NULL || s3 == NULL) ? out_of_memory(d) : RMF(optimal_filter)(a, d);
    return pool_done(&P, st);
}
int32_t FN(apply_filter)(const T *samples, size_t ns, const T *aw, size_t naw, const T *tw, size_t ntw, TYP(Pair) *result, Detail *d)
{
    TYP(ApplyFilter) a = {IN(samples, ns), IN(aw, naw), IN(tw, ntw), result};
    return RMF(apply_filter)(a, d);
}
int32_t FN(apply_filter_u)(const T *samples, size_t ns, const T *aw, size_t naw, const T *tw, size_t ntw,
                           const T *sd, size_t nsd, TYP(Quad) *result, Detail *d)
{
    TYP(ApplyFilterU) a = {IN(samples, ns), IN(aw, naw), IN(tw, ntw), IN(sd, nsd), result};
    return RMF(apply_filter_u)(a, d);
}

int32_t FN(smear_scratch_len)(size_t n, T step, T resolution, size_t *result, Detail *d)
{
    TYP(SmearScratchLen) a = {n, step, resolution, result};
    return RMF(smear_scratch_len)(a, d);
}
int32_t FN(smear_kernel_scratch_len)(size_t n, size_t kernel_len, size_t *result, Detail *d)
{
    TYP(SmearKernelScratchLen) a = {n, kernel_len, result};
    return RMF(smear_kernel_scratch_len)(a, d);
}
int32_t FN(smear)(const T *density, size_t n, T step, T resolution, T *out, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t sl = 0;
    TYP(SmearScratchLen) la = {n, step, resolution, &sl};
    int32_t st = RMF(smear_scratch_len)(la, d);
    if (st == 0) {
        T *s1 = (T *)pool_get(&P, n, sizeof(T));
        T *sc = (T *)pool_get(&P, sl, sizeof(T));
        T *s2 = (T *)pool_get(&P, sl, sizeof(T));
        TYP(Smear) a = {IN(density, n), step, resolution, OUT(out, s1, n), OUT(sc, s2, sl)};
        st = (s1 == NULL || sc == NULL || s2 == NULL) ? out_of_memory(d) : RMF(smear)(a, d);
    }
    return pool_done(&P, st);
}
int32_t FN(smear_u)(const T *density, size_t n, const T *sd, size_t nsd, T step, T resolution, T *out, T *out_sd, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t sl = 0;
    TYP(SmearScratchLen) la = {n, step, resolution, &sl};
    int32_t st = RMF(smear_scratch_len)(la, d);
    if (st == 0) {
        T *s1 = (T *)pool_get(&P, n, sizeof(T));
        T *s2 = (T *)pool_get(&P, n, sizeof(T));
        T *sc = (T *)pool_get(&P, sl, sizeof(T));
        T *s3 = (T *)pool_get(&P, sl, sizeof(T));
        TYP(SmearU) a = {IN(density, n), IN(sd, nsd), step, resolution, OUT(out, s1, n), OUT(out_sd, s2, n), OUT(sc, s3, sl)};
        st = (s1 == NULL || s2 == NULL || sc == NULL || s3 == NULL) ? out_of_memory(d) : RMF(smear_u)(a, d);
    }
    return pool_done(&P, st);
}
int32_t FN(smear_kernel)(const T *density, size_t n, const T *kernel, size_t nk, T *out, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t sl = 0;
    TYP(SmearKernelScratchLen) la = {n, nk, &sl};
    int32_t st = RMF(smear_kernel_scratch_len)(la, d);
    if (st == 0) {
        T *s1 = (T *)pool_get(&P, n, sizeof(T));
        T *sc = (T *)pool_get(&P, sl, sizeof(T));
        T *s2 = (T *)pool_get(&P, sl, sizeof(T));
        TYP(SmearKernel) a = {IN(density, n), IN(kernel, nk), OUT(out, s1, n), OUT(sc, s2, sl)};
        st = (s1 == NULL || sc == NULL || s2 == NULL) ? out_of_memory(d) : RMF(smear_kernel)(a, d);
    }
    return pool_done(&P, st);
}
int32_t FN(smear_kernel_u)(const T *density, size_t n, const T *sd, size_t nsd, const T *kernel, size_t nk,
                           T *out, T *out_sd, Detail *d)
{
    struct pool P = {{NULL}, 0};
    size_t sl = 0;
    TYP(SmearKernelScratchLen) la = {n, nk, &sl};
    int32_t st = RMF(smear_kernel_scratch_len)(la, d);
    if (st == 0) {
        T *s1 = (T *)pool_get(&P, n, sizeof(T));
        T *s2 = (T *)pool_get(&P, n, sizeof(T));
        T *sc = (T *)pool_get(&P, sl, sizeof(T));
        T *s3 = (T *)pool_get(&P, sl, sizeof(T));
        TYP(SmearKernelU) a = {IN(density, n), IN(sd, nsd), IN(kernel, nk), OUT(out, s1, n), OUT(out_sd, s2, n), OUT(sc, s3, sl)};
        st = (s1 == NULL || s2 == NULL || sc == NULL || s3 == NULL) ? out_of_memory(d) : RMF(smear_kernel_u)(a, d);
    }
    return pool_done(&P, st);
}

int32_t FN(beam_tune)(const T *turns, size_t n, T *result, Detail *d)
{
    struct pool P = {{NULL}, 0};
    T *w = (T *)pool_get(&P, n, sizeof(T));
    T *s1 = (T *)pool_get(&P, n, sizeof(T));
    TYP(BeamTune) a = {IN(turns, n), OUT(w, s1, n), result};
    int32_t st = (w == NULL || s1 == NULL) ? out_of_memory(d) : RMF(beam_tune)(a, d);
    return pool_done(&P, st);
}
int32_t FN(beam_tune_u)(const T *turns, size_t n, const T *sd, size_t nsd, TYP(Pair) *result, Detail *d)
{
    struct pool P = {{NULL}, 0};
    T *w = (T *)pool_get(&P, n, sizeof(T));
    T *s1 = (T *)pool_get(&P, n, sizeof(T));
    TYP(BeamTuneU) a = {IN(turns, n), IN(sd, nsd), OUT(w, s1, n), result};
    int32_t st = (w == NULL || s1 == NULL) ? out_of_memory(d) : RMF(beam_tune_u)(a, d);
    return pool_done(&P, st);
}

int32_t FN(wiener_deconvolve)(const T *data, size_t n, const T *resp, size_t nresp, const T *noise, size_t nnoise,
                              const T *signal, size_t nsignal, T *out, Detail *d)
{
    struct pool P = {{NULL}, 0};
    T *s1 = (T *)pool_get(&P, n, sizeof(T));
    T *sc = (T *)pool_get(&P, 6 * n, sizeof(T));
    T *s2 = (T *)pool_get(&P, 6 * n, sizeof(T));
    TYP(WienerDeconvolve) a = {IN(data, n), IN(resp, nresp), IN(noise, nnoise), IN(signal, nsignal),
                               OUT(out, s1, n), OUT(sc, s2, 6 * n)};
    int32_t st = (s1 == NULL || sc == NULL || s2 == NULL) ? out_of_memory(d) : RMF(wiener_deconvolve)(a, d);
    return pool_done(&P, st);
}
int32_t FN(wiener_deconvolve_u)(const T *data, size_t n, const T *resp, size_t nresp, const T *noise, size_t nnoise,
                                const T *signal, size_t nsignal, const T *sd, size_t nsd, T *out, T *out_sd, Detail *d)
{
    struct pool P = {{NULL}, 0};
    T *s1 = (T *)pool_get(&P, n, sizeof(T));
    T *s2 = (T *)pool_get(&P, n, sizeof(T));
    T *sc = (T *)pool_get(&P, 6 * n, sizeof(T));
    T *s3 = (T *)pool_get(&P, 6 * n, sizeof(T));
    TYP(WienerDeconvolveU) a = {IN(data, n), IN(resp, nresp), IN(noise, nnoise), IN(signal, nsignal), IN(sd, nsd),
                                OUT(out, s1, n), OUT(out_sd, s2, n), OUT(sc, s3, 6 * n)};
    int32_t st = (s1 == NULL || s2 == NULL || sc == NULL || s3 == NULL) ? out_of_memory(d) : RMF(wiener_deconvolve_u)(a, d);
    return pool_done(&P, st);
}
