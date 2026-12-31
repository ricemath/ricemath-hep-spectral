#ifndef RM_XLL_TEST_EVENTS_H
#define RM_XLL_TEST_EVENTS_H

/* Event shape check of the harness: the UDFs agree with tests/fixtures/event_shapes.tsv (read in place,
 * 1024 machine epsilons, as the Rust test does), the uncertainty forms keep the value, and bad input gives an error.
 * This file is part of the harness unit (harness.c includes it); it has no main. */

#define EV_LINE 8192U
#define EV_NUMS 512U
#define EV_EPS 2.220446049250313e-16

/* The numbers of a comma list; returns the count. */
static size_t ev_numbers(const char *text, double *out, size_t cap)
{
    size_t count = 0U;
    const char *cursor = text;
    while (*cursor != '\0' && count < cap) {
        char *end = NULL;
        out[count] = strtod(cursor, &end);
        if (end == cursor) {
            break;
        }
        count++;
        cursor = *end == ',' ? end + 1 : end;
    }
    return count;
}

static XLOPER12 *ev_call_q(XLOPER12 *(*fn)(XLOPER12 *), const double *values, size_t count)
{
    call_reset(&g_call);
    return put_vec(&g_call, values, count) ? fn(g_call.oper[0]) : NULL;
}

static int ev_row_numbers(const XLOPER12 *got, double *out, size_t want)
{
    if (got == NULL || got->xltype != xltypeMulti || (size_t)got->val.array.columns < want) {
        return 0;
    }
    for (size_t i = 0; i < want; i++) {
        out[i] = got->val.array.lparray[i].val.num;
    }
    return 1;
}

/* A scalar value, or the numeric error requested by a fixture row. */
static int ev_scalar(const XLOPER12 *result, double *got, int error)
{
    if (error != 0) {
        return result != NULL && is_error(result, xlerrNum);
    }
    if (result == NULL || result->xltype != xltypeNum) {
        return 0;
    }
    got[0] = result->val.num;
    return 1;
}

/* The values of one fixture row, in the order of the fixture file. */
static int ev_got(HMODULE xll, const char *name, const char *args, double *got, int error)
{
    double mom[EV_NUMS];
    double a[12];
    double b[12];
    XLOPER12 *(*thrust)(XLOPER12 *) = (XLOPER12 * (*)(XLOPER12 *)) (void (*)(void))GetProcAddress(xll, "xll_thrust");
    XLOPER12 *(*sph)(XLOPER12 *) = (XLOPER12 * (*)(XLOPER12 *)) (void (*)(void))GetProcAddress(xll, "xll_sphericity");
    XLOPER12 *(*lin)(XLOPER12 *) = (XLOPER12 * (*)(XLOPER12 *)) (void (*)(void))GetProcAddress(xll, "xll_linear_tensor");
    XLOPER12 *(*iso)(XLOPER12 *, double) =
        (XLOPER12 * (*)(XLOPER12 *, double)) (void (*)(void))GetProcAddress(xll, "xll_event_isotropy");
    const char *semi = strchr(args, ';');
    size_t n;
    if (thrust == NULL || sph == NULL || lin == NULL || iso == NULL) {
        return 0;
    }
    n = ev_numbers(args, mom, EV_NUMS);
    if (strcmp(name, "event_isotropy") == 0 && semi != NULL) {
        const XLOPER12 *r;
        call_reset(&g_call);
        r = put_vec(&g_call, mom, n) ? iso(g_call.oper[0], strtod(semi + 1, NULL)) : NULL;
        return ev_scalar(r, got, error);
    }
    if (strcmp(name, "thrust") == 0) {
        if (error != 0) {
            const XLOPER12 *r = ev_call_q(thrust, mom, n);
            return r != NULL && is_error(r, xlerrNum);
        }
        if (!ev_row_numbers(ev_call_q(thrust, mom, n), a, 12U)) {
            return 0;
        }
        got[0] = a[0];
        got[1] = a[4];
        got[2] = a[8];
        return 1;
    }
    if (error != 0) {
        const XLOPER12 *r = ev_call_q(sph, mom, n);
        int first = r != NULL && is_error(r, xlerrNum);
        r = ev_call_q(lin, mom, n);
        return first != 0 && r != NULL && is_error(r, xlerrNum);
    }
    if (!ev_row_numbers(ev_call_q(sph, mom, n), a, 5U) || !ev_row_numbers(ev_call_q(lin, mom, n), b, 5U)) {
        return 0;
    }
    got[0] = a[0];
    got[1] = a[1];
    got[2] = b[0];
    got[3] = b[1];
    for (size_t i = 0; i < 3U; i++) {
        got[4U + i] = a[2U + i];
        got[7U + i] = b[2U + i];
    }
    return 1;
}

static void ev_replay(HMODULE xll, const char *folder)
{
    static char line[EV_LINE];
    char path[1024];
    size_t rows = 0U;
    FILE *file;
    (void)snprintf(path, sizeof path, "%s/event_shapes.tsv", folder);
    file = fopen(path, "r");
    check(file != NULL, "event shape fixture file opens");
    if (file == NULL) {
        return;
    }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        char *f[5] = {NULL, NULL, NULL, NULL, NULL};
        double want[16];
        double got[16] = {0.0};
        size_t count;
        char *cursor = line;
        int ok = 1;
        if (line[0] == '#' || strncmp(line, "function", 8U) == 0) {
            continue;
        }
        {
            char *eol = strpbrk(line, "\r\n");
            if (eol != NULL) {
                *eol = '\0';
            }
        }
        for (size_t i = 0; i < 5U && cursor != NULL; i++) {
            char *next = strchr(cursor, '\t');
            f[i] = cursor;
            if (next != NULL) {
                *next = '\0';
                next++;
            }
            cursor = next;
        }
        if (f[4] == NULL) {
            continue;
        }
        count = ev_numbers(f[3], want, 16U);
        ok = ev_got(xll, f[0], f[1], got, f[2][0] != '\0');
        for (size_t i = 0; ok != 0 && i < count; i++) {
            ok = fabs(got[i] - want[i]) <= 1024.0 * EV_EPS * strtod(f[4], NULL);
        }
        rows++;
        if (ok == 0) {
            (void)printf("event shape fixture differs: %s\n", f[0]);
        }
        check(ok != 0, f[0]);
    }
    (void)fclose(file);
    check(rows > 10U, "event shape fixture rows were replayed");
}

static void check_events(HMODULE xll, const char *folder)
{
    static const double mom[9] = {1.0, 2.0, 3.0, -1.0, 0.5, 2.0, 0.2, -1.0, 1.0};
    static const double sd[9] = {0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01};
    XLOPER12 *(*thrust)(XLOPER12 *) = (XLOPER12 * (*)(XLOPER12 *)) (void (*)(void))GetProcAddress(xll, "xll_thrust");
    XLOPER12 *(*thrust_u)(XLOPER12 *, XLOPER12 *) =
        (XLOPER12 * (*)(XLOPER12 *, XLOPER12 *)) (void (*)(void))GetProcAddress(xll, "xll_thrust_u");
    XLOPER12 *(*iso)(XLOPER12 *, double) =
        (XLOPER12 * (*)(XLOPER12 *, double)) (void (*)(void))GetProcAddress(xll, "xll_event_isotropy");
    XLOPER12 *(*len)(double) = (XLOPER12 * (*)(double)) (void (*)(void))GetProcAddress(xll, "xll_event_isotropy_work_len");
    const XLOPER12 *got;
    double a[12] = {0.0};
    check(thrust != NULL && thrust_u != NULL && iso != NULL && len != NULL, "event shape UDFs are exported");
    if (thrust == NULL || thrust_u == NULL || iso == NULL || len == NULL) {
        return;
    }
    ev_replay(xll, folder);
    got = ev_call_q(thrust, mom, 9U);
    check(ev_row_numbers(got, a, 12U), "thrust gives 12 numbers");
    call_reset(&g_call);
    check(put_vec(&g_call, mom, 9U) && put_vec(&g_call, sd, 9U), "thrust_u arguments build");
    got = thrust_u(g_call.oper[0], g_call.oper[1]);
    if (got == NULL) {
        check(0, "thrust_u returns a value");
        return;
    }
    check(got->xltype == xltypeMulti && got->val.array.columns == 13, "thrust_u gives 12 values and 1 uncertainty");
    check(bits(got->val.array.lparray[0].val.num) == bits(a[0]), "thrust_u keeps the thrust bits");
    got = len(3.0);
    check(got->xltype == xltypeNum && got->val.num == 6.0, "event_isotropy_work_len is two for each particle");
    call_reset(&g_call);
    check(put_vec(&g_call, mom, 9U), "isotropy arguments build");
    got = iso(g_call.oper[0], 0.0);
    check(is_error(got, xlerrNum) || is_error(got, xlerrValue), "event_isotropy with 0 ring points is an error");
    got = ev_call_q(thrust, mom, 8U);
    check(got->xltype == xltypeErr, "thrust of a part of a vector is an error");
}

#endif
