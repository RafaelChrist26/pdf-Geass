"""Privacy boundary: compare embedded final RGB to the mask and inspect all reachable output."""
import json,os,struct,subprocess,sys,tempfile,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2];EXE='.exe' if os.name=='nt' else ''
WORK=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/runtime'))/('ig-worker'+EXE)
WRITE=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/target/debug'))/('ig-pixels'+EXE)
def page_fixture(embedded_stream=None):
    objs=[b'<< /Type /Catalog /Pages 2 0 R /Metadata 12 0 R /Names << /EmbeddedFiles << /Names [(leak) 7 0 R] >> >> >>',
          b'<< /Type /Pages /Count 2 /Kids [3 0 R 9 0 R] >>',
          b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Resources << /Font << /F 5 0 R >> /XObject << /Im 11 0 R >> >> /Contents 4 0 R >>',
          b'',b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',
          b'<< /Subject (secret-meta) >>',b'<< /Type /Filespec /F (private.txt) /EF << /F 8 0 R >> >>',b'',
          b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 230 140] /CropBox [15 15 215 115] /Rotate 90 /Resources << >> /Contents 10 0 R >>',b'']
    def stream(data):return b'<< /Length %d >>\nstream\n'%len(data)+data+b'\nendstream'
    objs[3]=stream(b'1 0 0 rg 0 0 200 100 re f q 16 0 0 10 45 50 cm /Im Do Q BT /F 10 Tf 0 g 10 55 Td (secret-visible) Tj 3 Tr (secret-hidden) Tj ET')
    objs[7]=embedded_stream or stream(b'secret-attachment');objs[9]=stream(b'0 1 0 rg 15 15 200 100 re f')
    objs.append(b'<< /Type /XObject /Subtype /Image /Width 2 /Height 2 /BitsPerComponent 8 /ColorSpace /DeviceRGB /Metadata 12 0 R /Length 12 >>\nstream\n'+bytes([13,37,76])*4+b'\nendstream')
    xml=b"<x:xmpmeta xmlns:x='adobe:ns:meta/'>secret-xmp</x:xmpmeta>"
    objs.append(b'<< /Type /Metadata /Subtype /XML /Length %d >>\nstream\n'%len(xml)+xml+b'\nendstream')
    out=bytearray(b'%PDF-1.7\n');offs=[0]
    for n,o in enumerate(objs,1):
        offs.append(len(out));out.extend(b'%d 0 obj\n'%n+o+b'\nendobj\n')
    start=len(out);out.extend(b'xref\n0 13\n0000000000 65535 f \n')
    for off in offs[1:]:out.extend(b'%010d 00000 n \n'%off)
    out.extend(b'trailer\n<< /Size 13 /Root 1 0 R /Info 6 0 R >>\nstartxref\n%d\n%%%%EOF\n'%start)
    pos=len(out);out.extend(b'6 0 obj << /Subject (secret-old-replaced) >> endobj\n');end=len(out)
    out.extend(b'xref\n6 1\n%010d 00000 n \ntrailer\n<< /Size 13 /Root 1 0 R /Info 6 0 R /Prev %d >>\nstartxref\n%d\n%%%%EOF\n'%(pos,start,end))
    return bytes(out)
def pixel(buf,w,x,y):return buf[(w*y+x)*3:(w*y+x+1)*3]
class Pixels(unittest.TestCase):
    def test_complete_pixel_only_copy(self):
        source=page_fixture();rects=['0 .0501 .3001 .6001 .5501','1 .2001 .3001 .5001 .6001']
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'original.pdf';path.write_bytes(source)
            original_text=subprocess.check_output(['pdftotext',path,'-']);self.assertIn(b'secret-visible',original_text);self.assertIn(b'secret-hidden',original_text)
            self.assertIn(b'private.txt',subprocess.check_output(['pdfdetach','-list',path]))
            run=subprocess.run([WORK],input=str(len(source)).encode()+b'\n'+source+(''.join('pixels '+r+'\n' for r in rects)).encode(),capture_output=True,check=True)
            data=run.stdout;count,data=data.split(b'\n',1);self.assertEqual(count,b'2');pages=[];payload=b''
            for w,h,pw,ph,edge,outer in [(400,200,200,100,(20,60),(19,59)),(200,400,100,200,(40,120),(39,119))]:
                header,data=data.split(b'\n',1);self.assertNotEqual(header,b'ERR','missing masked RGB protocol')
                self.assertEqual(json.loads(header),[w,h,pw,ph])
                rgb,data=data[:w*h*3],data[w*h*3:]
                self.assertEqual(pixel(rgb,w,*edge),b'\0\0\0');self.assertEqual(pixel(rgb,w,*outer),b'\xff\0\0' if w==400 else b'\0\xff\0')
                right,bottom=(241,111) if w==400 else (101,241)
                for y in range(edge[1],bottom):self.assertEqual(rgb[(y*w+edge[0])*3:(y*w+right)*3],b'\0'*((right-edge[0])*3))
                pages.append([w,h,pw,ph]);payload+=rgb
            self.assertEqual(data,b'');header=json.dumps(pages).encode()
            out=subprocess.check_output([WRITE],input=struct.pack('<I',len(header))+header+payload)
            path2=Path(tmp)/'redacted.pdf';path2.write_bytes(out);self.assertEqual(path.read_bytes(),source)
            self.assertEqual(out.count(b'startxref'),1)
            for key in [b'secret-',b'/EmbeddedFiles',b'/Prev',b'/Metadata',b'/Info',b'/Font',b'/Annots',b'/AcroForm']:self.assertNotIn(key,out)
            self.assertFalse(subprocess.check_output(['pdftotext',path2,'-']).strip())
            rows=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',path2]).decode().strip().splitlines()[-1]);self.assertEqual([v['text'] for v in rows],['',''])
            subprocess.run(['pdfimages',path2,Path(tmp)/'im'],check=True)
            images=sorted(Path(tmp).glob('im-*.ppm'));self.assertEqual(len(images),2)
            self.assertEqual(b''.join(i.read_bytes().split(b'\n',3)[3] for i in images),payload)
if __name__=='__main__':unittest.main()
