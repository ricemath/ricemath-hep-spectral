/* Harness of the XLL: a console program that plays the part of Excel.
 * It exports MdCallBack12, loads the XLL, calls xlAutoOpen, checks the registration and calls the UDFs.
 * Usage: harness.exe <xll> <fixture results file> <fixture folder>. Exit status 0 means all checks passed. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h>

#include "ricemath_hep_spectral.h"
#include "udf_list.h"
#include "xll_abi.h"

#define MAX_REG 32U
#define TEXT_CAP 256U

typedef struct Registered {
    char procedure[TEXT_CAP];
    char types[TEXT_CAP];
    char name[TEXT_CAP];
    size_t count;
} Registered;

static Registered g_reg[MAX_REG];
static size_t g_reg_count = 0;
static size_t g_free_count = 0;
static int g_failures = 0;
static int g_checks = 0;

/* The array that xlCoerce gives back for a reference. */
static const double g_coerce_values[3] = {0.0, 1.0, 0.5};
static XLOPER12 g_coerce_cells[3];
static XCHAR g_module_name[8] = {4, 'x', '.', 'x', 'l'};

static void check(int condition, const char *what)
{
    g_checks++;
    if (!condition) {
        g_failures++;
        (void)printf("FAIL: %s\n", what);
    }
}

static void narrow(const XLOPER12 *oper, char *out)
{
    out[0] = '\0';
    if ((oper->xltype & 0xfffU) == xltypeStr && oper->val.str != NULL) {
        size_t length = (size_t)oper->val.str[0];
        if (length >= TEXT_CAP) {
            length = TEXT_CAP - 1U;
        }
        for (size_t i = 0; i < length; i++) {
            out[i] = (char)oper->val.str[i + 1U];
        }
        out[length] = '\0';
    }
}

__declspec(dllexport) int __stdcall MdCallBack12(int function, int count, XLOPER12 **arguments, XLOPER12 *result);

int __stdcall MdCallBack12(int function, int count, XLOPER12 **arguments, XLOPER12 *result)
{
    if (function == xlGetName) {
        result->xltype = xltypeStr;
        result->val.str = g_module_name;
        return xlretSuccess;
    }
    if (function == xlfRegister && count >= 4 && g_reg_count < MAX_REG) {
        Registered *entry = &g_reg[g_reg_count];
        g_reg_count++;
        narrow(arguments[1], entry->procedure);
        narrow(arguments[2], entry->types);
        narrow(arguments[3], entry->name);
        entry->count = (size_t)count;
        result->xltype = xltypeNum;
        result->val.num = (double)g_reg_count;
        return xlretSuccess;
    }
    if (function == xlCoerce && count == 2) {
        for (size_t i = 0; i < 3U; i++) {
            g_coerce_cells[i].xltype = xltypeNum;
            g_coerce_cells[i].val.num = g_coerce_values[i];
        }
        result->xltype = xltypeMulti;
        result->val.array.lparray = g_coerce_cells;
        result->val.array.rows = 1;
        result->val.array.columns = 3;
        return xlretSuccess;
    }
    if (function == xlFree) {
        g_free_count++;
        return xlretSuccess;
    }
    return xlretInvXlfn;
}

typedef int(__stdcall *OpenFn)(void);
typedef XLOPER12 *(*ScalarUdf)(double, const XLOPER12 *);
typedef XLOPER12 *(*PairUdf)(double, const XLOPER12 *, const XLOPER12 *);

static void set_row(XLOPER12 *cells, XLOPER12 *array, const double *values, int32_t count)
{
    for (int32_t i = 0; i < count; i++) {
        cells[i].xltype = xltypeNum;
        cells[i].val.num = values[i];
    }
    array->xltype = xltypeMulti;
    array->val.array.lparray = cells;
    array->val.array.rows = 1;
    array->val.array.columns = count;
}

static uint64_t bits(double value)
{
    uint64_t out;
    memcpy(&out, &value, sizeof out);
    return out;
}

static int is_error(const XLOPER12 *oper, int32_t code)
{
    return oper->xltype == xltypeErr && oper->val.err == code;
}

typedef struct Inputs {
    XLOPER12 cells_p[3];
    XLOPER12 cells_s[3];
    XLOPER12 cells_bad[3];
    XLOPER12 cells_short[2];
    XLOPER12 valid_p;
    XLOPER12 valid_s;
    XLOPER12 bad_p;
    XLOPER12 short_p;
    XLOPER12 ref_p;
} Inputs;

static const double k_valid[3] = {0.0, 1.0, 0.5};
static const double k_std[3] = {0.01, 0.02, 0.01};
static const double k_bad[3] = {0.0, 0.0, 0.5};
static const double k_x = 0.5;

static void fill_inputs(Inputs *in)
{
    set_row(in->cells_p, &in->valid_p, k_valid, 3);
    set_row(in->cells_s, &in->valid_s, k_std, 3);
    set_row(in->cells_bad, &in->bad_p, k_bad, 3);
    set_row(in->cells_short, &in->short_p, k_valid, 2);
    in->ref_p.xltype = xltypeSRef;
    in->ref_p.val.w = 0;
}

static void check_scalar(HMODULE xll, const char *procedure, const char *id,
                         int32_t (*direct)(const Langaus64 *, double, double *), const Inputs *in)
{
    ScalarUdf udf = (ScalarUdf)(void (*)(void))GetProcAddress(xll, procedure);
    Langaus64 p = {k_valid[0], k_valid[1], k_valid[2]};
    double expected = 0.0;
    XLOPER12 *got;
    check(udf != NULL, id);
    if (udf == NULL) {
        return;
    }
    check(direct(&p, k_x, &expected) == RM_HEPSPECTRAL_OK, id);
    got = udf(k_x, &in->valid_p);
    check(got->xltype == xltypeNum && bits(got->val.num) == bits(expected), id);
    got = udf(k_x, &in->ref_p);
    check(got->xltype == xltypeNum && bits(got->val.num) == bits(expected), id);
    got = udf(k_x, &in->bad_p);
    check(is_error(got, xlerrNum), id);
    got = udf(k_x, &in->short_p);
    check(is_error(got, xlerrValue), id);
}

static void check_pair(HMODULE xll, const char *procedure, const char *id,
                       int32_t (*direct)(const Langaus64 *, const Langaus64 *, double, Pair64 *), const Inputs *in)
{
    PairUdf udf = (PairUdf)(void (*)(void))GetProcAddress(xll, procedure);
    Langaus64 p = {k_valid[0], k_valid[1], k_valid[2]};
    Langaus64 s = {k_std[0], k_std[1], k_std[2]};
    Pair64 expected = {0.0, 0.0};
    XLOPER12 *got;
    check(udf != NULL, id);
    if (udf == NULL) {
        return;
    }
    check(direct(&p, &s, k_x, &expected) == RM_HEPSPECTRAL_OK, id);
    got = udf(k_x, &in->valid_p, &in->valid_s);
    check(got->xltype == xltypeMulti && got->val.array.rows == 1 && got->val.array.columns == 2 &&
              bits(got->val.array.lparray[0].val.num) == bits(expected.first) &&
              bits(got->val.array.lparray[1].val.num) == bits(expected.second),
          id);
    got = udf(k_x, &in->bad_p, &in->valid_s);
    check(is_error(got, xlerrNum), id);
    got = udf(k_x, &in->short_p, &in->valid_s);
    check(is_error(got, xlerrValue), id);
}

/* Direct calls of the C library, one function per UDF. */
#define DIRECT_S(cfn, type, id, names, help, hx, hp) \
    static int32_t direct_##cfn(const Langaus64 *p, double x, double *out) \
    { \
        Detail detail; \
        type args = {x, *p, out}; \
        return rm_hepspectral_##cfn(args, &detail); \
    }
#define DIRECT_P(cfn, type, id, names, help, hx, hp, hs) \
    static int32_t direct_##cfn(const Langaus64 *p, const Langaus64 *s, double x, Pair64 *out) \
    { \
        Detail detail; \
        type args = {x, *p, *s, out}; \
        return rm_hepspectral_##cfn(args, &detail); \
    }
XLL_UDF_LIST(DIRECT_S, DIRECT_P)

#define CALL_S(cfn, type, id, names, help, hx, hp) check_scalar(xll, "xll_" #cfn, id, direct_##cfn, &in);
#define CALL_P(cfn, type, id, names, help, hx, hp, hs) check_pair(xll, "xll_" #cfn, id, direct_##cfn, &in);

typedef struct Expect {
    const char *procedure;
    const char *types;
    const char *name;
} Expect;

#define EXPECT_S(cfn, type, id, names, help, hx, hp) {"xll_" #cfn, "QBQ$", "HEPSPECTRAL." id},
#define EXPECT_P(cfn, type, id, names, help, hx, hp, hs) {"xll_" #cfn, "QBQQ$", "HEPSPECTRAL." id},

static const Expect k_expect[] = {XLL_UDF_LIST(EXPECT_S, EXPECT_P)};

static void check_registration(void)
{
    size_t rows = sizeof k_expect / sizeof k_expect[0];
    check(g_reg_count == rows, "one registration per row");
    for (size_t i = 0; i < rows; i++) {
        size_t seen = 0;
        for (size_t j = 0; j < g_reg_count; j++) {
            if (strcmp(g_reg[j].name, k_expect[i].name) == 0) {
                seen++;
                check(strcmp(g_reg[j].procedure, k_expect[i].procedure) == 0, "procedure name");
                check(strcmp(g_reg[j].types, k_expect[i].types) == 0, "type text");
            }
        }
        check(seen == 1U, k_expect[i].name);
    }
}

/* The results file must end with an END line. Part 1 does not replay the rows. */
static void check_results_file(const char *path)
{
    char line[4096];
    char last[8] = "";
    FILE *file = fopen(path, "r");
    check(file != NULL, "fixture results file opens");
    if (file == NULL) {
        return;
    }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        if (line[0] != '\n' && line[0] != '\0') {
            (void)strncpy(last, line, 3);
            last[3] = '\0';
        }
    }
    (void)fclose(file);
    check(strcmp(last, "END") == 0, "fixture results file ends with END");
}

int main(int argc, char **argv)
{
    HMODULE xll;
    OpenFn open_fn;
    Inputs in;
    if (argc < 4) {
        (void)fprintf(stderr, "usage: harness <xll> <fixture results> <fixture folder>\n");
        return 2;
    }
    fill_inputs(&in);
    {
        WCHAR wide[MAX_PATH];
        int length = MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, wide, MAX_PATH);
        check(length > 0, "path converts");
        xll = length > 0 ? LoadLibraryW(wide) : NULL;
    }
    check(xll != NULL, "XLL loads");
    if (xll == NULL) {
        (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
        return 1;
    }
    open_fn = (OpenFn)(void (*)(void))GetProcAddress(xll, "xlAutoOpen");
    check(open_fn != NULL, "xlAutoOpen exported");
    if (open_fn != NULL) {
        check(open_fn() == 1, "xlAutoOpen returns 1");
        check_registration();
        check(g_free_count >= 1U, "xlFree called");
        XLL_UDF_LIST(CALL_S, CALL_P)
    }
    check_results_file(argv[2]);
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
