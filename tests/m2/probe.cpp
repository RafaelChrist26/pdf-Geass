// Feasibility probe only: PDF bytes in, one possible incremental revision out.
#include <fpdf_annot.h>
#include <fpdf_save.h>
#include <cstdio>
#include <iterator>
#include <iostream>
#include <vector>
#include <string>
#include <utility>
#ifdef _WIN32
#include <io.h>
#include <fcntl.h>
#endif

static void report_types(FPDF_PAGE page) {
    const std::pair<const char*, FPDF_ANNOTATION_SUBTYPE> types[] = {
        {"Highlight", FPDF_ANNOT_HIGHLIGHT}, {"Underline", FPDF_ANNOT_UNDERLINE},
        {"StrikeOut", FPDF_ANNOT_STRIKEOUT}, {"Text", FPDF_ANNOT_TEXT},
        {"FreeText", FPDF_ANNOT_FREETEXT}, {"Line", FPDF_ANNOT_LINE},
        {"Square", FPDF_ANNOT_SQUARE}, {"Circle", FPDF_ANNOT_CIRCLE},
        {"Polygon", FPDF_ANNOT_POLYGON}, {"Ink", FPDF_ANNOT_INK}
    };
    std::cout << std::boolalpha << '{';
    bool first = true;
    for (auto [name, type] : types) {
        auto a = FPDFPage_CreateAnnot(page, type);
        std::cout << (first ? "" : ",") << '"' << name << "\":{\"declared\":"
                  << bool(FPDFAnnot_IsSupportedSubtype(type)) << ",\"created\":" << bool(a)
                  << ",\"exact\":" << (a && FPDFAnnot_GetSubtype(a) == type) << '}';
        if (a) FPDFPage_CloseAnnot(a);
        first = false;
    }
    std::cout << "}\n";
}

int main(int argc, char** argv) {
#ifdef _WIN32
    _setmode(_fileno(stdin), _O_BINARY);
    _setmode(_fileno(stdout), _O_BINARY);
#endif
    std::vector<char> input{std::istreambuf_iterator<char>(std::cin), {}};
    FPDF_InitLibrary();
    auto doc = FPDF_LoadMemDocument64(input.data(), input.size(), nullptr);
    auto page = doc ? FPDF_LoadPage(doc, 0) : nullptr;
    if (argc == 2 && std::string(argv[1]) == "--types" && page) {
        report_types(page);
        FPDF_ClosePage(page);
        FPDF_CloseDocument(doc);
        FPDF_DestroyLibrary();
        return 0;
    }
    auto note = page ? FPDFPage_CreateAnnot(page, FPDF_ANNOT_TEXT) : nullptr;
    FS_RECTF bounds{20, 200, 36, 184};
    const unsigned short contents[] = {'M','2',' ','p','r','o','b','e',0};
    bool ok = note && FPDFAnnot_SetRect(note, &bounds) &&
              FPDFAnnot_SetStringValue(note, "Contents", contents);
    if (note) FPDFPage_CloseAnnot(note);
    if (page) FPDF_ClosePage(page);
    FPDF_FILEWRITE sink{1, [](FPDF_FILEWRITE*, const void* data, unsigned long n) -> int {
        return std::fwrite(data, 1, n, stdout) == n;
    }};
    ok = ok && FPDF_SaveAsCopy(doc, &sink, FPDF_INCREMENTAL) && std::fflush(stdout) == 0;
    if (doc) FPDF_CloseDocument(doc);
    FPDF_DestroyLibrary();
    return ok ? 0 : 1;
}
