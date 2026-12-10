import json,sys,tempfile,unittest,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2];sys.path.insert(0,str(ROOT/'tests/m3'))
from test_pages import job,pdf
def rows(b,*options):
    with tempfile.TemporaryDirectory() as tmp:
        p=Path(tmp)/'new.pdf';p.write_bytes(b)
        return json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',p,*options]).decode().strip().splitlines()[-1]),subprocess.check_output(['pdftotext',p,'-']).decode()
class Content(unittest.TestCase):
    def test_simple_text_block(self):
        s=pdf();r=job('edit-block',[s],[2],content={'original':'leaf','value':'fern'})
        self.assertEqual(r.returncode,0,r.stderr);a,b=rows(r.stdout)
        self.assertEqual(a[1]['text'],'fern');self.assertIn('fern',b);self.assertNotIn('leaf',b)
        self.assertIn('Leaf LEAF',a[0]['text']);self.assertEqual(s,pdf())
    def test_no_overlay_fallback(self):
        for original,value in [('not present','new'),('leaf','太')]:
            r=job('edit-block',[pdf()],[2],content=dict(original=original,value=value));self.assertNotEqual(r.returncode,0);self.assertFalse(r.stdout)
