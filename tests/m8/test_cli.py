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
    def test_unknown_cli_is_json_usage(self):
        rc,data=cli('wrong',{});self.assertEqual(rc,2);self.assertFalse(data['ok'])
