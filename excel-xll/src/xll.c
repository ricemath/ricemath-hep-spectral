/* The XLL: registers the UDFs of udf_list.h with Excel and calls the C library of capi/.
 * 64-bit Windows only. */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>

#include "ricemath_hep_spectral.h"
#include "udf_list.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define XLL_STR_CAP 256U
#define XLL_FIRST_HELP 10U
#define XLL_MAX_ARGS 13U
#define XLL_TYPE_MASK 0xfffU

static MdCallBack12Fn g_callback = NULL;

/* Excel12v through the callback of the host program. */
static int excel12v(int function, XLOPER12 *result, int count, XLOPER12 **arguments)
{
    if (g_callback == NULL) {
        return xlretFailed;
    }
    return g_callback(function, count, arguments, result);
}

static int load_callback(void)
{
    HMODULE host = GetModuleHandleW(NULL);
    FARPROC proc = NULL;
    if (host != NULL) {
        proc = GetProcAddress(host, "MdCallBack12");
    }
    if (proc == NULL) {
        return 0;
    }
    g_callback = (MdCallBack12Fn)(void (*)(void))proc;
    return 1;
}

static void set_nil(XLOPER12 *oper)
{
    oper->val.w = 0;
    oper->xltype = xltypeNil;
}

/* Let Excel free a result that it made. */
static void free_result(XLOPER12 *oper)
{
    XLOPER12 *pointer = oper;
    XLOPER12 ignored;
    set_nil(&ignored);
    (void)excel12v(xlFree, &ignored, 1, &pointer);
}

/* Text of Excel: the first character is the length. Returns 0 when the text does not fit. */
static int set_text(XLOPER12 *oper, XCHAR *buffer, const char *text)
{
    size_t length = 0;
    while (text[length] != '\0') {
        length++;
        if (length >= XLL_STR_CAP - 1U) {
            return 0;
        }
    }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; i++) {
        buffer[i + 1U] = (XCHAR)(unsigned char)text[i];
    }
    oper->xltype = xltypeStr;
    oper->val.str = buffer;
    return 1;
}

/* Registration rows. */
typedef struct Row {
    const char *procedure;
    const char *types;
    const char *name;
    const char *arg_names;
    const char *help;
    const char *arg_help[3];
    size_t arg_count;
} Row;

#define ROW_S(cfn, type, id, names, help, hx, hp) \
    {.procedure = "xll_" #cfn, .types = "QBQ$", .name = "HEPSPECTRAL." id, .arg_names = names, .help = help, \
     .arg_help = {hx, hp, ""}, .arg_count = 2U},
#define ROW_P(cfn, type, id, names, help, hx, hp, hs) \
    {.procedure = "xll_" #cfn, .types = "QBQQ$", .name = "HEPSPECTRAL." id, .arg_names = names, .help = help, \
     .arg_help = {hx, hp, hs}, .arg_count = 3U},

static const Row g_rows[] = {XLL_UDF_LIST(ROW_S, ROW_P)};

/* xlfRegister arguments in order: module, procedure, types, name, argument names, macro type,
 * category, shortcut, help topic, help, then one help text per argument. */
static void register_row(const XLOPER12 *module, const Row *row)
{
    XCHAR buffers[XLL_MAX_ARGS][XLL_STR_CAP];
    XLOPER12 opers[XLL_MAX_ARGS];
    XLOPER12 *pointers[XLL_MAX_ARGS];
    XLOPER12 result;
    const char *texts[XLL_FIRST_HELP] = {"", row->procedure, row->types, row->name, row->arg_names,
                                         "", "ricemath hepspectral", "", "", row->help};
    size_t count = XLL_FIRST_HELP + row->arg_count;
    if (count > XLL_MAX_ARGS) {
        return;
    }
    for (size_t i = 0; i < count; i++) {
        const char *text = i < XLL_FIRST_HELP ? texts[i] : row->arg_help[i - XLL_FIRST_HELP];
        if (i == 0U) {
            opers[i] = *module;
        } else if (i == 5U) {
            opers[i].xltype = xltypeNum;
            opers[i].val.num = 1.0;
        } else if (!set_text(&opers[i], buffers[i], text)) {
            return;
        }
        pointers[i] = &opers[i];
    }
    set_nil(&result);
    if (excel12v(xlfRegister, &result, (int)count, pointers) == xlretSuccess) {
        free_result(&result);
    }
}

XLL_EXPORT int __stdcall xlAutoOpen(void);
XLL_EXPORT int __stdcall xlAutoClose(void);
XLL_EXPORT XLOPER12 *__stdcall xlAddInManagerInfo12(XLOPER12 *action);
XLL_EXPORT void __stdcall xlAutoFree12(XLOPER12 *oper);

int __stdcall xlAutoOpen(void)
{
    XLOPER12 module;
    XLOPER12 *none = NULL;
    if (!load_callback()) {
        return 0;
    }
    set_nil(&module);
    if (excel12v(xlGetName, &module, 0, &none) != xlretSuccess) {
        return 0;
    }
    for (size_t i = 0; i < sizeof g_rows / sizeof g_rows[0]; i++) {
        register_row(&module, &g_rows[i]);
    }
    free_result(&module);
    return 1;
}

int __stdcall xlAutoClose(void)
{
    return 1;
}

/* Name of the add-in for the add-in manager. The text lives in static storage. */
XLOPER12 *__stdcall xlAddInManagerInfo12(XLOPER12 *action)
{
    static XLOPER12 info;
    static XCHAR text[32];
    static const char name[] = "ricemath hepspectral";
    info.xltype = xltypeErr;
    info.val.err = xlerrValue;
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1.0) {
        for (size_t i = 0; i + 1U < sizeof name; i++) {
            text[i + 1U] = (XCHAR)(unsigned char)name[i];
        }
        text[0] = (XCHAR)(sizeof name - 1U);
        info.xltype = xltypeStr;
        info.val.str = text;
    }
    return &info;
}

/* The results of the UDFs are never marked for the DLL to free, so there is nothing to do. */
void __stdcall xlAutoFree12(XLOPER12 *oper)
{
    (void)oper;
}

/* The result of a UDF. One per thread, so that the UDFs are thread safe. */
static _Thread_local XLOPER12 t_result;
static _Thread_local XLOPER12 t_cells[2];

static XLOPER12 *result_error(int32_t code)
{
    t_result.xltype = xltypeErr;
    t_result.val.err = code;
    return &t_result;
}

/* Status of the C library to the error of the cell: invalid input is #NUM!, the rest #VALUE!. */
static XLOPER12 *status_error(int32_t status)
{
    return result_error(status == RM_HEPSPECTRAL_INVALID ? xlerrNum : xlerrValue);
}

/* Reads three numbers of an array, row by row. */
static int read_array(const XLOPER12 *array, Langaus64 *out)
{
    double values[3];
    if ((array->xltype & XLL_TYPE_MASK) != xltypeMulti || array->val.array.lparray == NULL) {
        return 0;
    }
    if (array->val.array.rows < 1 || array->val.array.columns < 1 ||
        (int64_t)array->val.array.rows * array->val.array.columns != 3) {
        return 0;
    }
    for (size_t i = 0; i < 3U; i++) {
        const XLOPER12 *cell = &array->val.array.lparray[i];
        if ((cell->xltype & XLL_TYPE_MASK) != xltypeNum) {
            return 0;
        }
        values[i] = cell->val.num;
    }
    out->location = values[0];
    out->width = values[1];
    out->sigma = values[2];
    return 1;
}

/* Reads one row of three numbers. A reference is coerced to an array first. */
static int read_triple(const XLOPER12 *input, Langaus64 *out)
{
    XLOPER12 coerced;
    XLOPER12 target;
    XLOPER12 *arguments[2];
    int ok;
    if (input == NULL) {
        return 0;
    }
    if ((input->xltype & XLL_TYPE_MASK) != xltypeRef && (input->xltype & XLL_TYPE_MASK) != xltypeSRef) {
        return read_array(input, out);
    }
    set_nil(&coerced);
    target.xltype = xltypeInt;
    target.val.w = xltypeMulti;
    arguments[0] = (XLOPER12 *)(uintptr_t)input; /* NOLINT(performance-no-int-to-ptr): the API takes a non-const pointer */
    arguments[1] = &target;
    if (excel12v(xlCoerce, &coerced, 2, arguments) != xlretSuccess) {
        return 0;
    }
    ok = read_array(&coerced, out);
    free_result(&coerced);
    return ok;
}

static XLOPER12 *result_number(double value)
{
    t_result.xltype = xltypeNum;
    t_result.val.num = value;
    return &t_result;
}

/* A pair as a one-row array of two numbers. */
static XLOPER12 *result_pair(Pair64 pair)
{
    t_cells[0].xltype = xltypeNum;
    t_cells[0].val.num = pair.first;
    t_cells[1].xltype = xltypeNum;
    t_cells[1].val.num = pair.second;
    t_result.xltype = xltypeMulti;
    t_result.val.array.lparray = t_cells;
    t_result.val.array.rows = 1;
    t_result.val.array.columns = 2;
    return &t_result;
}

/* One helper per shape. */
typedef int32_t (*ScalarCall)(double, const Langaus64 *, double *, Detail *);
typedef int32_t (*PairCall)(double, const Langaus64 *, const Langaus64 *, Pair64 *, Detail *);

static XLOPER12 *run_scalar(ScalarCall call, double x, const XLOPER12 *parameters)
{
    Langaus64 p = {0.0, 0.0, 0.0};
    double value = 0.0;
    Detail detail;
    int32_t status;
    if (!read_triple(parameters, &p)) {
        return result_error(xlerrValue);
    }
    status = call(x, &p, &value, &detail);
    return status == RM_HEPSPECTRAL_OK ? result_number(value) : status_error(status);
}

static XLOPER12 *run_pair(PairCall call, double x, const XLOPER12 *parameters, const XLOPER12 *std_dev)
{
    Langaus64 p = {0.0, 0.0, 0.0};
    Langaus64 s = {0.0, 0.0, 0.0};
    Pair64 value = {0.0, 0.0};
    Detail detail;
    int32_t status;
    if (!read_triple(parameters, &p) || !read_triple(std_dev, &s)) {
        return result_error(xlerrValue);
    }
    status = call(x, &p, &s, &value, &detail);
    return status == RM_HEPSPECTRAL_OK ? result_pair(value) : status_error(status);
}

#define DEFINE_S(cfn, type, id, names, help, hx, hp) \
    static int32_t call_##cfn(double x, const Langaus64 *p, double *out, Detail *detail) \
    { \
        type args = {x, *p, out}; \
        return rm_hepspectral_##cfn(args, detail); \
    } \
    XLL_EXPORT XLOPER12 *xll_##cfn(double x, const XLOPER12 *parameters); \
    XLOPER12 *xll_##cfn(double x, const XLOPER12 *parameters) \
    { \
        return run_scalar(call_##cfn, x, parameters); \
    }

#define DEFINE_P(cfn, type, id, names, help, hx, hp, hs) \
    static int32_t call_##cfn(double x, const Langaus64 *p, const Langaus64 *s, Pair64 *out, Detail *detail) \
    { \
        type args = {x, *p, *s, out}; \
        return rm_hepspectral_##cfn(args, detail); \
    } \
    XLL_EXPORT XLOPER12 *xll_##cfn(double x, const XLOPER12 *parameters, const XLOPER12 *std_dev); \
    XLOPER12 *xll_##cfn(double x, const XLOPER12 *parameters, const XLOPER12 *std_dev) \
    { \
        return run_pair(call_##cfn, x, parameters, std_dev); \
    }

XLL_UDF_LIST(DEFINE_S, DEFINE_P)
