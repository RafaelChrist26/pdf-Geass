import json,unittest
from pathlib import Path
from golden import blocks
from test_open import session
from fixture import pdf
class Golden(unittest.TestCase):
    def test_poppler_reference(self):
        gold=json.loads(Path(__file__).with_name('golden.json').read_text())
        for p,(w,h) in enumerate([(200,300),(300,200)]):
            rgba=session(pdf(),f'tile {p} {w} {h} 0 0 {w} {h}\n'.encode()).stdout.split(b'\n',2)[2]
            rgb=bytearray(rgba);del rgb[3::4]
            reference={(y,x):n for y,x,n in gold[p]}
            actual={(y,x):n for y,x,n in blocks(rgb,w,h)}
            diff=sum(abs(reference.get(k,0)-actual.get(k,0)) for k in reference.keys()|actual.keys())
            self.assertLess(diff/sum(reference.values()),.28,('ink occupancy',p,diff))
