/* MEX gateway of the ricemath.hepspectral MATLAB/Octave functions. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_hepspectral_mex_table.h"

#define RM_IS_SCALAR_COUNT(p) (mxGetNumberOfElements(p) == 1U)
#define RM_MAX_SAFE_INT 9007199254740992.0

static const char *const rm_status_names[] = {
    "ok", "invalid", "length", "overflow", "null", "internal"};

static const rm_entry *rm_find(const char *name)
{
    for (size_t i = 0; i < (size_t)RM_TABLE_LEN; i++) {
        if (strcmp(rm_table[i].name, name) == 0) {
            return &rm_table[i];
        }
    }
    return NULL;
}

static void rm_fail(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:hepspectral:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static void rm_status_error(int32_t status, const Detail *detail)
{
    char text[300];
    const char *kind = "internal";
    if (status > 0 && status <= RM_HEPSPECTRAL_INTERNAL) {
        kind = rm_status_names[status];
    }
    (void)snprintf(text, sizeof text, "%.64s: %.192s", (const char *)detail->name,
                   (const char *)detail->reason);
    rm_fail(kind, text);
}

static int rm_same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

/* Index of the argument that gives the output shape; checks all arguments. */
static size_t rm_shape_arg(const rm_entry *entry, const mxArray *const *args)
{
    size_t shape = 0;
    int found = 0;
    for (size_t k = 0; k < (size_t)entry->nin; k++) {
        if (!mxIsDouble(args[k]) || mxIsComplex(args[k]) || mxIsSparse(args[k])) {
            rm_fail("invalid", "arguments must be real full numeric arrays");
        }
        if (RM_IS_SCALAR_COUNT(args[k])) {
            continue;
        }
        if (found && !rm_same_dims(args[shape], args[k])) {
            rm_fail("length", "array arguments must have the same size");
        }
        shape = k;
        found = 1;
    }
    return found ? shape : 0U;
}

static void rm_check_counts(const rm_entry *entry, const mxArray *const *args)
{
    for (size_t k = 0; k < (size_t)entry->nin; k++) {
        if (entry->kinds[k] != 's') {
            continue;
        }
        const double *p = mxGetPr(args[k]);
        const size_t count = mxGetNumberOfElements(args[k]);
        for (size_t i = 0; i < count; i++) {
            if (!(p[i] >= 0.0 && p[i] <= RM_MAX_SAFE_INT && floor(p[i]) == p[i])) {
                rm_fail("invalid", "count arguments must be integers from 0 to 2^53");
            }
        }
    }
}

static mxArray *rm_make_output(const rm_entry *entry, const mxArray *shape)
{
    return mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                entry->single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
}

static void rm_store(const rm_entry *entry, mxArray *array, size_t i, double value)
{
    if (entry->single) {
        float *data = (float *)mxGetData(array);
        data[i] = (float)value;
    } else {
        double *data = mxGetPr(array);
        data[i] = value;
    }
}

static void rm_run(const rm_entry *entry, const mxArray *const *args, int nlhs, mxArray **plhs)
{
    const mxArray *shape = args[rm_shape_arg(entry, args)];
    const size_t n = mxGetNumberOfElements(shape);
    mxArray *outs[RM_MAX_OUT] = {NULL, NULL};
    if (nlhs > 1) {
        rm_fail("invalid", "at most one output is available");
        return;
    }
    const size_t nout = (size_t)entry->nout;
    if (nout > (size_t)RM_MAX_OUT || (size_t)entry->nin > (size_t)RM_MAX_ARGS) {
        rm_fail("internal", "the gateway table is inconsistent");
        return;
    }
    rm_check_counts(entry, args);
    for (size_t j = 0; j < nout; j++) {
        outs[j] = rm_make_output(entry, shape);
    }
    for (size_t i = 0; i < n; i++) {
        double in[RM_MAX_ARGS];
        double out[RM_MAX_OUT] = {0.0, 0.0};
        Detail detail;
        (void)memset(&detail, 0, sizeof detail);
        for (size_t k = 0; k < (size_t)entry->nin; k++) {
            in[k] = mxGetPr(args[k])[RM_IS_SCALAR_COUNT(args[k]) ? 0U : i];
        }
        const int32_t status = entry->call(in, out, &detail);
        if (status != RM_HEPSPECTRAL_OK) {
            rm_status_error(status, &detail);
        }
        for (size_t j = 0; j < nout; j++) {
            rm_store(entry, outs[j], i, out[j]);
        }
    }
    if (entry->fields == NULL) {
        plhs[0] = outs[0];
    } else {
        plhs[0] = mxCreateStructMatrix(1, 1, entry->nout, entry->fields);
        for (int j = 0; j < entry->nout; j++) {
            mxSetField(plhs[0], 0, entry->fields[j], outs[j]);
        }
    }
}

/* ---- Functions with slice, buffer or callback arguments ---- */

#define RV_MAX_LEN 16777216U /* longest slice or buffer: 2^24 elements */

typedef struct rv_state {
    mxArray *handle;
    int failed;
} rv_state;

static const rv_entry *rv_find(const char *name)
{
    for (size_t i = 0; i < (size_t)RV_TABLE_LEN; i++) {
        if (strcmp(rv_table[i].name, name) == 0) {
            return &rv_table[i];
        }
    }
    return NULL;
}

/* Call the guarded handle. The guard catches every error of the user function, so no error
   leaves the library through a long jump. A bad result sets the failed flag. */
static void rv_eval(void *context, double x, double *re, double *im)
{
    rv_state *st = (rv_state *)context;
    mxArray *in[2] = {NULL, NULL};
    mxArray *out = NULL;
    *re = (double)NAN;
    *im = (double)NAN;
    if (st == NULL || st->failed != 0) {
        return;
    }
    in[0] = st->handle;
    in[1] = mxCreateDoubleScalar(x);
    const int bad = mexCallMATLAB(1, &out, 2, in, "feval");
    mxDestroyArray(in[1]);
    if (bad != 0 || out == NULL) {
        st->failed = 1;
        return;
    }
    const size_t count = mxGetNumberOfElements(out);
    if (!mxIsDouble(out) || mxIsComplex(out) || count < 1U || count > 2U) {
        st->failed = 1;
    } else {
        const double *p = mxGetPr(out);
        *re = p[0];
        *im = count == 2U ? p[1] : 0.0;
    }
    mxDestroyArray(out);
}

Pair64 rm_cb_phi64(double x, void *context)
{
    Pair64 r = {(double)NAN, (double)NAN};
    rv_eval(context, x, &r.first, &r.second);
    return r;
}

Pair32 rm_cb_phi32(float x, void *context)
{
    double re = 0.0;
    double im = 0.0;
    rv_eval(context, (double)x, &re, &im);
    const Pair32 r = {(float)re, (float)im};
    return r;
}

double rm_cb_real64(double x, void *context)
{
    double re = 0.0;
    double im = 0.0;
    rv_eval(context, x, &re, &im);
    return re;
}

float rm_cb_real32(float x, void *context)
{
    return (float)rm_cb_real64((double)x, context);
}

static void rv_check_real(const mxArray *a)
{
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a)) {
        rm_fail("invalid", "arguments must be real full numeric arrays");
    }
}

/* Give the data of one slice argument; a single call converts it to float. */
static const void *rv_slice(const rv_entry *e, const mxArray *a, size_t n)
{
    if (n > (size_t)RV_MAX_LEN) {
        rm_fail("length", "a vector has too many elements");
    }
    const double *p = mxGetPr(a);
    if (!e->single) {
        return p;
    }
    float *copy = (float *)mxCalloc(n + 1U, sizeof(float));
    for (size_t i = 0; i < n; i++) {
        copy[i] = (float)p[i];
    }
    return copy;
}

static void rv_inputs(const rv_entry *e, const mxArray *const *args, rv_ctx *c, rv_state *st)
{
    size_t isc = 0;
    size_t isl = 0;
    for (size_t k = 0; e->args[k] != '\0'; k++) {
        const char kind = e->args[k];
        if (kind == 'f') {
            if (!mxIsClass(args[k], "function_handle")) {
                rm_fail("invalid", "the first argument must be a function handle");
            }
            st->handle = mxDuplicateArray(args[k]);
            continue;
        }
        rv_check_real(args[k]);
        const size_t n = mxGetNumberOfElements(args[k]);
        if (kind == 'v' || kind == 't') {
            if (kind == 't' && n % 3U != 0U) {
                rm_fail("length", "a triples vector needs 3 numbers for each item");
            }
            c->sl[isl] = rv_slice(e, args[k], n);
            c->sn[isl] = n;
            isl++;
            continue;
        }
        if (n != 1U) {
            rm_fail("invalid", "a scalar argument must have one element");
        }
        c->sc[isc] = mxGetScalar(args[k]);
        if (kind == 's' && !(c->sc[isc] >= 0.0 && c->sc[isc] <= RM_MAX_SAFE_INT &&
                             floor(c->sc[isc]) == c->sc[isc])) {
            rm_fail("invalid", "count arguments must be integers from 0 to 2^53");
        }
        isc++;
    }
}

static mxArray *rv_number(const rv_entry *e, double v)
{
    mxArray *a = mxCreateNumericMatrix(1, 1, e->single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (e->single) {
        float *data = (float *)mxGetData(a);
        data[0] = (float)v;
    } else {
        mxGetPr(a)[0] = v;
    }
    return a;
}

static mxArray *rv_struct(const rv_entry *e, const char **names, const double *v)
{
    mxArray *s = mxCreateStructMatrix(1, 1, 2, names);
    for (size_t i = 0; i < 2U; i++) {
        mxSetField(s, 0, names[i], rv_number(e, v[i]));
    }
    return s;
}

static mxArray *rv_result(const rv_entry *e, const double *v)
{
    static const char *first_second[] = {"first", "second"};
    static const char *value_error[] = {"value", "error"};
    static const char *value_std[] = {"value", "std_dev"};
    mxArray *s = NULL;
    switch (e->res_kind) {
    case 'd':
        s = rv_number(e, v[0]);
        break;
    case 'p':
        s = rv_struct(e, first_second, v);
        break;
    case 'i':
        s = rv_struct(e, value_error, v);
        break;
    default:
        s = mxCreateStructMatrix(1, 1, 2, value_std);
        mxSetField(s, 0, "value", rv_struct(e, first_second, v));
        mxSetField(s, 0, "std_dev", rv_struct(e, first_second, &v[2]));
        break;
    }
    return s;
}

/* Allocate the data and staging buffers; return the number of buffers given to the caller. */
static size_t rv_buffers(const rv_entry *e, rv_ctx *c, mxArray **kept)
{
    const size_t esize = e->single ? sizeof(float) : sizeof(double);
    size_t given = 0;
    for (size_t j = 0; j < (size_t)e->nbuf; j++) {
        if (c->bn[j] > (size_t)RV_MAX_LEN) {
            rm_fail("length", "a buffer has too many elements");
        }
        c->stage[j] = mxCalloc(c->bn[j] + 1U, esize);
        if (e->rets[j] == '1') {
            kept[j] = mxCreateNumericMatrix((mwSize)c->bn[j], 1,
                                            e->single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
            c->buf[j] = mxGetData(kept[j]);
            given++;
        } else {
            c->buf[j] = mxCalloc(c->bn[j] + 1U, esize);
        }
    }
    return given;
}

static void rv_run(const rv_entry *e, const mxArray *const *args, int nlhs, mxArray **plhs)
{
    rv_ctx c;
    rv_state st = {NULL, 0};
    Detail detail;
    mxArray *kept[RV_MAX_BUF] = {NULL};
    const size_t nbuf = (size_t)e->nbuf;
    size_t nout = e->res_kind == '0' ? 0U : 1U;
    (void)memset(&c, 0, sizeof c);
    (void)memset(&detail, 0, sizeof detail);
    rv_inputs(e, args, &c, &st);
    c.cb = &st;
    const int32_t sized = e->size(&c, &detail);
    if (sized != RM_HEPSPECTRAL_OK) {
        rm_status_error(sized, &detail);
    }
    nout += rv_buffers(e, &c, kept);
    if ((size_t)nlhs > nout) {
        rm_fail("invalid", "too many outputs");
    }
    const int32_t status = e->call(&c, &detail);
    if (st.failed != 0) {
        rm_fail("callback", "the callback did not return a real number");
    }
    if (status != RM_HEPSPECTRAL_OK) {
        rm_status_error(status, &detail);
    }
    size_t at = 0;
    if (e->res_kind != '0') {
        plhs[at++] = rv_result(e, c.res);
    }
    for (size_t j = 0; j < nbuf; j++) {
        if (kept[j] != NULL && at < (size_t)(nlhs > 1 ? nlhs : 1)) {
            plhs[at++] = kept[j];
        }
    }
}

static void rm_functions(mxArray **plhs)
{
    plhs[0] = mxCreateCellMatrix((mwSize)(RM_TABLE_LEN + RV_TABLE_LEN), 1);
    for (size_t i = 0; i < (size_t)RM_TABLE_LEN; i++) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    for (size_t i = 0; i < (size_t)RV_TABLE_LEN; i++) {
        mxSetCell(plhs[0], (mwIndex)((size_t)RM_TABLE_LEN + i), mxCreateString(rv_table[i].name));
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[96];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        rm_fail("invalid", "the first argument must be a function name");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(RM_VERSION);
    } else if (strcmp(name, "functions") == 0) {
        rm_functions(plhs);
    } else {
        const rm_entry *entry = rm_find(name);
        const rv_entry *vector = rv_find(name);
        if (vector != NULL) {
            if ((size_t)nrhs - 1U != strlen(vector->args)) {
                rm_fail("invalid", "wrong number of arguments");
                return;
            }
            rv_run(vector, &prhs[1], nlhs, plhs);
            return;
        }
        if (entry == NULL) {
            rm_fail("invalid", "unknown function name");
            return;
        }
        if (nrhs - 1 != entry->nin) {
            rm_fail("invalid", "wrong number of arguments");
            return;
        }
        rm_run(entry, &prhs[1], nlhs, plhs);
    }
}
