import os,sys,subprocess,struct,unittest
from pathlib import Path
root=Path(__file__).resolve().parents[1];sys.path.insert(0,str(root/'tests'));from fixture import pdf
class Text(unittest.TestCase):
    def test_utf16_protocol_accent_and_blank_scan(self):
        r=Path(os.getenv('IG_RUNTIME',root/'src-tauri/runtime'))/('ig-worker'+('.exe' if os.name=='nt' else ''))
        b=pdf();out=subprocess.check_output([r],input=str(len(b)).encode()+b'\n'+b+b'text 0\ntext 2\n')
        count,out=out.split(b'\n',1);n,raw=out.split(b'\n',1)
        self.assertTrue(n.isdigit(),'missing framed native text');end=int(n)
        self.assertIn('Leaf LEAF café',raw[:end].decode('utf-16le'));self.assertEqual(raw[end:],b'0\n')
