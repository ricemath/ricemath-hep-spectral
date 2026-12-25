/* The XLL: registers the UDFs of udf_list.h with Excel and calls the C library of capi/.
 * 64-bit Windows only. */
#include <stddef.h>
#include <string.h>
#include <stdint.h>
#include <windows.h>

#include "ricemath_hep_spectral.h"
#include "udf_list.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define XLL_STR_CAP 256U
#define XLL_FIRST_HELP 10U
#define XLL_MAX_ARGS 18U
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
    const char *summary;
    const char *arg_help[8];
    size_t arg_count;
} Row;

#define ROW_S(cfn, type, id, names, help, hx, hp) \
    {.procedure = "xll_" #cfn, .types = "QBQ$", .name = "HEPSPECTRAL." id, .arg_names = (names), .summary = (help), \
     .arg_help = {hx, hp, ""}, .arg_count = 2U},
#define ROW_P(cfn, type, id, names, help, hx, hp, hs) \
    {.procedure = "xll_" #cfn, .types = "QBQQ$", .name = "HEPSPECTRAL." id, .arg_names = (names), .summary = (help), \
     .arg_help = {hx, hp, hs}, .arg_count = 3U},

/* The argument count is the length of the type text without the result type and the thread safe mark. */
#define ROW_X(cfn, id, sig, names, help, ...) \
    {.procedure = "xll_" #cfn, .types = (sig), .name = "HEPSPECTRAL." id, .arg_names = (names), .summary = (help), \
     .arg_help = {__VA_ARGS__}, .arg_count = sizeof(sig) - 2U},

static const Row g_rows[] = {XLL_UDF_LIST(ROW_S, ROW_P) XLL_UDF_EXTRA(ROW_X)};

/* xlfRegister arguments in order: module, procedure, types, name, argument names, macro type,
 * category, shortcut, help topic, help, then one help text per argument. */
static void register_row(const XLOPER12 *module, const Row *row)
{
    XCHAR buffers[XLL_MAX_ARGS][XLL_STR_CAP];
    XLOPER12 opers[XLL_MAX_ARGS];
    XLOPER12 *pointers[XLL_MAX_ARGS];
    XLOPER12 result;
    const char *texts[XLL_FIRST_HELP] = {"", row->procedure, row->types, row->name, row->arg_names,
                                         "", "ricemath hepspectral", "", "", row->summary};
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
XLL_EXPORT XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action);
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
XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action)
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
static int read_triple(XLOPER12 *input, Langaus64 *out)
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
    arguments[0] = input;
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

static XLOPER12 *run_scalar(ScalarCall call, double x, XLOPER12 *parameters)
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

static XLOPER12 *run_pair(PairCall call, double x, XLOPER12 *parameters, XLOPER12 *std_dev)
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
    XLL_EXPORT XLOPER12 *xll_##cfn(double x, XLOPER12 *parameters); \
    XLOPER12 *xll_##cfn(double x, XLOPER12 *parameters) \
    { \
        return run_scalar(call_##cfn, x, parameters); \
    }

#define DEFINE_P(cfn, type, id, names, help, hx, hp, hs) \
    static int32_t call_##cfn(double x, const Langaus64 *p, const Langaus64 *s, Pair64 *out, Detail *detail) \
    { \
        type args = {x, *p, *s, out}; \
        return rm_hepspectral_##cfn(args, detail); \
    } \
    XLL_EXPORT XLOPER12 *xll_##cfn(double x, XLOPER12 *parameters, XLOPER12 *std_dev); \
    XLOPER12 *xll_##cfn(double x, XLOPER12 *parameters, XLOPER12 *std_dev) \
    { \
        return run_pair(call_##cfn, x, parameters, std_dev); \
    }

XLL_UDF_LIST(DEFINE_S, DEFINE_P)

/* ---- The UDFs with vectors. A fault of the arguments is kept in the arena; the C library is then not called. ---- */
#define XLL_MAX_LEN 1048576U
#define XLL_MAX_BLOCKS 24U
#define XLL_RESULT_CAP 4096U
#define XLL_EXACT_LIMIT 9007199254740992.0
#define ARENA_INIT {{NULL}, 0U, 0}

static _Thread_local XLOPER12 t_row[XLL_RESULT_CAP];

typedef struct Arena {
    double *blocks[XLL_MAX_BLOCKS];
    size_t used;
    int32_t fault;
} Arena;

typedef struct Part {
    const double *data;
    size_t len;
} Part;

static void arena_fault(Arena *arena, int32_t code)
{
    if (arena->fault == 0) {
        arena->fault = code;
    }
}

/* One zeroed block of numbers, freed with the arena. */
static double *arena_take(Arena *arena, size_t count)
{
    double *block;
    if (arena->fault != 0) {
        return NULL;
    }
    if (arena->used >= XLL_MAX_BLOCKS || count > XLL_MAX_LEN) {
        arena_fault(arena, xlerrNum);
        return NULL;
    }
    block = (double *)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (count > 0U ? count : 1U) * sizeof(double));
    if (block == NULL) {
        arena_fault(arena, xlerrValue);
        return NULL;
    }
    arena->blocks[arena->used] = block;
    arena->used++;
    return block;
}

static void arena_release(Arena *arena)
{
    for (size_t i = 0; i < arena->used; i++) {
        (void)HeapFree(GetProcessHeap(), 0, arena->blocks[i]);
    }
    arena->used = 0U;
}

/* A count or a length: an integer from 0 to the limit. Else #NUM!. */
static size_t checked_size(Arena *arena, double value, double limit)
{
    size_t count = 0U;
    if (value >= 0.0 && value <= limit) {
        count = (size_t)value;
        if ((double)count != value) {
            count = 0U;
            arena_fault(arena, xlerrNum);
        }
    } else {
        arena_fault(arena, xlerrNum);
    }
    return count;
}

static size_t take_count(Arena *arena, double value)
{
    return checked_size(arena, value, XLL_EXACT_LIMIT);
}

static int coerce_multi(XLOPER12 *input, XLOPER12 *coerced)
{
    XLOPER12 target;
    XLOPER12 *arguments[2];
    set_nil(coerced);
    target.xltype = xltypeInt;
    target.val.w = xltypeMulti;
    arguments[0] = input;
    arguments[1] = &target;
    return excel12v(xlCoerce, coerced, 2, arguments) == xlretSuccess;
}

/* Copies the numbers of an array, row by row. */
static void copy_cells(Arena *arena, const XLOPER12 *array, Input64 *out)
{
    const int64_t cells = (int64_t)array->val.array.rows * array->val.array.columns;
    double *block;
    if ((array->xltype & XLL_TYPE_MASK) != xltypeMulti || array->val.array.lparray == NULL || cells < 1 ||
        cells > (int64_t)XLL_MAX_LEN) {
        arena_fault(arena, xlerrValue);
        return;
    }
    block = arena_take(arena, (size_t)cells);
    if (block == NULL) {
        return;
    }
    for (size_t i = 0; i < (size_t)cells; i++) {
        const XLOPER12 *cell = &array->val.array.lparray[i];
        if ((cell->xltype & XLL_TYPE_MASK) != xltypeNum) {
            arena_fault(arena, xlerrValue);
            return;
        }
        block[i] = cell->val.num;
    }
    out->data = block;
    out->len = (size_t)cells;
}

/* A slice argument: a number, an array or a reference. */
static Input64 take_input(Arena *arena, XLOPER12 *input)
{
    Input64 out = {NULL, 0U};
    XLOPER12 coerced;
    unsigned type;
    if (arena->fault != 0) {
        return out;
    }
    if (input == NULL) {
        arena_fault(arena, xlerrValue);
        return out;
    }
    type = (unsigned)input->xltype & XLL_TYPE_MASK;
    if (type == xltypeNum) {
        double *block = arena_take(arena, 1U);
        if (block != NULL) {
            block[0] = input->val.num;
            out.data = block;
            out.len = 1U;
        }
    } else if (type == xltypeRef || type == xltypeSRef) {
        if (coerce_multi(input, &coerced)) {
            copy_cells(arena, &coerced, &out);
            free_result(&coerced);
        } else {
            arena_fault(arena, xlerrValue);
        }
    } else {
        copy_cells(arena, input, &out);
    }
    return out;
}

static Triples64 take_triples(Arena *arena, XLOPER12 *input)
{
    Input64 values = take_input(arena, input);
    Triples64 out = {NULL, 0U};
    if (arena->fault == 0 && values.len % 3U == 0U) {
        const void *raw = values.data;
        (void)memcpy((void *)&out.data, (const void *)&raw, sizeof raw);
        out.len = values.len / 3U;
    } else {
        arena_fault(arena, xlerrValue);
    }
    return out;
}

/* An output buffer of the given length with its staging buffer. */
static Output64 take_output(Arena *arena, double length)
{
    Output64 out = {NULL, NULL, 0U};
    const size_t count = checked_size(arena, length, (double)XLL_MAX_LEN);
    double *data = arena_take(arena, count);
    double *staging = arena_take(arena, count);
    if (staging != NULL) {
        out.data = data;
        out.staging = staging;
        out.len = count;
    }
    return out;
}

/* A shape: one row of two integers. */
static void take_shape(Arena *arena, XLOPER12 *input, size_t shape[2])
{
    Input64 values = take_input(arena, input);
    shape[0] = 0U;
    shape[1] = 0U;
    if (arena->fault != 0) {
        return;
    }
    if (values.len != 2U) {
        arena_fault(arena, xlerrValue);
        return;
    }
    shape[0] = checked_size(arena, values.data[0], (double)XLL_MAX_LEN);
    shape[1] = checked_size(arena, values.data[1], (double)XLL_MAX_LEN);
}

/* The error of the cell for the arguments and the status, or 0. */
static int32_t fault_of(const Arena *arena, int32_t status)
{
    if (arena->fault != 0) {
        return arena->fault;
    }
    if (status == RM_HEPSPECTRAL_OK) {
        return 0;
    }
    return status == RM_HEPSPECTRAL_INVALID ? xlerrNum : xlerrValue;
}

/* The result: the numbers of the parts as one row. The arena ends here. */
static XLOPER12 *finish_row(Arena *arena, int32_t status, const Part *parts, size_t count)
{
    int32_t fault = fault_of(arena, status);
    size_t total = 0U;
    for (size_t i = 0; i < count; i++) {
        total += parts[i].len;
    }
    if (fault == 0 && (total == 0U || total > XLL_RESULT_CAP)) {
        fault = xlerrNum;
    }
    if (fault != 0) {
        arena_release(arena);
        return result_error(fault);
    }
    total = 0U;
    for (size_t i = 0; i < count; i++) {
        for (size_t j = 0; j < parts[i].len; j++) {
            t_row[total].xltype = xltypeNum;
            t_row[total].val.num = parts[i].data[j];
            total++;
        }
    }
    t_result.xltype = xltypeMulti;
    t_result.val.array.lparray = t_row;
    t_result.val.array.rows = 1;
    t_result.val.array.columns = (COL_T)total;
    arena_release(arena);
    return &t_result;
}

static XLOPER12 *finish_number(Arena *arena, int32_t status, double value)
{
    const int32_t fault = fault_of(arena, status);
    arena_release(arena);
    return fault == 0 ? result_number(value) : result_error(fault);
}

/* Calls the C library only when the arguments are good. */
#define CALL(arena, expression) ((arena).fault == 0 ? (expression) : RM_HEPSPECTRAL_OK)
#define XLL_UDF(name, params) \
    XLL_EXPORT XLOPER12 *name params; \
    XLOPER12 *name params

#define NO_IN {NULL, 0U}
#define NO_OUT {NULL, NULL, 0U}
/* One output pair for the row: values, then uncertainties. */
#define PART(out) ((Part){(out).data, (out).len})

XLL_UDF(xll_langaus_mode, (XLOPER12 * parameters))
{
    Langaus64 p = {0.0, 0.0, 0.0};
    double value = 0.0;
    Detail detail;
    LangausMode64 args = {{0.0, 0.0, 0.0}, &value};
    int32_t status;
    if (!read_triple(parameters, &p)) {
        return result_error(xlerrValue);
    }
    args.parameters = p;
    status = rm_hepspectral_langaus_mode(args, &detail);
    return status == RM_HEPSPECTRAL_OK ? result_number(value) : status_error(status);
}

XLL_UDF(xll_fox_wolfram, (XLOPER12 * momenta, double out_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    const FoxWolfram64 args = {take_triples(&arena, momenta), take_output(&arena, out_len)};
    const Part parts[1] = {PART(args.out)};
    const int32_t status = CALL(arena, rm_hepspectral_fox_wolfram(args, &detail));
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_fox_wolfram_u, (XLOPER12 * momenta, XLOPER12 *std_dev, double out_len, double std_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    FoxWolframU64 args = {NO_IN, NO_IN, NO_OUT, NO_OUT};
    Part parts[2];
    int32_t status;
    args.momenta = take_triples(&arena, momenta);
    args.std_dev = take_triples(&arena, std_dev);
    args.out = take_output(&arena, out_len);
    args.out_std_dev = take_output(&arena, std_len);
    parts[0] = PART(args.out);
    parts[1] = PART(args.out_std_dev);
    status = CALL(arena, rm_hepspectral_fox_wolfram_u(args, &detail));
    return finish_row(&arena, status, parts, 2U);
}

/* Event shapes: the result buffers are plain numbers, so the UDFs use the arena blocks directly. */
#define XLL_SHAPE_UDF(name, Args, call, count) \
    XLL_UDF(xll_##name, (XLOPER12 * momenta)) \
    { \
        Arena arena = ARENA_INIT; \
        Detail detail; \
        Args args = {take_triples(&arena, momenta), arena_take(&arena, (count))}; \
        const Part parts[1] = {{args.out, (count)}}; \
        const int32_t status = CALL(arena, call(args, &detail)); \
        return finish_row(&arena, status, parts, 1U); \
    }
#define XLL_SHAPE_UDF_U(name, Args, call, count, extra) \
    XLL_UDF(xll_##name, (XLOPER12 * momenta, XLOPER12 *std_dev)) \
    { \
        Arena arena = ARENA_INIT; \
        Detail detail; \
        Args args = {NO_IN, NO_IN, NULL, NULL}; \
        Part parts[2]; \
        int32_t status; \
        args.momenta = take_triples(&arena, momenta); \
        args.std_dev = take_triples(&arena, std_dev); \
        args.out = arena_take(&arena, (count)); \
        args.out_std_dev = arena_take(&arena, (extra)); \
        parts[0].data = args.out; \
        parts[0].len = (count); \
        parts[1].data = args.out_std_dev; \
        parts[1].len = (extra); \
        status = CALL(arena, call(args, &detail)); \
        return finish_row(&arena, status, parts, 2U); \
    }

XLL_SHAPE_UDF(thrust, ThrustArgs64, rm_hepspectral_thrust, 12U)
XLL_SHAPE_UDF_U(thrust_u, ThrustUArgs64, rm_hepspectral_thrust_u, 12U, 1U)
XLL_SHAPE_UDF(sphericity, SphericityArgs64, rm_hepspectral_sphericity, 5U)
XLL_SHAPE_UDF_U(sphericity_u, SphericityUArgs64, rm_hepspectral_sphericity_u, 5U, 2U)
XLL_SHAPE_UDF(linear_tensor, LinearTensorArgs64, rm_hepspectral_linear_tensor, 5U)
XLL_SHAPE_UDF_U(linear_tensor_u, LinearTensorUArgs64, rm_hepspectral_linear_tensor_u, 5U, 2U)

XLL_UDF(xll_event_isotropy_work_len, (double particles))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    size_t result = 0U;
    IsoLen64 args = {0U, &result};
    int32_t status;
    args.particles = take_count(&arena, particles);
    status = CALL(arena, rm_hepspectral_event_isotropy_work_len(args, &detail));
    return finish_number(&arena, status, (double)result);
}

XLL_UDF(xll_event_isotropy, (XLOPER12 * momenta, double ring_points))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    Iso64 args = {NO_IN, 0U, NULL, 0U, NULL};
    double *value;
    int32_t status;
    args.momenta = take_triples(&arena, momenta);
    args.ring_points = take_count(&arena, ring_points);
    args.work_len = args.momenta.len <= XLL_MAX_LEN / 2U ? 2U * args.momenta.len : 0U;
    args.work = arena_take(&arena, args.work_len);
    value = arena_take(&arena, 1U);
    args.out = value;
    status = CALL(arena, rm_hepspectral_event_isotropy(args, &detail));
    return finish_number(&arena, status, value != NULL ? *value : 0.0);
}

XLL_UDF(xll_compound_poisson_scratch_len, (double n, double single_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    size_t result = 0U;
    CompoundPoissonScratchLen64 args = {0U, 0U, &result};
    int32_t status;
    args.n = take_count(&arena, n);
    args.single_len = take_count(&arena, single_len);
    status = CALL(arena, rm_hepspectral_compound_poisson_scratch_len(args, &detail));
    return finish_number(&arena, status, (double)result);
}

XLL_UDF(xll_compound_poisson, (double mean, XLOPER12 *single, double out_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    CompoundPoisson64 args = {mean, NO_IN, NO_OUT, NO_OUT};
    Part parts[1];
    int32_t status;
    args.single = take_input(&arena, single);
    args.out = take_output(&arena, out_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    status = CALL(arena, rm_hepspectral_compound_poisson(args, &detail));
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_compound_poisson_panjer, (double mean, XLOPER12 *single, double out_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    CompoundPoissonPanjer64 args = {mean, NO_IN, NO_OUT};
    Part parts[1];
    int32_t status;
    args.single = take_input(&arena, single);
    args.out = take_output(&arena, out_len);
    parts[0] = PART(args.out);
    status = CALL(arena, rm_hepspectral_compound_poisson_panjer(args, &detail));
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_compound_poisson_u, (double mean, XLOPER12 *single, double std_mean, XLOPER12 *std_single, double out_len,
                                 double std_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    CompoundPoissonU64 args = {mean, NO_IN, std_mean, NO_IN, NO_OUT, NO_OUT, NO_OUT};
    Part parts[2];
    int32_t status;
    args.single = take_input(&arena, single);
    args.std_single = take_input(&arena, std_single);
    args.out = take_output(&arena, out_len);
    args.out_std_dev = take_output(&arena, std_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    parts[1] = PART(args.out_std_dev);
    status = CALL(arena, rm_hepspectral_compound_poisson_u(args, &detail));
    return finish_row(&arena, status, parts, 2U);
}

XLL_UDF(xll_optimal_filter, (XLOPER12 * pulse, XLOPER12 *slope, XLOPER12 *covariance, double amplitude_len,
                             double time_len, double work_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    Pair64 variances = {0.0, 0.0};
    OptimalFilter64 args = {NO_IN, NO_IN, NO_IN, NO_OUT, NO_OUT, NO_OUT, &variances};
    double pair[2];
    Part parts[3];
    int32_t status;
    args.pulse = take_input(&arena, pulse);
    args.slope = take_input(&arena, slope);
    args.covariance = take_input(&arena, covariance);
    args.amplitude_weights = take_output(&arena, amplitude_len);
    args.time_weights = take_output(&arena, time_len);
    args.work = take_output(&arena, work_len);
    status = CALL(arena, rm_hepspectral_optimal_filter(args, &detail));
    pair[0] = variances.first;
    pair[1] = variances.second;
    parts[0] = PART(args.amplitude_weights);
    parts[1] = PART(args.time_weights);
    parts[2] = (Part){pair, 2U};
    return finish_row(&arena, status, parts, 3U);
}

XLL_UDF(xll_apply_filter, (XLOPER12 * samples, XLOPER12 *amplitude_weights, XLOPER12 *time_weights))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    Pair64 result = {0.0, 0.0};
    ApplyFilter64 args = {NO_IN, NO_IN, NO_IN, &result};
    double pair[2];
    Part parts[1];
    int32_t status;
    args.samples = take_input(&arena, samples);
    args.amplitude_weights = take_input(&arena, amplitude_weights);
    args.time_weights = take_input(&arena, time_weights);
    status = CALL(arena, rm_hepspectral_apply_filter(args, &detail));
    pair[0] = result.first;
    pair[1] = result.second;
    parts[0] = (Part){pair, 2U};
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_apply_filter_u, (XLOPER12 * samples, XLOPER12 *amplitude_weights, XLOPER12 *time_weights,
                             XLOPER12 *std_dev))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    Quad64 result = {{0.0, 0.0}, {0.0, 0.0}};
    ApplyFilterU64 args = {NO_IN, NO_IN, NO_IN, NO_IN, &result};
    double quad[4];
    Part parts[1];
    int32_t status;
    args.samples = take_input(&arena, samples);
    args.amplitude_weights = take_input(&arena, amplitude_weights);
    args.time_weights = take_input(&arena, time_weights);
    args.std_dev = take_input(&arena, std_dev);
    status = CALL(arena, rm_hepspectral_apply_filter_u(args, &detail));
    quad[0] = result.value.first;
    quad[1] = result.value.second;
    quad[2] = result.std_dev.first;
    quad[3] = result.std_dev.second;
    parts[0] = (Part){quad, 4U};
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_jet_image_filter, (XLOPER12 * image, XLOPER12 *shape, XLOPER12 *kernel, XLOPER12 *kernel_shape,
                               double out_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    JetImageFilter64 args = {NO_IN, {0U, 0U}, NO_IN, {0U, 0U}, NO_OUT, NO_OUT};
    Part parts[1];
    int32_t status;
    args.image = take_input(&arena, image);
    take_shape(&arena, shape, args.shape);
    args.kernel = take_input(&arena, kernel);
    take_shape(&arena, kernel_shape, args.kernel_shape);
    args.out = take_output(&arena, out_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    status = CALL(arena, rm_hepspectral_jet_image_filter(args, &detail));
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_jet_image_filter_u, (XLOPER12 * image, XLOPER12 *std_dev, XLOPER12 *shape, XLOPER12 *kernel,
                                 XLOPER12 *kernel_shape, double out_len, double std_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    JetImageFilterU64 args = {NO_IN, NO_IN, {0U, 0U}, NO_IN, {0U, 0U}, NO_OUT, NO_OUT, NO_OUT};
    Part parts[2];
    int32_t status;
    args.image = take_input(&arena, image);
    args.std_dev = take_input(&arena, std_dev);
    take_shape(&arena, shape, args.shape);
    args.kernel = take_input(&arena, kernel);
    take_shape(&arena, kernel_shape, args.kernel_shape);
    args.out = take_output(&arena, out_len);
    args.out_std_dev = take_output(&arena, std_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    parts[1] = PART(args.out_std_dev);
    status = CALL(arena, rm_hepspectral_jet_image_filter_u(args, &detail));
    return finish_row(&arena, status, parts, 2U);
}

XLL_UDF(xll_smear_scratch_len, (double n, double step, double resolution))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    size_t result = 0U;
    SmearScratchLen64 args = {0U, step, resolution, &result};
    int32_t status;
    args.n = take_count(&arena, n);
    status = CALL(arena, rm_hepspectral_smear_scratch_len(args, &detail));
    return finish_number(&arena, status, (double)result);
}

XLL_UDF(xll_smear_kernel_scratch_len, (double n, double kernel_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    size_t result = 0U;
    SmearKernelScratchLen64 args = {0U, 0U, &result};
    int32_t status;
    args.n = take_count(&arena, n);
    args.kernel_len = take_count(&arena, kernel_len);
    status = CALL(arena, rm_hepspectral_smear_kernel_scratch_len(args, &detail));
    return finish_number(&arena, status, (double)result);
}

XLL_UDF(xll_smear, (XLOPER12 * density, double step, double resolution, double out_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    Smear64 args = {NO_IN, step, resolution, NO_OUT, NO_OUT};
    Part parts[1];
    int32_t status;
    args.density = take_input(&arena, density);
    args.out = take_output(&arena, out_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    status = CALL(arena, rm_hepspectral_smear(args, &detail));
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_smear_kernel, (XLOPER12 * density, XLOPER12 *kernel, double out_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    SmearKernel64 args = {NO_IN, NO_IN, NO_OUT, NO_OUT};
    Part parts[1];
    int32_t status;
    args.density = take_input(&arena, density);
    args.kernel = take_input(&arena, kernel);
    args.out = take_output(&arena, out_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    status = CALL(arena, rm_hepspectral_smear_kernel(args, &detail));
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_smear_u, (XLOPER12 * density, XLOPER12 *std_dev, double step, double resolution, double out_len,
                      double std_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    SmearU64 args = {NO_IN, NO_IN, step, resolution, NO_OUT, NO_OUT, NO_OUT};
    Part parts[2];
    int32_t status;
    args.density = take_input(&arena, density);
    args.std_dev = take_input(&arena, std_dev);
    args.out = take_output(&arena, out_len);
    args.out_std_dev = take_output(&arena, std_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    parts[1] = PART(args.out_std_dev);
    status = CALL(arena, rm_hepspectral_smear_u(args, &detail));
    return finish_row(&arena, status, parts, 2U);
}

XLL_UDF(xll_smear_kernel_u, (XLOPER12 * density, XLOPER12 *std_dev, XLOPER12 *kernel, double out_len, double std_len,
                             double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    SmearKernelU64 args = {NO_IN, NO_IN, NO_IN, NO_OUT, NO_OUT, NO_OUT};
    Part parts[2];
    int32_t status;
    args.density = take_input(&arena, density);
    args.std_dev = take_input(&arena, std_dev);
    args.kernel = take_input(&arena, kernel);
    args.out = take_output(&arena, out_len);
    args.out_std_dev = take_output(&arena, std_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    parts[1] = PART(args.out_std_dev);
    status = CALL(arena, rm_hepspectral_smear_kernel_u(args, &detail));
    return finish_row(&arena, status, parts, 2U);
}

XLL_UDF(xll_beam_tune, (XLOPER12 * turns, double work_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    double result = 0.0;
    BeamTune64 args = {NO_IN, NO_OUT, &result};
    int32_t status;
    args.turns = take_input(&arena, turns);
    args.work = take_output(&arena, work_len);
    status = CALL(arena, rm_hepspectral_beam_tune(args, &detail));
    return finish_number(&arena, status, result);
}

XLL_UDF(xll_beam_tune_u, (XLOPER12 * turns, XLOPER12 *std_dev, double work_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    Pair64 result = {0.0, 0.0};
    BeamTuneU64 args = {NO_IN, NO_IN, NO_OUT, &result};
    double pair[2];
    Part parts[1];
    int32_t status;
    args.turns = take_input(&arena, turns);
    args.std_dev = take_input(&arena, std_dev);
    args.work = take_output(&arena, work_len);
    status = CALL(arena, rm_hepspectral_beam_tune_u(args, &detail));
    pair[0] = result.first;
    pair[1] = result.second;
    parts[0] = (Part){pair, 2U};
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_wiener_deconvolve, (XLOPER12 * data, XLOPER12 *response, XLOPER12 *noise_power, XLOPER12 *signal_power,
                                double out_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    WienerDeconvolve64 args = {NO_IN, NO_IN, NO_IN, NO_IN, NO_OUT, NO_OUT};
    Part parts[1];
    int32_t status;
    args.data = take_input(&arena, data);
    args.response = take_input(&arena, response);
    args.noise_power = take_input(&arena, noise_power);
    args.signal_power = take_input(&arena, signal_power);
    args.out = take_output(&arena, out_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    status = CALL(arena, rm_hepspectral_wiener_deconvolve(args, &detail));
    return finish_row(&arena, status, parts, 1U);
}

XLL_UDF(xll_wiener_deconvolve_u, (XLOPER12 * data, XLOPER12 *response, XLOPER12 *noise_power, XLOPER12 *signal_power,
                                  XLOPER12 *std_dev, double out_len, double std_len, double scratch_len))
{
    Arena arena = ARENA_INIT;
    Detail detail;
    WienerDeconvolveU64 args = {NO_IN, NO_IN, NO_IN, NO_IN, NO_IN, NO_OUT, NO_OUT, NO_OUT};
    Part parts[2];
    int32_t status;
    args.data = take_input(&arena, data);
    args.response = take_input(&arena, response);
    args.noise_power = take_input(&arena, noise_power);
    args.signal_power = take_input(&arena, signal_power);
    args.std_dev = take_input(&arena, std_dev);
    args.out = take_output(&arena, out_len);
    args.out_std_dev = take_output(&arena, std_len);
    args.scratch = take_output(&arena, scratch_len);
    parts[0] = PART(args.out);
    parts[1] = PART(args.out_std_dev);
    status = CALL(arena, rm_hepspectral_wiener_deconvolve_u(args, &detail));
    return finish_row(&arena, status, parts, 2U);
}
