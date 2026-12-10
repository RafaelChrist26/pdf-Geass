import json,os,struct,subprocess,sys,tempfile,unittest,zlib
from pathlib import Path
from test_pixels import ROOT,WORK,WRITE,EXE
RUNTIME=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/runtime')).resolve()
ENGINE=RUNTIME/'ocr'/('ig-ocr'+EXE)
LAYER=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/target/debug'))/('ig-layer'+EXE)
SENTENCES={'eng':'The green library opens today','ind':'Perpustakaan hijau menyimpan buku'}

def frame(header,payload):
    raw=json.dumps(header,ensure_ascii=False).encode()
    return struct.pack('<I',len(raw))+raw+payload

def render(src,page=0):
    out=subprocess.check_output([WORK],input=b'%d\n'%len(src)+src+b'geometry %d\npixels %d\n'%(page,page))
    count,g,dims,rgb=out.split(b'\n',3);assert count==b'1';return json.loads(g),json.loads(dims),rgb

NATIVE='Native page text stays single'
def build(objs):
    data=bytearray(b'%PDF-1.7\n');offsets=[]
    for n,obj in enumerate(objs,1):offsets.append(len(data));data.extend(b'%d 0 obj\n'%n+obj+b'\nendobj\n')
    x=len(data);data.extend(b'xref\n0 %d\n0000000000 65535 f \n'%(len(objs)+1))
    for o in offsets:data.extend(b'%010d 00000 n \n'%o)
    data.extend(b'trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF'%(len(objs)+1,x))
    return bytes(data)
def vector(sentence):
    stream=b'BT /F 26 Tf 26 90 Td ('+sentence.encode('ascii')+b') Tj ET'
    objs=[b'<< /Type /Catalog /Pages 2 0 R >>',b'<< /Type /Pages /Count 1 /Kids [3 0 R] >>',
     b'<< /Type /Page /Parent 2 0 R /Resources << /Font << /F 4 0 R >> >> /MediaBox [0 0 510 160] /Contents 5 0 R >>',
     b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',b'<< /Length %d >>\nstream\n'%len(stream)+stream+b'\nendstream']
    return build(objs)
def scan(sentence):
    _,dims,rgb=render(vector(sentence));return subprocess.check_output([WRITE],input=frame([dims],rgb))
def mixed(sentence,native=NATIVE):
    """Page 1: scan only (image, no text). Page 2: native text that OCR must leave alone."""
    _,(w,h,pw,ph),rgb=render(vector(sentence));img=zlib.compress(rgb)
    page=b'q %f 0 0 %f 0 0 cm /Im Do Q'%(pw,ph);text=b'BT /F 20 Tf 26 90 Td ('+native.encode('ascii')+b') Tj ET'
    return build([b'<< /Type /Catalog /Pages 2 0 R >>',b'<< /Type /Pages /Count 2 /Kids [3 0 R 4 0 R] >>',
     b'<< /Type /Page /Parent 2 0 R /Resources << /XObject << /Im 5 0 R >> >> /MediaBox [0 0 %f %f] /Contents 6 0 R >>'%(pw,ph),
     b'<< /Type /Page /Parent 2 0 R /Resources << /Font << /F 8 0 R >> >> /MediaBox [0 0 510 160] /Contents 7 0 R >>',
     b'<< /Type /XObject /Subtype /Image /Width %d /Height %d /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length %d >>\nstream\n'%(w,h,len(img))+img+b'\nendstream',
     b'<< /Length %d >>\nstream\n'%len(page)+page+b'\nendstream',b'<< /Length %d >>\nstream\n'%len(text)+text+b'\nendstream',
     b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>'])

def recognize(src,lang):
    axes,(w,h,_,_),rgb=render(src)
    result=subprocess.check_output([ENGINE,lang],cwd=ENGINE.parent,input=b'%d %d\n'%(w,h)+rgb,timeout=45)
    words=[]
    for line in result.decode().splitlines():
        l,t,r,b,s=line.split('\t');words.append({'rect':[int(l)/w,int(t)/h,int(r)/w,int(b)/h],'text':s})
    return subprocess.check_output([LAYER],input=frame([{'axes':axes,'words':words}],src),timeout=30)
def search_hits(path,sentence,page=1):
    cmds=(['node',ROOT/'tests/m2/read-ocr.mjs',path,sentence],[ROOT/'.cache/m2'/('ocr-find'+EXE),path,sentence,str(page)])
    return [int(subprocess.check_output(cmd,timeout=20).decode().strip().splitlines()[-1]) for cmd in cmds]
class Ocr(unittest.TestCase):
    def test_layer_positions(self):
        s=scan('Layout only');axes,_,rgb=render(s)
        data=[{'axes':axes,'words':[{'text':'Anchor','rect':[.1,.2,.5,.4]}]}]
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'box.pdf';path.write_bytes(subprocess.check_output([LAYER],input=frame(data,s)))
            from xml.etree import ElementTree
            tree=ElementTree.fromstring(subprocess.check_output(['pdftotext','-bbox',path,'-']))
            word=tree.find('.//{*}word');self.assertEqual(word.text,'Anchor')
            for key,want in zip(['xMin','yMin','xMax','yMax'],[51.,32.,255.,64.]):
                self.assertAlmostEqual(float(word.attrib[key]),want,delta=1.0)
            self.assertEqual(render(path.read_bytes())[2],rgb)
    def test_scanned_english_and_indonesian(self):
        for lang,sentence in SENTENCES.items():
            with self.subTest(lang=lang),tempfile.TemporaryDirectory() as d:
                original=scan(sentence);p=Path(d)/'scan.pdf';p.write_bytes(original)
                def pdfjs(path):return json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',path]).decode().strip().splitlines()[-1])[0]['text']
                self.assertEqual(pdfjs(p),'');self.assertFalse(subprocess.check_output(['pdftotext',p,'-']).strip())
                out=Path(d)/'ocr.pdf'
                try:out.write_bytes(recognize(original,lang))
                except subprocess.CalledProcessError as e:
                    # Windows only: the Indonesian recognizer is an optional OS language pack. English must always work.
                    if os.name=='nt' and lang=='ind' and e.returncode==3:self.skipTest('Windows Indonesian OCR recognizer not installed (exit 3); no fallback to another language')
                    raise
                for text in (pdfjs(out),subprocess.check_output(['pdftotext',out,'-']).decode()):
                    self.assertIn(sentence,' '.join(text.split()))
                _,(w,h,pw,ph),rgb=render(original)
                self.assertEqual(rgb,render(out.read_bytes())[2],'invisible layer changed visible pixels')
                ink=[j for j in range(w*h) if rgb[3*j]<96]
                expected=[min(v%w for v in ink)*pw/w,min(v//w for v in ink)*ph/h,
                          (1+max(v%w for v in ink))*pw/w,(1+max(v//w for v in ink))*ph/h]
                for file,expected_hits in [(p,0),(out,1)]:
                    self.assertEqual(search_hits(file,sentence),[expected_hits]*2)
                boxes=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-ocr.mjs',out]).decode().strip().splitlines()[-1])
                from xml.etree import ElementTree
                xml=ElementTree.fromstring(subprocess.check_output(['pdftotext','-bbox',out,'-']))
                pop=[[float(el.attrib[k]) for k in ('xMin','yMin','xMax','yMax')] for el in xml.findall('.//{*}word')]
                for reader in (boxes,pop):
                    union=[fn(row[i] for row in reader) for i,fn in enumerate((min,min,max,max))]
                    for got,want in zip(union,expected):self.assertAlmostEqual(got,want,delta=2.5)
                self.assertEqual(p.read_bytes(),original)
if __name__=='__main__':unittest.main()
