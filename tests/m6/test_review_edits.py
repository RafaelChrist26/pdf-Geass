import json,os,subprocess,sys,tempfile,unittest
from pathlib import Path
from test_navigation import ROOT,job
from test_review import BIN

def sample():
    stream=b'/OC /Layer BDC 0 0 1 rg 0 0 100 100 re f EMC'
    objs=[b'<< /Type /Catalog /Pages 2 0 R /OCProperties << /OCGs [5 0 R] /D << /Order [5 0 R] /BaseState /ON >> >> >>',
          b'<< /Type /Pages /Count 1 /Kids [3 0 R] >>',
          b'<< /Type /Page /Parent 2 0 R /Annots [6 0 R] /Resources << /Properties << /Layer 5 0 R >> >> /MediaBox [0 0 100 100] /Contents 4 0 R >>',
          b'<< /Length %d >>\nstream\n'%len(stream)+stream+b'\nendstream',b'<< /Type /OCG /Name (Test layer) >>',b'<< /Type /Annot /Subtype /Text /Rect [5 5 14 14] /Contents (Question) >>']
    b=bytearray(b'%PDF-1.7\n');ofs=[]
    for i,o in enumerate(objs,1):ofs.append(len(b));b.extend(b'%d 0 obj\n'%i+o+b'\nendobj\n')
    x=len(b);b.extend(b'xref\n0 7\n0000000000 65535 f \n')
    for n in ofs:b.extend(b'%010d 00000 n \n'%n)
    b.extend(b'trailer\n<< /Size 7 /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF'%x);return bytes(b)

class Edits(unittest.TestCase):
    def test_layer_and_comments(self):
        s=sample()
        def edit(op,name,idx=1):
            nonlocal s
            r=job(op,[s],[1],entry=dict(index=idx,name=name));self.assertEqual(r.returncode,0,r.stderr);s=r.stdout
        def color(doc):
            with tempfile.TemporaryDirectory() as t:
                p=Path(t)/'copy.pdf';p.write_bytes(doc);return subprocess.check_output(['pdftoppm','-scale-to','100',p])[-3:]
        self.assertEqual(color(s),b'\x00\x00\xff');edit('layer-off','');self.assertEqual(color(s),b'\xff'*3)
        edit('layer-on','');self.assertEqual(color(s),b'\x00\x00\xff')
        edit('comment-reply','Answer');edit('comment-status','Accepted')
        notes=json.loads(subprocess.check_output([BIN,'--comments'],input=s));self.assertEqual([v['contents'] for v in notes],['Question','Answer','Accepted'])
        self.assertEqual(notes[2]['state'],'Accepted');self.assertEqual(notes[1]['parent'],notes[0]['object'])
        with tempfile.TemporaryDirectory() as t:
            p=Path(t)/'copy.pdf';p.write_bytes(s)
            row=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',p,'--pixels']).decode().strip().splitlines()[-1])[0]
            self.assertEqual(len(row['annotations']),3)
