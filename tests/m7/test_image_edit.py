import subprocess,tempfile,unittest
from pathlib import Path
from test_content import job,rows
def image(rgb):
    content=b'q 8 0 0 8 2 2 cm /Im Do Q'
    objects=[b'<< /Type /Catalog /Pages 2 0 R >>',b'<< /Type /Pages /Kids [3 0 R] /Count 1 >>',b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 12 12] /Resources << /XObject << /Im 5 0 R >> >> /Contents 4 0 R >>',b'<< /Length %d >>\nstream\n'%len(content)+content+b'\nendstream',b'<< /Type /XObject /Subtype /Image /Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceRGB /Length 3 >>\nstream\n'+rgb+b'\nendstream']
    data=bytearray(b'%PDF-1.7\n');offset=[]
    for i,o in enumerate(objects,1):offset.append(len(data));data+=b'%d 0 obj\n'%i+o+b'\nendobj\n'
    x=len(data);data+=b'xref\n0 6\n0000000000 65535 f \n'
    for off in offset:data+=b'%010d 00000 n \n'%off
    return bytes(data+b'trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n'%x)
def pixel(pdf,x,y):
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)/'a.pdf';p.write_bytes(pdf);b=subprocess.check_output(['pdftoppm','-r','72','-aa','no',p]).split(b'\n',3)[3];off=(y*12+x)*3;return b[off:off+3]
class Images(unittest.TestCase):
    def test_bbox_clip_and_replacement(self):
        red,blue,white=bytes([255,0,0]),bytes([0,0,255]),b'\xff'*3
        src=image(red);self.assertEqual(pixel(src,3,7),red)
        for op,inputs,box in [('image-place',[src],[6,2,10,8]),('image-crop',[src],[6,2,10,8]),('image-replace',[src,image(blue)],None)]:
            with self.subTest(op=op):
                r=job(op,inputs,[1],rect=box);self.assertEqual(r.returncode,0,r.stderr);self.assertEqual(len(rows(r.stdout)[0]),1)
                self.assertEqual(pixel(r.stdout,3,7),blue if box is None else white)
                self.assertEqual(pixel(r.stdout,7,7),blue if box is None else red)
