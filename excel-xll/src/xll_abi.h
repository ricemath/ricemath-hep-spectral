/* Own declarations of the Excel C API that the XLL uses (64-bit Windows only).
 * The facts come from the public C API reference (see PROVENANCE.md). No SDK file is used. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H

#include <stddef.h>
#include <stdint.h>

#ifndef _WIN64
#error "The XLL is for 64-bit Windows only."
#endif

typedef wchar_t XCHAR; /* 16 bit on Windows */

typedef int32_t RW_T;  /* row count */
typedef int32_t COL_T; /* column count */

struct XLOPER12_T;

/* The value part is a union. Its widest members are 16 bytes on 64-bit Windows:
 * the array member (pointer 8, rows 4, columns 4) and the reference member (pointer 8, sheet id 8). */
typedef struct XLOPER12_T {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct {
            struct XLOPER12_T *lparray;
            RW_T rows;
            COL_T columns;
        } array;
        struct {
            void *lpmref;
            size_t id_sheet;
        } mref;
        unsigned char pad[16];
    } val;
    uint32_t xltype;
} XLOPER12;

/* Derivation: the union is 16 bytes, aligned to 8. The type member (4 bytes) follows at offset 16.
 * The structure is aligned to 8, so 4 bytes of padding make 24 bytes in all. */
_Static_assert(sizeof(XLOPER12) == 24, "XLOPER12 is 24 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 16, "xltype is at offset 16");
_Static_assert(sizeof(XCHAR) == 2, "XCHAR is 16 bit");

/* Type codes. */
enum {
    xltypeNum = 0x0001,
    xltypeStr = 0x0002,
    xltypeBool = 0x0004,
    xltypeRef = 0x0008,
    xltypeErr = 0x0010,
    xltypeFlow = 0x0020,
    xltypeMulti = 0x0040,
    xltypeMissing = 0x0080,
    xltypeNil = 0x0100,
    xltypeSRef = 0x0400,
    xltypeInt = 0x0800,
    xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000
};

/* Error codes of a cell. */
enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

/* Return codes of Excel12v. */
enum { xlretSuccess = 0, xlretAbort = 1, xlretInvXlfn = 2, xlretInvCount = 4, xlretInvXloper = 8, xlretStackOvfl = 16, xlretFailed = 32 };

/* Function numbers. The special numbers have the bit xlSpecial set. */
enum {
    xlSpecial = 0x4000,
    xlfRegister = 149,
    xlFree = 0 | xlSpecial,
    xlCoerce = 2 | xlSpecial,
    xlGetName = 9 | xlSpecial
};

/* Callback of Excel: int Excel12v(int function, XLOPER12 *result, int count, XLOPER12 **arguments). */
typedef int(__stdcall *MdCallBack12Fn)(int, int, XLOPER12 **, XLOPER12 *);

#endif
