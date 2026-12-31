#ifndef RM_XLL_TEST_DOCS_H
#define RM_XLL_TEST_DOCS_H

/* Document check of the harness: the example block and the function list of docs/excel-xll.md must equal the XLL.
 * This file is part of the harness unit (harness.c includes it); it has no main. */

#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_CAP 262144U
#define DOC_LINES 8U
#define DOC_LINE_CAP 160U

static char g_doc_text[DOC_CAP];

static int doc_load(void)
{
    FILE *file = fopen(DOC_PATH, "rb");
    size_t length;
    if (file == NULL) {
        return 0;
    }
    length = fread(g_doc_text, 1U, DOC_CAP - 1U, file);
    (void)fclose(file);
    g_doc_text[length] = '\0';
    return 1;
}

static void doc_format_number(char *out, size_t cap, const char *label, const XLOPER12 *got)
{
    if (got->xltype == xltypeNum) {
        (void)snprintf(out, cap, "%s = %.12g", label, got->val.num);
    } else if (is_error(got, xlerrNum)) {
        (void)snprintf(out, cap, "%s = #NUM!", label);
    } else {
        (void)snprintf(out, cap, "%s = other", label);
    }
}

/* The example lines: three UDFs of different modules and one error case. */
static size_t doc_example(HMODULE xll, Inputs *in, char lines[DOC_LINES][DOC_LINE_CAP])
{
    ScalarUdf pdf = (ScalarUdf)(void (*)(void))GetProcAddress(xll, "xll_langaus_pdf");
    NumUdf3 smear_len = (NumUdf3)(void (*)(void))GetProcAddress(xll, "xll_smear_scratch_len");
    NumUdf2 poisson_len = (NumUdf2)(void (*)(void))GetProcAddress(xll, "xll_compound_poisson_scratch_len");
    if (pdf == NULL || smear_len == NULL || poisson_len == NULL) {
        return 0U;
    }
    doc_format_number(lines[0], DOC_LINE_CAP, "=HEPSPECTRAL.LANGAUS_PDF(0.5, {0,1,0.5})", pdf(k_x, &in->valid_p));
    doc_format_number(lines[1], DOC_LINE_CAP, "=HEPSPECTRAL.SMEAR_SCRATCH_LEN(16, 0.5, 0.25)",
                      smear_len(16.0, 0.5, 0.25));
    doc_format_number(lines[2], DOC_LINE_CAP, "=HEPSPECTRAL.COMPOUND_POISSON_SCRATCH_LEN(16, 4)",
                      poisson_len(16.0, 4.0));
    doc_format_number(lines[3], DOC_LINE_CAP, "=HEPSPECTRAL.LANGAUS_PDF(0.5, {0,0,0.5})", pdf(k_x, &in->bad_p));
    return 4U;
}

static void doc_compare_example(const char *lines, size_t count)
{
    const char *cursor = strstr(g_doc_text, DOC_MARKER);
    int same = 1;
    check(cursor != NULL, "document has the example marker");
    if (cursor == NULL) {
        return;
    }
    cursor = strstr(cursor, "```text\n");
    check(cursor != NULL, "document has the text block after the marker");
    if (cursor == NULL) {
        return;
    }
    cursor += strlen("```text\n");
    for (size_t i = 0; i < count && same; i++) {
        const char *end = strchr(cursor, '\n');
        size_t length = end == NULL ? strlen(cursor) : (size_t)(end - cursor);
        if (length != strlen(&lines[i * DOC_LINE_CAP]) ||
            strncmp(cursor, &lines[i * DOC_LINE_CAP], length) != 0) {
            char found[DOC_LINE_CAP];
            size_t keep = length < DOC_LINE_CAP - 1U ? length : DOC_LINE_CAP - 1U;
            memcpy(found, cursor, keep);
            found[keep] = '\0';
            (void)printf("document example line %u differs\n  document: %s\n  XLL:      %s\n", (unsigned)(i + 1U),
                         found, &lines[i * DOC_LINE_CAP]);
            same = 0;
        } else {
            cursor += length + (end == NULL ? 0U : 1U);
        }
    }
    check(same, "document example equals the XLL output");
}

static void doc_check_ids(void)
{
    for (size_t i = 0; i < g_reg_count; i++) {
        const char *id = strchr(g_reg[i].name, '.');
        char needle[TEXT_CAP];
        id = id == NULL ? g_reg[i].name : id + 1;
        (void)snprintf(needle, sizeof needle, "`%s`", id);
        if (strstr(g_doc_text, needle) == NULL) {
            (void)printf("document does not name the Excel id %s\n", id);
        }
        check(strstr(g_doc_text, needle) != NULL, id);
    }
}

static void check_document(HMODULE xll, Inputs *in)
{
    char lines[DOC_LINES][DOC_LINE_CAP];
    size_t count;
    check(doc_load(), "docs/excel-xll.md can be read");
    if (g_doc_text[0] == '\0') {
        return;
    }
    count = doc_example(xll, in, lines);
    check(count > 0U, "example UDFs are exported");
    if (count > 0U) {
        for (size_t i = 0; i < count; i++) {
            (void)printf("example: %s\n", lines[i]);
        }
        doc_compare_example(&lines[0][0], count);
    }
    doc_check_ids();
}

#endif
