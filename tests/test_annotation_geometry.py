import json, unittest
from test_open import session
from fixture import pdf

class Geometry(unittest.TestCase):
    def test_viewport_inverse_on_rotated_crop(self):
        raw=session(pdf(),b'geometry 0\ngeometry 1\npermit 0\n').stdout.splitlines()
        self.assertEqual(json.loads(raw[1]),[[0,300],[200,300],[0,0]])
        self.assertEqual(json.loads(raw[2]),[[20,30],[20,330],[220,30]])
        self.assertEqual(raw[3],b'1')
    def test_selection_uses_characters_not_drag_box(self):
        raw=session(pdf(),b'select 0 23 184 53 184\nselect 2 10 10 20 20\n').stdout.splitlines()
        rects=json.loads(raw[1]);self.assertEqual(len(rects),1)
        l,b,r,t=rects[0];self.assertLess(l,23);self.assertGreater(t,b+8);self.assertGreater(r,l+20)
        self.assertEqual(json.loads(raw[2]),[])
