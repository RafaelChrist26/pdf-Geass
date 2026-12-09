// Test-only: use Poppler's own search, not substring matching on pdftotext.
#include <PDFDoc.h>
#include <GlobalParams.h>
#include <TextOutputDev.h>
#include <iostream>
#include <vector>
int main(int argc,char** argv){
    if(argc!=3)return 2;
    globalParams=std::make_unique<GlobalParams>();
    PDFDoc doc(std::make_unique<GooString>(argv[1]));
    if(!doc.isOk()||doc.getNumPages()!=1)return 3;
    TextOutputDev text(nullptr,false,0,false,false);
    doc.displayPage(&text,1,72,72,0,false,true,false);
    std::string query(argv[2]);std::vector<Unicode> chars(query.begin(),query.end());
    double l=0,t=0,r=0,b=0;
    bool found=text.findText(chars.data(),chars.size(),true,true,false,false,true,false,false,&l,&t,&r,&b);
    std::cout<<int(found)<<"\n";
}
