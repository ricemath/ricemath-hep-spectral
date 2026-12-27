/* C99 ABI coverage and thread checks. */
#include "ricemath_hep_spectral.h"
#include <assert.h>
#include <stddef.h>
#ifdef _WIN32
#include <windows.h>
#else
#include <pthread.h>
#endif

static void *thread_check(void *context)
{
    const double samples[] = {2.0, -0.5};
    const double amplitude[] = {1.0, 0.0};
    const double time[] = {0.0, -1.0};
    Pair64 result = {0.0, 0.0};
    Detail detail = {0};
    const ApplyFilter64 args = {{samples, 2}, {amplitude, 2}, {time, 2}, &result};
    size_t i;
    (void)context;
    for (i = 0; i < 100; ++i) {
        assert(rm_hepspectral_apply_filter(args, &detail) == RM_HEPSPECTRAL_OK);
        assert(result.first == 2.0 && result.second == 0.5);
        assert(detail.kind == 0);
    }
    return NULL;
}

static void check_exports_0(void)
{
    { const LangausPdf64 args = {0}; assert(rm_hepspectral_langaus_pdf(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const LangausCdf64 args = {0}; assert(rm_hepspectral_langaus_cdf(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const LangausPdfU64 args = {0}; assert(rm_hepspectral_langaus_pdf_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const LangausCdfU64 args = {0}; assert(rm_hepspectral_langaus_cdf_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const LangausMode64 args = {0}; assert(rm_hepspectral_langaus_mode(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const FoxWolfram64 args = {0}; assert(rm_hepspectral_fox_wolfram(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const JetImageFilter64 args = {0}; assert(rm_hepspectral_jet_image_filter(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const JetImageFilterU64 args = {0}; assert(rm_hepspectral_jet_image_filter_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const FoxWolframU64 args = {0}; assert(rm_hepspectral_fox_wolfram_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const DensityAt64 args = {0}; assert(rm_hepspectral_density_at(args, NULL) != RM_HEPSPECTRAL_OK); }
}

static void check_exports_1(void)
{
    { const DistributionAt64 args = {0}; assert(rm_hepspectral_distribution_at(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const CompoundPoissonScratchLen64 args = {0}; assert(rm_hepspectral_compound_poisson_scratch_len(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const CompoundPoisson64 args = {0}; assert(rm_hepspectral_compound_poisson(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const CompoundPoissonPanjer64 args = {0}; assert(rm_hepspectral_compound_poisson_panjer(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const CompoundPoissonU64 args = {0}; assert(rm_hepspectral_compound_poisson_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const OptimalFilter64 args = {0}; assert(rm_hepspectral_optimal_filter(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const ApplyFilter64 args = {0}; assert(rm_hepspectral_apply_filter(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const ApplyFilterU64 args = {0}; assert(rm_hepspectral_apply_filter_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearScratchLen64 args = {0}; assert(rm_hepspectral_smear_scratch_len(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearKernelScratchLen64 args = {0}; assert(rm_hepspectral_smear_kernel_scratch_len(args, NULL) != RM_HEPSPECTRAL_OK); }
}

static void check_exports_2(void)
{
    { const Smear64 args = {0}; assert(rm_hepspectral_smear(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearKernel64 args = {0}; assert(rm_hepspectral_smear_kernel(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearU64 args = {0}; assert(rm_hepspectral_smear_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearKernelU64 args = {0}; assert(rm_hepspectral_smear_kernel_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const TransverseMomentum64 args = {0}; assert(rm_hepspectral_transverse_momentum(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const BeamTune64 args = {0}; assert(rm_hepspectral_beam_tune(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const BeamTuneU64 args = {0}; assert(rm_hepspectral_beam_tune_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const WienerDeconvolve64 args = {0}; assert(rm_hepspectral_wiener_deconvolve(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const WienerDeconvolveU64 args = {0}; assert(rm_hepspectral_wiener_deconvolve_u(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const LangausPdf32 args = {0}; assert(rm_hepspectral_langaus_pdf_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
}

static void check_exports_3(void)
{
    { const LangausCdf32 args = {0}; assert(rm_hepspectral_langaus_cdf_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const LangausPdfU32 args = {0}; assert(rm_hepspectral_langaus_pdf_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const LangausCdfU32 args = {0}; assert(rm_hepspectral_langaus_cdf_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const LangausMode32 args = {0}; assert(rm_hepspectral_langaus_mode_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const FoxWolfram32 args = {0}; assert(rm_hepspectral_fox_wolfram_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const JetImageFilter32 args = {0}; assert(rm_hepspectral_jet_image_filter_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const JetImageFilterU32 args = {0}; assert(rm_hepspectral_jet_image_filter_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const FoxWolframU32 args = {0}; assert(rm_hepspectral_fox_wolfram_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const DensityAt32 args = {0}; assert(rm_hepspectral_density_at_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const DistributionAt32 args = {0}; assert(rm_hepspectral_distribution_at_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
}

static void check_exports_4(void)
{
    { const CompoundPoissonScratchLen32 args = {0}; assert(rm_hepspectral_compound_poisson_scratch_len_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const CompoundPoisson32 args = {0}; assert(rm_hepspectral_compound_poisson_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const CompoundPoissonPanjer32 args = {0}; assert(rm_hepspectral_compound_poisson_panjer_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const CompoundPoissonU32 args = {0}; assert(rm_hepspectral_compound_poisson_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const OptimalFilter32 args = {0}; assert(rm_hepspectral_optimal_filter_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const ApplyFilter32 args = {0}; assert(rm_hepspectral_apply_filter_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const ApplyFilterU32 args = {0}; assert(rm_hepspectral_apply_filter_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearScratchLen32 args = {0}; assert(rm_hepspectral_smear_scratch_len_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearKernelScratchLen32 args = {0}; assert(rm_hepspectral_smear_kernel_scratch_len_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const Smear32 args = {0}; assert(rm_hepspectral_smear_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
}

static void check_exports_5(void)
{
    { const SmearKernel32 args = {0}; assert(rm_hepspectral_smear_kernel_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearU32 args = {0}; assert(rm_hepspectral_smear_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const SmearKernelU32 args = {0}; assert(rm_hepspectral_smear_kernel_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const TransverseMomentum32 args = {0}; assert(rm_hepspectral_transverse_momentum_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const BeamTune32 args = {0}; assert(rm_hepspectral_beam_tune_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const BeamTuneU32 args = {0}; assert(rm_hepspectral_beam_tune_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const WienerDeconvolve32 args = {0}; assert(rm_hepspectral_wiener_deconvolve_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
    { const WienerDeconvolveU32 args = {0}; assert(rm_hepspectral_wiener_deconvolve_u_f32(args, NULL) != RM_HEPSPECTRAL_OK); }
}

#ifdef _WIN32
typedef HANDLE smoke_thread;

static DWORD WINAPI thread_entry(LPVOID context)
{
    thread_check(context);
    return 0;
}

static int start_thread(smoke_thread *thread)
{
    *thread = CreateThread(NULL, 0, thread_entry, NULL, 0, NULL);
    return *thread != NULL;
}

static int join_thread(smoke_thread thread)
{
    return WaitForSingleObject(thread, INFINITE) == WAIT_OBJECT_0 && CloseHandle(thread);
}
#else
typedef pthread_t smoke_thread;

static int start_thread(smoke_thread *thread)
{
    return pthread_create(thread, NULL, thread_check, NULL) == 0;
}

static int join_thread(smoke_thread thread)
{
    return pthread_join(thread, NULL) == 0;
}
#endif

static void check_isotropy_work_len(void)
{
    const size_t counts[] = {0, 1, SIZE_MAX / 2, SIZE_MAX / 2 + 1, SIZE_MAX};
    const size_t lengths[] = {0, 2, SIZE_MAX - 1, SIZE_MAX, SIZE_MAX};
    size_t i;
    for (i = 0; i < sizeof(counts) / sizeof(counts[0]); ++i) {
        size_t result = 0;
        Detail detail = {0};
        const IsoLen64 args64 = {counts[i], &result};
        const IsoLen32 args32 = {counts[i], &result};
        assert(rm_hepspectral_event_isotropy_work_len(args64, &detail) == RM_HEPSPECTRAL_OK);
        assert(result == lengths[i]);
        result = 0;
        assert(rm_hepspectral_event_isotropy_work_len_f32(args32, &detail) == RM_HEPSPECTRAL_OK);
        assert(result == lengths[i]);
    }
}

int main(void)
{
    smoke_thread threads[4];
    size_t i;
    check_isotropy_work_len();
    check_exports_0();
    check_exports_1();
    check_exports_2();
    check_exports_3();
    check_exports_4();
    check_exports_5();
    for (i = 0; i < 4; ++i) {
        const int started = start_thread(&threads[i]);
        assert(started);
        (void)started;
    }
    for (i = 0; i < 4; ++i) {
        const int joined = join_thread(threads[i]);
        assert(joined);
        (void)joined;
    }
    return 0;
}
