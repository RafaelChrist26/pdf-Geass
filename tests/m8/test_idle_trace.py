import sys,tempfile,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts'))
from idle_trace import audit
class Trace(unittest.TestCase):
    def test_attempts_even_if_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'t';p.write_text('12.000 connect(4, {sa_family=AF_INET, sin_addr=inet_addr("127.0.0.1")}, 16) = -1 ECONNREFUSED\n13.000 connect(4, {sa_family=AF_INET, sin_addr=inet_addr("192.0.2.1")}, 16) = -1 EHOSTUNREACH\n')
            a=audit([p],10000,20000);self.assertEqual((a['loopback'],a['non_loopback']),(1,1))
