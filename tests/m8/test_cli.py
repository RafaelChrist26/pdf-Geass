import json,os,subprocess,sys,tempfile,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2];sys.path.insert(0,str(ROOT/'tests'))
from fixture import pdf
BIN=Path(os.getenv('IG_DESKTOP_BINARY',ROOT/'src-tauri/target/release'/('immergreen-pdf'+('.exe' if os.name=='nt' else ''))))
def cli(op,data):
    r=subprocess.run([BIN,op,'--json'],input=json.dumps(data).encode(),capture_output=True,timeout=20)
    return r.returncode,json.loads(r.stdout)
class Cli(unittest.TestCase):
    def test_non_destructive_merge_compress_split(self):
        with tempfile.TemporaryDirectory() as t:
            d=Path(t);a=d/'one.pdf';b=d/'two.pdf';s=pdf(raw_image=True);a.write_bytes(s);b.write_bytes(pdf());out=d/'new.pdf'
            rc,v=cli('compress',dict(inputs=[str(a)],output=str(out)));self.assertEqual((rc,v['ok']),(0,True));self.assertLess(out.stat().st_size,len(s))
            keep=out.read_bytes();self.assertEqual(cli('compress',dict(inputs=[str(a)],output=str(out)))[0],1);self.assertEqual(out.read_bytes(),keep)
            merged=d/'merged.pdf';rc,_=cli('merge',dict(inputs=[str(a),str(b)],output=str(merged)));self.assertEqual(rc,0)
            self.assertEqual(subprocess.check_output(['pdfinfo',merged]).split(b'Pages:')[1].split()[0],b'6')
            code,v=cli('split',dict(inputs=[str(merged)],output=t,after=3));self.assertEqual(code,0);self.assertEqual(len(list(Path(v['output']).glob('*.pdf'))),2);self.assertEqual(a.read_bytes(),s)
    def test_stamp_is_a_native_annotation(self):
        with tempfile.TemporaryDirectory() as t:
            d=Path(t);src=d/'in.pdf';src.write_bytes(pdf());out=d/'stamp.pdf'
            rc,r=cli('stamp',dict(inputs=[str(src)],output=str(out),pages=[1],value='Review'))
            self.assertEqual(rc,0,r)
            a=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',out,'--pixels']).decode().strip().splitlines()[-1]);self.assertEqual(a[0]['annotations'][0]['subtype'],'Stamp')
            self.assertIn('Leaf LEAF',subprocess.check_output(['pdftotext',out,'-']).decode())
    def test_batch_and_redaction_confirmation(self):
        with tempfile.TemporaryDirectory() as tmp:
            d=Path(tmp);a=d/'one.pdf';s=pdf(raw_image=True);a.write_bytes(s);out=d/'redacted.pdf'
            j=dict(inputs=[str(a)],output=str(out),masks=[{'page':0,'rect':[0,0,1,1]}])
            self.assertEqual(cli('redact',j)[0],1);self.assertFalse(out.exists())
            code,r=cli('redact',dict(j,confirm=True));self.assertEqual(code,0,r)
            self.assertFalse(subprocess.check_output(['pdftotext',out,'-']).strip())
            jobs=[dict(inputs=[str(a)],output=str(d/'good.pdf')),dict(inputs=[str(a)],output=str(out))]
            code,r=cli('batch',{'jobs':jobs});self.assertEqual(code,1);self.assertEqual([v['ok'] for v in r['results']],[True,False]);self.assertEqual(a.read_bytes(),s)
    def test_ocr_platform_boundary(self):
        with tempfile.TemporaryDirectory() as tmp:
            d=Path(tmp);s=d/'scan.pdf';out=d/'searchable.pdf'
            if os.name=='nt':
                s.write_bytes(pdf());self.assertEqual(cli('ocr',dict(inputs=[str(s)],output=str(out),lang='eng'))[0],1);self.assertFalse(out.exists())
            else:
                sys.path.insert(0,str(ROOT/'tests/m4'));from test_ocr import scan,SENTENCES
                s.write_bytes(scan(SENTENCES['eng']));rc,r=cli('ocr',dict(inputs=[str(s)],output=str(out),lang='eng'));self.assertEqual(rc,0,r)
                self.assertIn(SENTENCES['eng'],' '.join(subprocess.check_output(['pdftotext',out,'-']).decode().split()))
    def test_unknown_cli_is_json_usage(self):
        rc,data=cli('wrong',{});self.assertEqual(rc,2);self.assertFalse(data['ok'])
