import json, unittest
from fixture import pdf
from test_open import session

class Render(unittest.TestCase):
    def test_page_geometry_and_pixels(self):
        raw=session(pdf(), b'size 0\nsize 1\ntile 0 200 300 0 0 200 300\n').stdout
        count,a,b,size,pixels=raw.split(b'\n',4)
        self.assertEqual(json.loads(a),[200,300])
        self.assertEqual(json.loads(b),[300,200])
        self.assertEqual(len(pixels),200*300*4)
        self.assertEqual(int(size),len(pixels))
        def pixel(x,y): return pixels[(y*200+x)*4:(y*200+x+1)*4]
        self.assertEqual(pixel(30,270),bytes([255,0,0,255]))
        self.assertEqual(pixel(2,2),bytes([255]*4))
    def test_reject_bad_page_and_tile(self):
        raw=session(pdf(), b'size -1\ntile 0 9000 9000 0 0 9000 9000\n').stdout
        self.assertEqual(raw,b'3\nERR\nERR\n')
