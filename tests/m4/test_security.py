import json,os,sys,subprocess,tempfile,unittest
from pathlib import Path
from test_pixels import page_fixture,WORK,ROOT
sys.path.insert(0,str(ROOT/'tests/m3'))
from test_pages import job
class Security(unittest.TestCase):
    def test_password_is_required_and_aes256(self):
        original=page_fixture();password='Aman é 12345';res=job('encrypt',[original],[],password=password)
        self.assertEqual(res.returncode,0,res.stderr)
        self.assertNotIn(password.encode(),res.stdout)
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'secure.pdf';path.write_bytes(res.stdout)
            self.assertNotEqual(subprocess.run(['pdfinfo',path],capture_output=True).returncode,0)
            info=subprocess.check_output(['pdfinfo','-upw',password,path])
            self.assertIn(b'AES-256',info)
            for pw,ok in [(password,True),('bad',False)]:
                raw=pw.encode();p=subprocess.run([WORK,'--password-stdin'],input=b'%d\n'%len(raw)+raw+b'%d\n'%len(res.stdout)+res.stdout+b'permit 0\n',capture_output=True)
                if ok:self.assertEqual(p.stdout.splitlines(),[b'2',b'0'])
                else:self.assertNotEqual(p.returncode,0)
            self.assertNotEqual(res.stdout,job('encrypt',[original],[],password=password).stdout)
    def test_metadata_rewrite_removes_old_revisions(self):
        res=job('sanitize',[page_fixture()],[]);self.assertEqual(res.returncode,0,res.stderr)
        for token in [b'secret-meta',b'secret-old-replaced',b'secret-xmp',b'/Metadata',b'/Info ',b'/Prev ']:self.assertNotIn(token,res.stdout)
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'clean.pdf';p.write_bytes(res.stdout)
            self.assertIn('secret-visible',subprocess.check_output(['pdftotext',p,'-']).decode())
            self.assertIn(b'private.txt',subprocess.check_output(['pdfdetach','-list',p]))
if __name__=='__main__':unittest.main()
