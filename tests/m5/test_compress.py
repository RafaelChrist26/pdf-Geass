import hashlib,json,subprocess,sys,tempfile,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tests/m3'))
from test_pages import pdf,job,locked_pdf

def fidelity(source,result):
    with tempfile.TemporaryDirectory() as d:
        signatures=[]
        for n,data in enumerate((source,result)):
            p=Path(d)/f'{n}.pdf';p.write_bytes(data)
            info=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',p,'--pixels']).decode().strip().splitlines()[-1])
            pop=subprocess.check_output(['pdftoppm','-scale-to','400',p])
            fonts=subprocess.check_output(['pdffonts',p]).decode().splitlines()[2:]
            signatures.append((info,fonts,hashlib.sha256(pop).digest(),subprocess.check_output(['pdftotext','-layout',p,'-'])))
        if signatures[0]!=signatures[1]:raise AssertionError('reader signatures differ')
class Compression(unittest.TestCase):
    def test_shrinks_without_changing_raster_text_or_page_geometry(self):
        src=pdf(raw_image=True);r=job('compress',[src])
        self.assertEqual(r.returncode,0,r.stderr);self.assertLess(len(r.stdout),len(src)//5)
        fidelity(src,r.stdout)
        again=job('compress',[r.stdout]);self.assertNotEqual(again.returncode,0);self.assertEqual(again.stdout,b'')
    def test_form_annotation_and_embedded_font(self):
        sys.path.insert(0,str(ROOT/'tests/m2/g2'))
        from test_batch import job as marks, mark
        a=job('create',[pdf(raw_image=True)],[1],rect=[10,30,150,55],form=dict(kind='text',name='Owner',choices=[],value='Rosa'))
        self.assertEqual(a.returncode,0,a.stderr)
        b=marks('append',a.stdout,[mark('FreeText'),mark('Square')]);self.assertEqual(b.returncode,0,b.stderr)
        c=job('compress',[b.stdout]);self.assertEqual(c.returncode,0,c.stderr);fidelity(b.stdout,c.stdout)
    def test_invalid_inputs(self):
        for src in [pdf()[:-50],locked_pdf()]:
            r=job('compress',[src]);self.assertNotEqual(r.returncode,0);self.assertEqual(r.stdout,b'')
