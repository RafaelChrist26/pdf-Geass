#include <fpdfview.h>
#include <fpdf_text.h>
#include <fpdf_signature.h>
#include <fpdf_edit.h>
#include <cmath>
#include <iomanip>
#include <algorithm>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif

static bool search(FPDF_DOCUMENT doc, int n, std::istringstream& s) {
    std::vector<unsigned short> query;
    int unit;
    while (s >> unit) {
        if (unit<=0 || unit>65535 || query.size()>=256) return false;
        query.push_back(static_cast<unsigned short>(unit));
    }
    if (query.empty()) return false;
    query.push_back(0);
    auto page=FPDF_LoadPage(doc,n);
    if (!page) return false;
    auto text=FPDFText_LoadPage(page);
    auto find=text ? FPDFText_FindStart(text,query.data(),0,0) : nullptr;
    std::ostringstream result;
    result << "[";
    int hits=0;
    bool geometry_ok=true;
    while (find && FPDFText_FindNext(find)) {
        if (++hits>4096) break;
        int count=FPDFText_CountRects(text,FPDFText_GetSchResultIndex(find),FPDFText_GetSchCount(find));
        result << (hits==1 ? "[" : ",[");
        for(int i=0;i<count;i++) {
            double l,t,r,b;
            if (!FPDFText_GetRect(text,i,&l,&t,&r,&b)) { geometry_ok=false; break; }
            int x,y,u,v;
            // Use the renderer's crop/rotation transform, normalized to the viewport.
            if (!FPDF_PageToDevice(page,0,0,100000,100000,0,l,t,&x,&y) ||
                !FPDF_PageToDevice(page,0,0,100000,100000,0,r,b,&u,&v)) {
                geometry_ok=false; break;
            }
            if(i) result << ",";
            result << "[" << std::min(x,u)/1e5 << "," << std::min(y,v)/1e5 << ","
                   << std::max(x,u)/1e5 << "," << std::max(y,v)/1e5 << "]";
        }
        result << "]";
        if(!geometry_ok) break;
        if(result.tellp()>2000000) { hits=4097; break; }
    }
    if(find) FPDFText_FindClose(find);
    if(text) FPDFText_ClosePage(text);
    FPDF_ClosePage(page);
    if(!geometry_ok || hits>4096) return false;
    std::cout << result.str() << "]\n";
    return true;
}

// RGB export in post-rotation display space. The unmasked bitmap never leaves
// this process when redaction rectangles were requested.
static bool pixels(FPDF_DOCUMENT doc,int n,std::istringstream& args){
    std::vector<double> rects;double v;
    while(args>>v){if(!std::isfinite(v)||v<0||v>1||rects.size()>=4096)return false;rects.push_back(v);}
    if(!args.eof()||rects.size()%4)return false;
    for(size_t i=0;i<rects.size();i+=4)if(rects[i]>=rects[i+2]||rects[i+1]>=rects[i+3])return false;
    FS_SIZEF size{};if(!FPDF_GetPageSizeByIndexF(doc,n,&size)||!std::isfinite(size.width)||!std::isfinite(size.height)||size.width<=0||size.height<=0||size.width>8192||size.height>8192)return false;
    const int w=std::ceil(size.width*2),h=std::ceil(size.height*2);
    if(static_cast<long long>(w)*h>24*1024*1024)return false;
    auto page=FPDF_LoadPage(doc,n);if(!page)return false;
    auto bitmap=FPDFBitmap_Create(w,h,0);
    if(!bitmap){FPDF_ClosePage(page);return false;}
    if(!FPDFBitmap_FillRect(bitmap,0,0,w,h,0xffffffff)){FPDFBitmap_Destroy(bitmap);FPDF_ClosePage(page);return false;}
    FPDF_RenderPageBitmap(bitmap,page,0,0,w,h,0,FPDF_ANNOT|FPDF_REVERSE_BYTE_ORDER);
    for(size_t i=0;i<rects.size();i+=4){
        int x=std::floor(w*rects[i]),y=std::floor(h*rects[i+1]);
        if(!FPDFBitmap_FillRect(bitmap,x,y,static_cast<int>(std::ceil(w*rects[i+2]))-x,static_cast<int>(std::ceil(h*rects[i+3]))-y,0xff000000)){
            FPDFBitmap_Destroy(bitmap);FPDF_ClosePage(page);return false;
        }
    }
    std::cout<<'['<<w<<','<<h<<','<<std::setprecision(9)<<size.width<<','<<size.height<<"]\n";
    auto buf=static_cast<const char*>(FPDFBitmap_GetBuffer(bitmap));std::vector<char> row(w*3);
    for(int y=0;y<h;y++){auto p=buf+y*FPDFBitmap_GetStride(bitmap);for(int x=0;x<w;x++)std::copy_n(p+x*4,3,&row[x*3]);std::cout.write(row.data(),row.size());}
    FPDFBitmap_Destroy(bitmap);FPDF_ClosePage(page);return true;
}

static bool request(FPDF_DOCUMENT doc, const std::string& line) {
    std::istringstream s(line);
    std::string op;
    int n;
    if (!(s >> op >> n) || n < 0 || n >= FPDF_GetPageCount(doc)) return false;
    if(op=="text"){
        auto page=FPDF_LoadPage(doc,n);if(!page)return false;
        auto text=FPDFText_LoadPage(page);int count=text?FPDFText_CountChars(text):-1;
        std::vector<unsigned short> units;
        if(count>=0 && count<=1024*1024){
            units.resize(2*count+1);int used=count?FPDFText_GetText(text,0,count,units.data()):1;
            if(used<1 || size_t(used)>units.size())count=-1;else units.resize(used-1);
        }else count=-1;
        if(text)FPDFText_ClosePage(text);FPDF_ClosePage(page);if(count<0)return false;
        std::cout<<units.size()*2<<'\n';std::cout.write(reinterpret_cast<const char*>(units.data()),units.size()*2);return true;
    }
    if (op=="hastext") {
        auto page=FPDF_LoadPage(doc,n);if(!page)return false;
        auto text=FPDFText_LoadPage(page);int count=text?FPDFText_CountChars(text):-1;
        if(text)FPDFText_ClosePage(text);FPDF_ClosePage(page);if(count<0)return false;
        std::cout << (count>0) << '\n';return true;
    }
    if (op == "pixels") return pixels(doc,n,s);
    if (op == "permit") {
        std::cout << (FPDF_DocumentHasValidCrossReferenceTable(doc) && FPDF_GetSecurityHandlerRevision(doc)==-1 && FPDF_GetSignatureCount(doc)==0) << '\n';
        return true;
    }
    if (op == "geometry" || op == "select") {
        auto page=FPDF_LoadPage(doc,n);
        if (!page) return false;
        bool ok=true;
        std::ostringstream result; result << std::setprecision(12) << '[';
        if (op=="geometry") {
            FS_RECTF box{};int rotation=FPDFPage_GetRotation(page);
            ok=FPDF_GetPageBoundingBox(page,&box) && rotation>=0 && rotation<=3;
            // Default-space corners in display order. Avoid float inversion at tile edges.
            const double corners[4][2]={{box.left,box.top},{box.right,box.top},{box.right,box.bottom},{box.left,box.bottom}};
            for(int i : {0,1,3}) if(ok){
                const auto& p=corners[(4-rotation+i)%4];
                if(i) result << ',';
                result << '[' << p[0] << ',' << p[1] << ']';
            }
        } else {
            double x,y,u,v;
            auto text=FPDFText_LoadPage(page);
            ok=text && (s>>x>>y>>u>>v) && std::isfinite(x)&&std::isfinite(y)&&std::isfinite(u)&&std::isfinite(v);
            if(ok) {
                int a=FPDFText_GetCharIndexAtPos(text,x,y,4,4),b=FPDFText_GetCharIndexAtPos(text,u,v,4,4);
                if(a>=0 && b>=0) {
                    int count=FPDFText_CountRects(text,std::min(a,b),std::abs(a-b)+1);
                    ok=count>=0 && count<=1024;
                    for(int i=0;ok && i<count;i++){
                        double l,t,r,d;ok=FPDFText_GetRect(text,i,&l,&t,&r,&d);
                        if(ok){if(i) result<<','; result << '['<<l<<','<<d<<','<<r<<','<<t<<']';}
                    }
                }
            }
            if(text) FPDFText_ClosePage(text);
        }
        FPDF_ClosePage(page); if(!ok)return false;
        std::cout << result.str() << "]\n";return true;
    }
    if (op == "size") {
        FS_SIZEF size{};
        if (!FPDF_GetPageSizeByIndexF(doc, n, &size)) return false;
        std::cout << "[" << size.width << "," << size.height << "]\n";
        return true;
    }
    if (op == "find") return search(doc,n,s);
    if (op != "tile") return false;
    int fw,fh,x,y,w,h;
    if (!(s >> fw >> fh >> x >> y >> w >> h) || fw<1 || fh<1 || fw>32768 || fh>32768 ||
        w<1 || h<1 || w>1024 || h>1024 || x<0 || y<0 || x>fw-w || y>fh-h) return false;
    FPDF_PAGE page = FPDF_LoadPage(doc,n);
    if (!page) return false;
    FPDF_BITMAP bitmap = FPDFBitmap_Create(w,h,1);
    if (!bitmap) { FPDF_ClosePage(page); return false; }
    FPDFBitmap_FillRect(bitmap,0,0,w,h,0xffffffff);
    FPDF_RenderPageBitmap(bitmap,page,-x,-y,fw,fh,0,FPDF_ANNOT | FPDF_REVERSE_BYTE_ORDER);
    std::cout << w*h*4 << '\n';
    const char* buffer = static_cast<const char*>(FPDFBitmap_GetBuffer(bitmap));
    for(int row=0;row<h;row++) std::cout.write(buffer+row*FPDFBitmap_GetStride(bitmap),w*4);
    FPDFBitmap_Destroy(bitmap);
    FPDF_ClosePage(page);
    return true;
}

int main(int argc, char** argv) {
#ifdef _WIN32
    _setmode(_fileno(stdin), _O_BINARY);
    _setmode(_fileno(stdout), _O_BINARY);
#endif
    FPDF_InitLibrary();
    if (argc == 2 && std::string(argv[1]) == "--probe") {
        std::cout << "pdfium-ready\n";
        FPDF_DestroyLibrary();
        return 0;
    }
    // Read a bounded snapshot, never a path from the webview.
    std::string password;
    if(argc==2&&std::string(argv[1])=="--password-stdin"){
        size_t n;if(!(std::cin>>n)||n==0||n>127||std::cin.get()!='\n')return 1;
        password.resize(n);if(!std::cin.read(password.data(),n)||password.find('\0')!=std::string::npos)return 1;
    }
    size_t size;
    if (!(std::cin >> size) || size > 128*1024*1024 || std::cin.get() != '\n') return 1;
    std::vector<char> data(size);
    if (!std::cin.read(data.data(), size)) return 1;
    FPDF_DOCUMENT doc = FPDF_LoadMemDocument64(data.data(), size, password.empty()?nullptr:password.c_str());
    std::fill(password.begin(),password.end(),'\0');
    if (!doc) return 2;
    int count = FPDF_GetPageCount(doc);
    if (count < 1 || count > 10000) return 2;
    std::cout << count << std::endl;
    std::string line;
    while (std::getline(std::cin, line)) {
        if (!request(doc, line)) std::cout << "ERR\n";
        std::cout.flush();
    }
    FPDF_CloseDocument(doc);
    FPDF_DestroyLibrary();
}
