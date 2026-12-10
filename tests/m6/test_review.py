"""Only synthetic documents. Reports must not echo document content."""
import json,os,subprocess,sys,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path[:0]=[str(ROOT/'tests'),str(ROOT/'tests/m4')]
from fixture import pdf
from test_pixels import page_fixture
BIN=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/target/debug'))/('ig-pages'+('.exe' if os.name=='nt' else ''))
class Review(unittest.TestCase):
    def test_remaining_objects(self):
        for data,want in [(page_fixture(),(True,1,1,True)),(pdf(),(False,0,0,False))]:
            r=subprocess.run([BIN,'--inspect'],input=data,capture_output=True,timeout=20)
            self.assertEqual(r.returncode,0);report=json.loads(r.stdout)
            self.assertEqual(tuple(report[k] for k in ['info','metadata_streams','embedded_streams','multiple_eof_markers']),want)
            self.assertNotIn(b'secret-',r.stdout)
    def test_incomplete_not_a_clean_report(self):
        r=subprocess.run([BIN,'--inspect'],input=pdf()[:-120],capture_output=True,timeout=10)
        self.assertNotEqual(r.returncode,0);self.assertEqual(r.stdout,b'')
