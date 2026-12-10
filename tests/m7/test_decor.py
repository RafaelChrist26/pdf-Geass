import unittest
from test_content import job,pdf,rows
from test_image_edit import pixel,image
class Decor(unittest.TestCase):
    def test_text_decorations(self):
        for op in ('header','footer','watermark','bates','stamp'):
            with self.subTest(op=op):
                r=job(op,[pdf()],[1,3],content={'value':'Trial'})
                self.assertEqual(r.returncode,0,r.stderr);pages,text=rows(r.stdout);self.assertIn('Leaf LEAF',text)
                if op=='stamp':
                    detail,_=rows(r.stdout,'--pixels');self.assertEqual(detail[0]['annotations'][0]['subtype'],'Stamp');self.assertFalse(detail[1]['annotations'])
                else:
                    for n,i in [(1,0),(2,2)]:
                        want='Trial'+str(n).zfill(6) if op=='bates' else 'Trial'
                        self.assertIn(want,pages[i]['text']);self.assertIn(want,text)
    def test_background_behind_image(self):
        r=job('background',[image(b'\xff\0\0')],[1],content={'value':'00ff00'})
        self.assertEqual(r.returncode,0,r.stderr);self.assertEqual(pixel(r.stdout,0,0),b'\0\xff\0');self.assertEqual(pixel(r.stdout,7,7),b'\xff\0\0')
