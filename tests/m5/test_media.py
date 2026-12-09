import json,os,struct,subprocess,sys,tempfile,unittest,zlib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
BIN=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/target/debug'))/('ig-media'+('.exe' if os.name=='nt' else ''))
def run(mode,b):return subprocess.run([BIN,mode],input=b,capture_output=True,timeout=30)
def frame(w,h,rgb):
    data=json.dumps([[w,h,w/2,h/2]]).encode();return struct.pack('<I',len(data))+data+rgb
def png_rgba():
    def chunk(t,b):return struct.pack('>I',len(b))+t+b+struct.pack('>I',zlib.crc32(t+b))
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',2,1,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(b'\0\xff\0\0\xff\0\0\0\0'))+chunk(b'IEND',b'')
class Media(unittest.TestCase):
    def test_png_pdf_composite_and_roundtrip(self):
        rgb=b'\xff\0\0\xff\xff\xff'
        for img in [png_rgba(),run('png',frame(2,1,rgb)).stdout]:
            p=run('pdf',img);self.assertEqual(p.returncode,0,p.stderr)
            with tempfile.TemporaryDirectory() as d:
                f=Path(d)/'out.pdf';f.write_bytes(p.stdout)
                subprocess.run(['pdfimages',f,Path(d)/'im'],check=True)
                self.assertEqual((Path(d)/'im-000.ppm').read_bytes().split(b'\n',3)[3],rgb)
                rows=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',f]).decode().strip().splitlines()[-1]);self.assertEqual(rows[0]['view'],[0,0,1,.5])
    def test_bad_png_and_dimensions_rejected(self):
        for mode,data in [('pdf',b'bad'),('pdf',png_rgba()[:-20]),('png',frame(0,1,b''))]:
            r=run(mode,data);self.assertNotEqual(r.returncode,0);self.assertFalse(r.stdout)
    def test_archival_candidate(self):
        r=run('archive',frame(4,2,bytes(range(24))));self.assertEqual(r.returncode,0,r.stderr)
        self.assertIn(b'/CalRGB',r.stdout);self.assertIn(b'pdfaid:part',r.stdout)
        with tempfile.TemporaryDirectory() as d:
            f=Path(d)/'archive.pdf';f.write_bytes(r.stdout);self.assertIn(b'Pages:',subprocess.check_output(['pdfinfo',f]))
            subprocess.run([sys.executable,ROOT/'scripts/check-archive.py',f],check=True)
