"""Production worker, original 3-page fixture, two independent external engines."""
import json, os, struct, subprocess, sys, tempfile, unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tests'))
from fixture import pdf
EXE='.exe' if os.name=='nt' else ''
BIN=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/target/debug'))/('ig-pages'+EXE)

def job(op, inputs, pages=(), **options):
    msg=json.dumps(dict(op=op,pages=pages,sizes=[len(x) for x in inputs],**options)).encode()
    return subprocess.run([BIN],input=struct.pack('<I',len(msg))+msg+b''.join(inputs),capture_output=True,timeout=30)

def locked_pdf():
    # Never commit opaque test documents. Encrypt our own deterministic pages;
    # verify with an independent reader before using bytes as a rejection case.
    password = 'public-fixture-only'
    result = job('encrypt', [pdf()], password=password)
    result.check_returncode()
    info = subprocess.check_output(['pdfinfo', '-upw', password, '-'], input=result.stdout)
    if b'AES-256' not in info:
        raise AssertionError('Expected an AES-256 encrypted test fixture')
    return result.stdout

class Pages(unittest.TestCase):
    def test_transformations(self):
        a=pdf();b=a.replace(b'Leaf LEAF',b'Part PART')
        for op,inputs,select,opts,expected in [
            ('merge',[a,b],[],{},['Leaf LEAF','leaf','','Part PART','leaf','']),
            ('reorder',[a],[3,1,2],{},['','Leaf LEAF','leaf']),
            ('extract',[a],[2,1],{},['leaf','Leaf LEAF']),
            ('delete',[a],[1,3],{},['leaf']),
            ('rotate',[a],[1],{'degrees':90},['Leaf LEAF','leaf','']),
            ('crop',[a],[1],{'rect':[10,20,180,270]},['Leaf LEAF','leaf',''])
        ]:
            with self.subTest(op=op),tempfile.TemporaryDirectory() as tmp:
                out=job(op,inputs,select,**opts);self.assertEqual(out.returncode,0,out.stderr)
                path=Path(tmp)/'result.pdf';path.write_bytes(out.stdout)
                seen=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',path]).decode().strip().splitlines()[-1])
                self.assertEqual(len(seen),len(expected))
                for n,(item,want) in enumerate(zip(seen,expected),1):
                    text=subprocess.check_output(['pdftotext','-f',str(n),'-l',str(n),path,'-']).decode('utf-8').strip()
                    if want:
                        self.assertIn(want,text);self.assertIn(want,item['text'])
                    else:self.assertEqual(text,'');self.assertEqual(item['text'],'')
                if op=='rotate': self.assertEqual(seen[0]['rotate'],90)
                if op=='crop': self.assertEqual(seen[0]['view'],[10,20,180,270])
                subprocess.run(['pdftoppm','-scale-to','80','-f','1','-l','1','-singlefile',path,Path(tmp)/'r'],check=True)
                self.assertTrue((Path(tmp)/'r.ppm').exists())
    def test_reject_before_output(self):
        a=pdf();locked=locked_pdf()
        for op,inputs,p,opts in [
            ('extract',[a],[4],{}),('reorder',[a],[2,2,3],{}),('delete',[a],[1,2,3],{}),
            ('rotate',[a],[1],{'degrees':15}),('crop',[a],[1],{'rect':[0,0,221,300]}),
            ('merge',[a,locked],[],{}),('extract',[a[:-50]],[1],{})
        ]:
            out=job(op,inputs,p,**opts);self.assertNotEqual(out.returncode,0);self.assertEqual(out.stdout,b'')
if __name__=='__main__':unittest.main()
