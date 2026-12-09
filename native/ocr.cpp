// Raw RGB -> UTF-8 word boxes. No image loader, PDF renderer or external paths.
#include <tesseract/baseapi.h>
#include <tesseract/resultiterator.h>
#include <iostream>
#include <memory>
#include <string>
#include <vector>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif
int main(int argc,char** argv){
#ifdef _WIN32
    _setmode(_fileno(stdin),_O_BINARY);
    _setmode(_fileno(stdout),_O_BINARY);
#endif
    if(argc!=2 || (std::string(argv[1])!="eng" && std::string(argv[1])!="ind")) return 2;
    int w,h;
    if(!(std::cin>>w>>h)||std::cin.get()!='\n'||w<1||h<1||w>16384||h>16384||1LL*w*h>24*1024*1024)return 2;
    std::vector<unsigned char> rgb(size_t(w)*h*3);
    if(!std::cin.read(reinterpret_cast<char*>(rgb.data()),rgb.size())||std::cin.peek()!=EOF)return 2;
    tesseract::TessBaseAPI api;
    if(api.Init("models",argv[1],tesseract::OEM_LSTM_ONLY))return 3;
    api.SetPageSegMode(tesseract::PSM_AUTO);
    api.SetImage(rgb.data(),w,h,3,w*3);
    api.SetSourceResolution(144);
    if(api.Recognize(nullptr))return 4;
    std::unique_ptr<tesseract::ResultIterator> it(api.GetIterator());
    if(!it)return 0;
    size_t bytes=0;
    do{
        int l,t,r,b;std::unique_ptr<char[]> word(it->GetUTF8Text(tesseract::RIL_WORD));
        if(!word || !word[0])continue;
        if(!it->BoundingBox(tesseract::RIL_WORD,&l,&t,&r,&b)||l<0||l>=r||t<0||t>=b||r>w||b>h)return 4;
        // Keep word x bounds, but give words on the same OCR line one baseline.
        // Per-word vertical extents split searchable phrases in Poppler.
        int line_l,line_t,line_r,line_b;
        if(!it->BoundingBox(tesseract::RIL_TEXTLINE,&line_l,&line_t,&line_r,&line_b)||line_t<0||line_t>=line_b||line_b>h)return 4;
        t=line_t;b=line_b;
        std::string s(word.get());
        if(s.size()>4096||s.find_first_of("\t\n\r")!=s.npos||(bytes+=s.size()+64)>2*1024*1024)return 4;
        std::cout<<l<<'\t'<<t<<'\t'<<r<<'\t'<<b<<'\t'<<s<<'\n';
    }while(it->Next(tesseract::RIL_WORD));
}
