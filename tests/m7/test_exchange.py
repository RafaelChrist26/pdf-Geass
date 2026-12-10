import csv,io,subprocess,unittest
from test_calculation import fields
from test_content import job,rows
from test_pages import BIN
class Exchange(unittest.TestCase):
    def test_export_import(self):
        for fmt in ['csv','fdf']:
            src=fields();r=subprocess.run([BIN,'--fields-'+fmt],input=src,capture_output=True);self.assertEqual(r.returncode,0,r.stderr)
            if fmt=='csv':
                self.assertEqual(dict(list(csv.reader(io.StringIO(r.stdout.decode())))[1:])['Rate'],'14')
                raw=b'field,value\r\nRate,"a,b""c"\r\n';want='a,b"c'
            else:
                self.assertTrue(r.stdout.startswith(b'%FDF-'));raw=r.stdout;want='14'
            changed=job('fill',[src],form={'name':'Rate','value':'100','kind':'text','choices':[]});changed.check_returncode()
            z=job('import-'+fmt,[changed.stdout,raw]);self.assertEqual(z.returncode,0,z.stderr);a,_=rows(z.stdout,'--pixels')
            self.assertEqual(next(v['fieldValue'] for v in a[0]['annotations'] if v.get('fieldName')=='Rate'),want)
    def test_bad_csv_no_partial(self):
        s=fields();r=job('import-csv',[s,b'field,value\nRate,10\nRate,11\n']);self.assertNotEqual(r.returncode,0);self.assertFalse(r.stdout)
