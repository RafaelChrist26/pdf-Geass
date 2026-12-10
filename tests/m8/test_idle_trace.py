import shutil,subprocess,sys,tempfile,time,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts'))
from idle_trace import audit
class Trace(unittest.TestCase):
    @unittest.skipUnless(sys.platform.startswith('linux') and shutil.which('strace'),'Linux tracer control only')
    def test_real_loopback_datagram_is_observed(self):
        with tempfile.TemporaryDirectory() as d:
            trace=Path(d)/'trace'
            subprocess.run(['strace','-ff','-qq','-ttt','-e','trace=sendto','-o',trace,sys.executable,'-c',
                            "import socket;s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM);s.sendto(b'control',('127.0.0.1',9));s.close()"],check=True)
            now=int(time.time()*1000);r=audit(list(Path(d).glob('trace.*')),now-10000,now+1000)
            self.assertGreaterEqual(r['loopback'],1);self.assertEqual(r['non_loopback'],0)
    def test_attempts_even_if_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'t';p.write_text('12.000 connect(4, {sa_family=AF_INET, sin_addr=inet_addr("127.0.0.1")}, 16) = -1 ECONNREFUSED\n13.000 connect(4, {sa_family=AF_INET, sin_addr=inet_addr("192.0.2.1")}, 16) = -1 EHOSTUNREACH\n')
            a=audit([p],10000,20000);self.assertEqual((a['loopback'],a['non_loopback']),(1,1))
