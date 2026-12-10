// Read resolved annotation objects through Poppler, independently of lopdf/PDF.js.
#include <PDFDoc.h>
#include <GlobalParams.h>
#include <Annot.h>
#include <goo/GooString.h>
#include <iostream>
#include <memory>
#include <iomanip>
static const std::string& bytes(const std::string& s) { return s; }
static const std::string& bytes(const GooString* s) { return s->toStr(); }
static void numbers(const Object& a) {
    std::cout << '[';
    for(int i=0; a.isArray() && i<a.arrayGetLength(); ++i) {
        auto n=a.arrayGet(i,0);
        if(i) std::cout << ',';
        if(n.isArray()) numbers(n); else std::cout << n.getNum();
    }
    std::cout << ']';
}
#ifdef IG_DIAGNOSTIC_WIDE
int wmain(int argc,wchar_t** argv) {
#else
int main(int argc,char** argv) {
#endif
    if(argc!=2 && argc!=3) return 2;
    globalParams=std::make_unique<GlobalParams>();
#ifdef IG_DIAGNOSTIC_WIDE
    PDFDoc doc(argv[1], static_cast<int>(std::wstring(argv[1]).size()));
#else
    PDFDoc doc(std::make_unique<GooString>(argv[1]));
#endif
    if(!doc.isOk()) return 1;
    int n=argc==3?std::stoi(argv[2]):1;
    if(n<1 || n>doc.getNumPages()) return 2;
    auto annots=doc.getPage(n)->getAnnots();
    std::cout << '[';
    bool first=true;
    for(const auto& a:annots->getAnnots()) {
        const auto& obj=a->getAnnotObj();
        auto type=obj.dictLookup("Subtype");
        if(type.isName("Popup")) continue;
        if(!first) std::cout << ',';
        first=false;
        auto ap=obj.dictLookup("AP");
        std::cout << "{\"type\":\"" << type.getName() << "\",\"ap\":"
            << (ap.isDict() && ap.dictLookup("N").isStream()?"true":"false");
        auto contents=obj.dictLookup("Contents");
        if(type.isName("FreeText") && contents.isString()) {
            const auto& s=bytes(contents.getString());
            if(s.size()>=2 && (unsigned char)s[0]==254 && (unsigned char)s[1]==255) {
                std::cout << ",\"text\":\"";
                for(size_t i=2;i+1<s.size();i+=2) std::cout << "\\u" << std::hex << std::setw(4) << std::setfill('0') << ((unsigned char)s[i]*256+(unsigned char)s[i+1]);
                std::cout << std::dec << '"';
            }
        }
        for(auto key:{"Rect","L","Vertices","QuadPoints","InkList"}){
            auto value=obj.dictLookup(key);
            if(value.isArray()){std::cout << ",\"" << key << "\":";numbers(value);}
        }
        std::cout << '}';
    }
    std::cout << "]\n";
    return 0;
}
