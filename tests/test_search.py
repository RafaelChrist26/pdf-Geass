import json,unittest
from fixture import pdf
from test_open import session
def find(needle):
    words=' '.join(str(ord(c)) for c in needle)
    lines=session(pdf(),''.join(f'find {i} {words}\n' for i in range(3)).encode()).stdout.splitlines()
    return list(map(json.loads,lines[1:]))
class Search(unittest.TestCase):
    def test_case_unicode_rotation_scan(self):
        a,b,c=find('LeAf')
        self.assertEqual([len(a),len(b),len(c)],[2,1,0])
        x,y,r,bottom=a[0][0]
        self.assertAlmostEqual(x,.1,delta=.03)
        self.assertAlmostEqual(y,.36,delta=.03)
        self.assertGreater(r,x);self.assertGreater(bottom,y)
        self.assertAlmostEqual(b[0][0][0],.63,delta=.03)
        self.assertEqual(len(find('café')[0]),1)
    def test_no_match(self):
        self.assertEqual(find('absent'),[[],[],[]])
