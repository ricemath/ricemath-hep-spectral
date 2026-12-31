#ifndef RM_XLL_TEST_REPLAY_H
#define RM_XLL_TEST_REPLAY_H

/* Replay of the fixture results through the UDFs of the XLL. The harness includes this file: it is one unit
 * with harness.c, because the gate compiles the harness as one file. The harness defines check(), bits(),
 * is_error() and invoke() before the include.
 * Line format: see docs/c-api.md, section "Fixture results file". Only f64 lines are replayed. */
#include <math.h>
#include <stdlib.h>

#define RP_LINE 65536U
#define RP_TOKENS 8192U
#define RP_POOL 8192U
#define RP_ARGS 8U
#define RP_SHOW 10U
#define RP_FIELDS 8U
#define RP_TAU 6.283185307179586

/* The arguments of one UDF call: numbers for B, XLOPER12 for Q. */
typedef struct Call {
    double num[RP_ARGS];
    XLOPER12 *oper[RP_ARGS];
    XLOPER12 holder[RP_ARGS];
    XLOPER12 cells[RP_POOL];
    size_t used;
    size_t arg;
} Call;

static Call g_call;

static void call_reset(Call *call)
{
    call->used = 0U;
    call->arg = 0U;
}

static int put_num(Call *call, double value)
{
    if (call->arg >= RP_ARGS) {
        return 0;
    }
    call->num[call->arg] = value;
    call->oper[call->arg] = NULL;
    call->arg++;
    return 1;
}

/* A one-row array argument. */
static int put_vec(Call *call, const double *values, size_t count)
{
    XLOPER12 *holder;
    if (call->arg >= RP_ARGS || count == 0U || count > RP_POOL - call->used) {
        return 0;
    }
    for (size_t i = 0; i < count; i++) {
        call->cells[call->used + i].xltype = xltypeNum;
        call->cells[call->used + i].val.num = values[i];
    }
    holder = &call->holder[call->arg];
    holder->xltype = xltypeMulti;
    holder->val.array.lparray = &call->cells[call->used];
    holder->val.array.rows = 1;
    holder->val.array.columns = (COL_T)count;
    call->used += count;
    call->oper[call->arg] = holder;
    call->num[call->arg] = 0.0;
    call->arg++;
    return 1;
}

/* Calls of a UDF by its type text. A UDF takes doubles (B) and XLOPER12 pointers (Q) by position. */
#define ARGQ(k) (a->oper[k])
#define ARGB(k) (a->num[k])
#define XLL_SHAPES(X) \
    X(Q, (XLOPER12 *), ARGQ(0)) \
    X(QB, (XLOPER12 *, double), ARGQ(0), ARGB(1)) \
    X(BQ, (double, XLOPER12 *), ARGB(0), ARGQ(1)) \
    X(BQQ, (double, XLOPER12 *, XLOPER12 *), ARGB(0), ARGQ(1), ARGQ(2)) \
    X(BB, (double, double), ARGB(0), ARGB(1)) \
    X(BBB, (double, double, double), ARGB(0), ARGB(1), ARGB(2)) \
    X(BQB, (double, XLOPER12 *, double), ARGB(0), ARGQ(1), ARGB(2)) \
    X(BQBB, (double, XLOPER12 *, double, double), ARGB(0), ARGQ(1), ARGB(2), ARGB(3)) \
    X(BQBQBBB, (double, XLOPER12 *, double, XLOPER12 *, double, double, double), ARGB(0), ARGQ(1), ARGB(2), \
      ARGQ(3), ARGB(4), ARGB(5), ARGB(6)) \
    X(QQ, (XLOPER12 *, XLOPER12 *), ARGQ(0), ARGQ(1)) \
    X(QQQ, (XLOPER12 *, XLOPER12 *, XLOPER12 *), ARGQ(0), ARGQ(1), ARGQ(2)) \
    X(QQQQ, (XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), ARGQ(0), ARGQ(1), ARGQ(2), ARGQ(3)) \
    X(QQB, (XLOPER12 *, XLOPER12 *, double), ARGQ(0), ARGQ(1), ARGB(2)) \
    X(QQBB, (XLOPER12 *, XLOPER12 *, double, double), ARGQ(0), ARGQ(1), ARGB(2), ARGB(3)) \
    X(QBBBB, (XLOPER12 *, double, double, double, double), ARGQ(0), ARGB(1), ARGB(2), ARGB(3), ARGB(4)) \
    X(QQBBBBB, (XLOPER12 *, XLOPER12 *, double, double, double, double, double), ARGQ(0), ARGQ(1), ARGB(2), \
      ARGB(3), ARGB(4), ARGB(5), ARGB(6)) \
    X(QQQBBB, (XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double), ARGQ(0), ARGQ(1), ARGQ(2), ARGB(3), \
      ARGB(4), ARGB(5)) \
    X(QQQQBB, (XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double), ARGQ(0), ARGQ(1), ARGQ(2), \
      ARGQ(3), ARGB(4), ARGB(5)) \
    X(QQQQQBBB, (XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double), ARGQ(0), \
      ARGQ(1), ARGQ(2), ARGQ(3), ARGQ(4), ARGB(5), ARGB(6), ARGB(7))

#define SHAPE_FN(name, ptypes, ...) \
    static XLOPER12 *shape_##name(void (*fn)(void), Call *a) \
    { \
        return ((XLOPER12 * (*)ptypes) fn)(__VA_ARGS__); \
    }
XLL_SHAPES(SHAPE_FN)

typedef struct Shape {
    const char *types;
    XLOPER12 *(*call)(void (*)(void), Call *);
} Shape;

#define SHAPE_ROW(name, ptypes, ...) {#name "$", shape_##name},
static const Shape k_shapes[] = {XLL_SHAPES(SHAPE_ROW)};

/* The result of a UDF call; NULL when the type text is unknown. */
static XLOPER12 *invoke(void (*fn)(void), const char *types, Call *call)
{
    for (size_t i = 0; i < sizeof k_shapes / sizeof k_shapes[0]; i++) {
        if (strcmp(k_shapes[i].types, types) == 0) {
            return k_shapes[i].call(fn, call);
        }
    }
    return NULL;
}

static double from_bits(uint64_t value)
{
    double out;
    memcpy(&out, &value, sizeof out);
    return out;
}

/* The tokens of one field: kind h (16 hex digits), i (integer), n (slice length), t (text). */
typedef struct Tokens {
    uint64_t value[RP_TOKENS];
    char kind[RP_TOKENS];
    size_t count;
} Tokens;

static Tokens g_args;
static Tokens g_want;
static double g_tmp[RP_TOKENS];

static int parse_token(const char *text, char *kind, uint64_t *value)
{
    char *end = NULL;
    if (text[0] == 't') {
        /* A text: its bytes as hexadecimal digits. No UDF takes a text, so only the form is checked. */
        *kind = 't';
        *value = 0U;
        return strspn(text + 1, "0123456789abcdef") == strlen(text + 1);
    }
    if (text[0] == 'i' || text[0] == 'n') {
        *kind = text[0];
        *value = strtoull(text + 1, &end, 10);
    } else {
        *kind = 'h';
        *value = strtoull(text, &end, 16);
    }
    return end != NULL && end != text && *end == '\0';
}

/* Splits a field in place. A "-" field has no token. */
static int tokenize(char *field, Tokens *out)
{
    char *item = field;
    out->count = 0U;
    if (strcmp(field, "-") == 0) {
        return 1;
    }
    while (item != NULL) {
        char *next = strchr(item, ',');
        if (next != NULL) {
            *next = '\0';
            next++;
        }
        if (out->count >= RP_TOKENS || !parse_token(item, &out->kind[out->count], &out->value[out->count])) {
            return 0;
        }
        out->count++;
        item = next;
    }
    return 1;
}

typedef struct Cursor {
    const Tokens *tokens;
    size_t pos;
    int bad;
} Cursor;

static const uint64_t *cur_take(Cursor *cursor, char kind)
{
    if (cursor->bad || cursor->pos >= cursor->tokens->count || cursor->tokens->kind[cursor->pos] != kind) {
        cursor->bad = 1;
        return NULL;
    }
    cursor->pos++;
    return &cursor->tokens->value[cursor->pos - 1U];
}

static double cur_f(Cursor *cursor)
{
    const uint64_t *token = cur_take(cursor, 'h');
    return token != NULL ? from_bits(*token) : 0.0;
}

static size_t cur_i(Cursor *cursor)
{
    const uint64_t *token = cur_take(cursor, 'i');
    return token != NULL ? (size_t)*token : 0U;
}

/* A slice: its length, then its numbers, into g_tmp. Returns the length. */
static size_t cur_slice(Cursor *cursor, double *out)
{
    const uint64_t *token = cur_take(cursor, 'n');
    size_t count = token != NULL ? (size_t)*token : 0U;
    if (count > RP_TOKENS) {
        cursor->bad = 1;
        return 0U;
    }
    for (size_t i = 0; i < count; i++) {
        out[i] = cur_f(cursor);
    }
    return count;
}

/* Builders: the arguments of the UDF from the tokens of the line. want is the count of results. */
typedef int (*Build)(Call *call, Cursor *cursor, size_t want);

static int build_fox_wolfram(Call *call, Cursor *cursor, size_t want)
{
    const size_t count = cur_slice(cursor, g_tmp);
    return !cursor->bad && put_vec(call, g_tmp, count) && put_num(call, (double)want);
}

static int build_smear(Call *call, Cursor *cursor, size_t want)
{
    const double step = cur_f(cursor);
    const double resolution = cur_f(cursor);
    const size_t count = cur_slice(cursor, g_tmp);
    size_t scratch = 0U;
    SmearScratchLen64 args = {count, step, resolution, &scratch};
    Detail detail;
    if (cursor->bad || rm_hepspectral_smear_scratch_len(args, &detail) != RM_HEPSPECTRAL_OK) {
        return 0;
    }
    return put_vec(call, g_tmp, count) && put_num(call, step) && put_num(call, resolution) &&
           put_num(call, (double)want) && put_num(call, (double)scratch);
}

static int build_compound(Call *call, Cursor *cursor, size_t want)
{
    const double mean = cur_f(cursor);
    const size_t count = cur_slice(cursor, g_tmp);
    const size_t length = cur_i(cursor);
    size_t scratch = 0U;
    CompoundPoissonScratchLen64 args = {length, count, &scratch};
    Detail detail;
    if (cursor->bad || length != want || rm_hepspectral_compound_poisson_scratch_len(args, &detail) != RM_HEPSPECTRAL_OK) {
        return 0;
    }
    return put_num(call, mean) && put_vec(call, g_tmp, count) && put_num(call, (double)length) &&
           put_num(call, (double)scratch);
}

static int build_wiener(Call *call, Cursor *cursor, size_t want)
{
    size_t count = 0U;
    for (size_t k = 0; k < 4U; k++) {
        count = cur_slice(cursor, g_tmp);
        if (cursor->bad || !put_vec(call, g_tmp, count)) {
            return 0;
        }
    }
    return count == want && put_num(call, (double)want) && put_num(call, 6.0 * (double)want);
}

static int build_optimal(Call *call, Cursor *cursor, size_t want)
{
    size_t count = 0U;
    size_t last = 0U;
    for (size_t k = 0; k < 3U; k++) {
        last = cur_slice(cursor, g_tmp);
        count = k == 0U ? last : count;
        if (cursor->bad || !put_vec(call, g_tmp, last)) {
            return 0;
        }
    }
    return last == count * count && want == 2U * count + 2U && put_num(call, (double)count) &&
           put_num(call, (double)count) && put_num(call, (double)(count * count + 2U * count));
}

static int build_jet(Call *call, Cursor *cursor, size_t want)
{
    double shape[2];
    double kernel_shape[2];
    shape[0] = (double)cur_i(cursor);
    shape[1] = (double)cur_i(cursor);
    if (cursor->bad || !put_vec(call, g_tmp, cur_slice(cursor, g_tmp)) || !put_vec(call, shape, 2U)) {
        return 0;
    }
    kernel_shape[0] = (double)cur_i(cursor);
    kernel_shape[1] = (double)cur_i(cursor);
    if (cursor->bad || !put_vec(call, g_tmp, cur_slice(cursor, g_tmp)) || !put_vec(call, kernel_shape, 2U)) {
        return 0;
    }
    return put_num(call, (double)want) && put_num(call, shape[1]);
}

/* The fixture value is the true tune; the turns are a cosine of that tune. */
static int build_beam_tune(Call *call, Cursor *cursor, size_t want)
{
    const size_t turns = cur_i(cursor);
    const double phase = cur_f(cursor);
    const double tune = cur_f(cursor);
    if (cursor->bad || want != 1U || turns == 0U || turns > RP_TOKENS) {
        return 0;
    }
    for (size_t j = 0; j < turns; j++) {
        g_tmp[j] = cos(RP_TAU * (tune * (double)j + phase));
    }
    return put_vec(call, g_tmp, turns) && put_num(call, (double)turns);
}

/* Langaus: the fixture has location 0 and width 1. The UDF takes x and one row of parameters. */
static int build_langaus(Call *call, Cursor *cursor, size_t want)
{
    const double x = cur_f(cursor);
    const double parameters[3] = {0.0, 1.0, cur_f(cursor)};
    (void)want;
    return !cursor->bad && put_num(call, x) && put_vec(call, parameters, 3U);
}

typedef struct Handler {
    const char *name;
    const char *procedure;
    const char *types;
    Build build;
    size_t skip;
    size_t count;
} Handler;

static const Handler k_handlers[] = {
    {"fox_wolfram", "xll_fox_wolfram", "QB$", build_fox_wolfram, 0U, 0U},
    {"smear", "xll_smear", "QBBBB$", build_smear, 0U, 0U},
    {"compound_poisson", "xll_compound_poisson", "BQBB$", build_compound, 0U, 0U},
    {"wiener_deconvolve", "xll_wiener_deconvolve", "QQQQBB$", build_wiener, 0U, 0U},
    {"optimal_filter", "xll_optimal_filter", "QQQBBB$", build_optimal, 0U, 0U},
    {"jet_image_filter", "xll_jet_image_filter", "QQQQBB$", build_jet, 0U, 0U},
    {"beam_tune", "xll_beam_tune", "QB$", build_beam_tune, 0U, 0U},
    {"langaus", "xll_langaus_pdf", "BQ$", build_langaus, 0U, 1U},
    {"langaus", "xll_langaus_cdf", "BQ$", build_langaus, 1U, 1U},
};

typedef struct Stats {
    size_t lines;
    size_t replayed;
    size_t not_registered;
    size_t other_type;
    size_t differences;
    size_t end_count;
    int has_end;
} Stats;

static int same_result(const XLOPER12 *got, const uint64_t *want, size_t count)
{
    if (count == 1U && got->xltype == xltypeNum) {
        return bits(got->val.num) == want[0];
    }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || (size_t)got->val.array.columns != count) {
        return 0;
    }
    for (size_t i = 0; i < count; i++) {
        if ((got->val.array.lparray[i].xltype & 0xfffU) != xltypeNum || bits(got->val.array.lparray[i].val.num) != want[i]) {
            return 0;
        }
    }
    return 1;
}

static void note_difference(Stats *stats, const char *id, const char *why)
{
    stats->differences++;
    if (stats->differences <= RP_SHOW) {
        (void)printf("replay difference: %s: %s\n", id, why);
    }
}

/* Runs one handler on one R line. The fields are split already. */
static void replay_one(HMODULE xll, const Handler *handler, char **fields, Stats *stats)
{
    void (*udf)(void) = (void (*)(void))GetProcAddress(xll, handler->procedure);
    Cursor cursor = {&g_args, 0U, 0};
    const size_t status = (size_t)strtoul(fields[6], NULL, 10);
    const size_t count = handler->count != 0U ? handler->count : g_want.count;
    uint64_t want[RP_TOKENS] = {0U};
    const XLOPER12 *got;
    if (udf == NULL) {
        stats->not_registered++;
        return;
    }
    stats->replayed++;
    call_reset(&g_call);
    if (!handler->build(&g_call, &cursor, g_want.count)) {
        note_difference(stats, fields[3], "arguments do not build");
        return;
    }
    got = invoke(udf, handler->types, &g_call);
    if (status != 0U) {
        if (!is_error(got, status == 1U ? xlerrNum : xlerrValue)) {
            note_difference(stats, fields[3], "error status is not mapped");
        }
        return;
    }
    for (size_t i = 0; i < count; i++) {
        want[i] = g_want.value[handler->skip + i];
    }
    if (!same_result(got, want, count)) {
        note_difference(stats, fields[3], "result bits differ");
    }
}

static int split_fields(char *line, char **fields)
{
    size_t n = 0U;
    char *item = line;
    while (item != NULL && n < RP_FIELDS) {
        char *next = strchr(item, '\t');
        if (next != NULL) {
            *next = '\0';
            next++;
        }
        fields[n] = item;
        n++;
        item = next;
    }
    return n == RP_FIELDS;
}

static void replay_line(HMODULE xll, char *line, Stats *stats)
{
    char *fields[RP_FIELDS];
    char *colon;
    size_t handled = 0U;
    {
        char *eol = strpbrk(line, "\r\n");
        if (eol != NULL) {
            *eol = '\0';
        }
    }
    if (strncmp(line, "END", 3) == 0) {
        stats->has_end = 1;
        stats->end_count = (size_t)strtoul(line + 3, NULL, 10);
        return;
    }
    if (line[0] != 'R' || !split_fields(line, fields) || strcmp(fields[1], "f64") != 0) {
        stats->other_type++;
        return;
    }
    stats->lines++;
    colon = strchr(fields[3], ':');
    if (colon != NULL) {
        *colon = '\0';
    }
    if (!tokenize(fields[4], &g_args) || !tokenize(fields[5], &g_want)) {
        note_difference(stats, fields[3], "line does not parse");
        return;
    }
    for (size_t i = 0; i < sizeof k_handlers / sizeof k_handlers[0]; i++) {
        if (strcmp(k_handlers[i].name, fields[3]) == 0) {
            replay_one(xll, &k_handlers[i], fields, stats);
            handled++;
        }
    }
    if (handled == 0U) {
        stats->not_registered++;
    }
}

/* Replays every R line. A missing file fails. Functions with no UDF yet are counted, not failed. */
static void replay_results(HMODULE xll, const char *path)
{
    static char line[RP_LINE];
    Stats stats = {0U, 0U, 0U, 0U, 0U, 0U, 0};
    FILE *file = fopen(path, "r");
    check(file != NULL, "fixture results file opens");
    if (file == NULL) {
        return;
    }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        replay_line(xll, line, &stats);
    }
    (void)fclose(file);
    (void)printf("replay: %llu R lines, %llu UDF calls replayed, %llu lines or calls without a registered UDF, "
                 "%llu lines of other types, %llu differences\n",
                 (unsigned long long)stats.lines, (unsigned long long)stats.replayed,
                 (unsigned long long)stats.not_registered, (unsigned long long)stats.other_type,
                 (unsigned long long)stats.differences);
    check(stats.has_end, "fixture results file ends with END");
    check(stats.end_count == stats.lines + stats.other_type, "END count equals the R lines");
    check(stats.replayed > 0U, "some lines are replayed");
    check(stats.differences == 0U, "replay has no difference");
}

#endif
