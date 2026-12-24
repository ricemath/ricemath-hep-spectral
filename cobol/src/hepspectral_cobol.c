/* Shim between GnuCOBOL and the C library of capi/ (header capi/include/ricemath_hep_spectral.h).
 * Every function of the C library takes one argument structure BY VALUE. COBOL cannot pass a
 * structure by value. So each hs_<name> function here takes scalars BY VALUE and arrays BY
 * REFERENCE, and calls rm_hepspectral_<name>. The suffix _f32 means float (COMP-1).
 * The status is the return value. The last argument is the C Detail structure (copybook HSDETAIL). */
#include <stddef.h>
#include <stdint.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_hep_spectral.h"

struct pool {
    void *p[8];
    int n;
};

static void *pool_get(struct pool *P, size_t count, size_t size)
{
    void *r = NULL;
    if (count == 0) {
        count = 1;
    }
    if (P->n < 8 && count <= SIZE_MAX / size) {
        r = calloc(count, size);
        if (r != NULL) {
            P->p[P->n] = r;
            P->n += 1;
        }
    }
    return r;
}

static int32_t pool_done(struct pool *P, int32_t st)
{
    int i;
    for (i = 0; i < P->n; i++) {
        free(P->p[i]);
    }
    return st;
}

static int32_t out_of_memory(Detail *d)
{
    if (d != NULL) {
        memset(d, 0, sizeof *d);
        d->kind = RM_HEPSPECTRAL_INTERNAL;
        memcpy(d->name, "memory", 6);
        memcpy(d->reason, "out of memory", 13);
        d->name_len = 6;
        d->reason_len = 13;
    }
    return RM_HEPSPECTRAL_INTERNAL;
}

#define T double
#define BITS 64
#define SFX
#include "hs_template.h"
#undef T
#undef BITS
#undef SFX

#define T float
#define BITS 32
#define SFX _f32
#include "hs_template.h"
#undef T
#undef BITS
#undef SFX

/* Test helper: read the numbers of a text list. Commas separate them. text has len bytes (COBOL pads
 * with spaces). Returns the count, or -1 when a number is wrong or max is too small. */
int32_t hs_parse_list(const char *text, size_t len, double *out, size_t max)
{
    char buf[64];
    size_t i = 0;
    size_t count = 0;
    while (len > 0 && text[len - 1] == ' ') {
        len -= 1;
    }
    if (len == 0) {
        return 0;
    }
    while (i <= len) {
        size_t start = i;
        char *end = NULL;
        size_t w;
        while (i < len && text[i] != ',') {
            i += 1;
        }
        w = i - start;
        if (w == 0 || w >= sizeof buf || count >= max) {
            return -1;
        }
        memcpy(buf, text + start, w);
        buf[w] = '\0';
        out[count] = strtod(buf, &end);
        if (end == buf || *end != '\0') {
            return -1;
        }
        count += 1;
        i += 1;
    }
    return (int32_t)count;
}

/* Test helpers: exp and sqrt of libm for the callbacks of the tests (COBOL intrinsic functions use
 * decimal arithmetic, which is slow and not the bits of libm). */
void hs_exp(const double *x, double *y)
{
    *y = exp(*x);
}
void hs_sqrt(const double *x, double *y)
{
    *y = sqrt(*x);
}
