import json,subprocess,sys,tempfile,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2];sys.path.insert(0,str(ROOT/'tests/m3'))
from test_pages import pdf,job
class Navigation(unittest.TestCase):
    def test_bookmark_and_label_edits(self):
        original=pdf();src=original
        for op,n,idx,name,outline,labels in [
            ('bookmark-add',2,0,'Green',[['Green',2]],None),
            ('bookmark-edit',3,1,'Leaf',[['Leaf',3]],None),
            ('page-label',2,0,'Bab-', [['Leaf',3]],['1','Bab-1','Bab-2']),
            ('bookmark-delete',1,1,'',[],['1','Bab-1','Bab-2'])]:
            r=job(op,[src],[n],entry={'index':idx,'name':name});self.assertEqual(r.returncode,0,r.stderr)
            with tempfile.TemporaryDirectory() as d:
                p=Path(d)/'result.pdf';p.write_bytes(r.stdout);a=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-nav.mjs',p]).decode().strip().splitlines()[-1])
                self.assertEqual(a,dict(outline=outline,labels=labels))
                self.assertIn('Leaf LEAF',subprocess.check_output(['pdftotext',p,'-']).decode())
            src=r.stdout
        self.assertEqual(original,pdf())
    def test_index_out_of_range_is_not_append(self):
        r=job('bookmark-edit',[pdf()],[1],entry={'index':99,'name':'invalid'});self.assertNotEqual(r.returncode,0);self.assertFalse(r.stdout)
