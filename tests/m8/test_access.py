import json,os,subprocess,unittest
from pathlib import Path
from test_cli import ROOT,pdf
BIN=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/runtime'))/('ig-pages'+('.exe' if os.name=='nt' else ''))
class Access(unittest.TestCase):
    def test_not_ua_certification(self):
        r=subprocess.run([BIN,'--accessibility'],input=pdf(),capture_output=True);self.assertEqual(r.returncode,0,r.stderr);a=json.loads(r.stdout)
        self.assertFalse(a['document_language']);self.assertFalse(a['structure_tree']);self.assertFalse(a['marked']);self.assertFalse(a['pdf_ua_verified']);self.assertEqual(a['pages'],3)
