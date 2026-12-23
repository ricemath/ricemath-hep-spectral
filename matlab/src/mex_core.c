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

static void rm_functions(mxArray **plhs)
{
    plhs[0] = mxCreateCellMatrix((mwSize)RM_TABLE_LEN, 1);
    for (size_t i = 0; i < (size_t)RM_TABLE_LEN; i++) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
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
