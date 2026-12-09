"""Identical candidate bytes opened by each external engine, not by the writer."""
import json, os, re, subprocess, sys, tempfile, unittest
from pathlib import Path
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent))
from test_incremental import pdf,xref_stream,xref_offset
from raster import compare
ROOT=HERE.parents[2]
EXE='.exe' if os.name=='nt' else ''
WRITER=ROOT/f'src-tauri/target/debug/examples/g2{EXE}'
READER=ROOT/f'.cache/m2/g2-read{EXE}'
TYPES=['Line','Polygon','Highlight','Underline','StrikeOut','Text','FreeText','Square','Circle','Ink']

def run(*args):
    return subprocess.check_output(args,timeout=30)

def record(kind,x):
    r={'type':kind,'ap':True,'Rect':[x,210,x+60,240]}
    if kind=='Line': r['L']=[x+4,214,x+56,236]
    if kind=='Polygon': r['Vertices']=[x+4,214,x+56,214,x+28,236]
    if kind in ['Highlight','Underline','StrikeOut']: r['QuadPoints']=[x+4,236,x+56,236,x+4,214,x+56,214]
    if kind=='Ink': r['InkList']=[[x+4,214,x+16,232,x+28,218],[x+34,218,x+50,234]]
    return r

class Gate(unittest.TestCase):
    def test_round_trip(self):
        scores={kind:[] for kind in TYPES}
        for source0 in [pdf(),xref_stream(pdf())]:
            for kind in TYPES:
                with self.subTest(kind=kind,xref=xref_offset(source0)), tempfile.TemporaryDirectory() as tmp:
                    path=Path(tmp)/'source.pdf';path.write_bytes(source0)
                    expected=[]
                    for i,x in enumerate([12,112]):
                        out=Path(tmp)/f'copy-{i}.pdf'
                        source=path.read_bytes()
                        run(WRITER,path,out,kind,str(x))
                        candidate=out.read_bytes()
                        self.assertEqual(path.read_bytes(),source)
                        self.assertTrue(candidate.startswith(source))
                        xref=xref_offset(candidate)
                        self.assertGreaterEqual(xref,len(source))
                        self.assertEqual(int(re.search(rb'/Prev\s+(\d+)',candidate[xref:])[1]),xref_offset(source))
                        expected.append(record(kind,x))
                        js=Path(tmp)/'js.ppm';prefix=Path(tmp)/'pop'
                        for cmd in [(READER,out),('node',HERE/'read.mjs',out,js)]:
                            seen=json.loads(run(*cmd).decode().strip().splitlines()[-1])
                            self.assertEqual(seen,expected)
                        run('pdftoppm','-f','1','-l','1','-singlefile','-r','144',out,prefix)
                        for item in expected:
                            scores[kind].append(compare(self,js,prefix.with_suffix('.ppm'),item['Rect'][0]))
                        path=out
        for kind,values in scores.items():
            if values:
                print(f'{kind}: {len(values)} ROI; min IoU={min(i for i,_ in values):.4f}, max RGB MAE={max(m for _,m in values):.4f}')

    def test_never_overwrite(self):
        with tempfile.TemporaryDirectory() as tmp:
            src=Path(tmp)/'base.pdf';src.write_bytes(pdf())
            existing=Path(tmp)/'keep.pdf';existing.write_bytes(b'keep')
            for target in [existing,src]:
                self.assertNotEqual(subprocess.run([WRITER,src,target,'Line','12']).returncode,0)
            self.assertEqual(src.read_bytes(),pdf());self.assertEqual(existing.read_bytes(),b'keep')
            src.write_bytes(b'not a PDF')
            out=Path(tmp)/'should-not-exist.pdf'
            self.assertNotEqual(subprocess.run([WRITER,src,out,'Line','12']).returncode,0)
            self.assertFalse(out.exists())
if __name__=='__main__': unittest.main()
