import subprocess, unittest
from fixture import pdf
from test_runtime import WORKER
def session(data, commands=b''):
    return subprocess.run([WORKER], input=str(len(data)).encode()+b'\n'+data+commands, capture_output=True, timeout=10)
class Open(unittest.TestCase):
    def test_real_pdf(self):
        self.assertEqual(session(pdf()).stdout, b'3\n')
    def test_bad_source(self):
        self.assertNotEqual(session(b'not a pdf').returncode, 0)
