"""Real FreeText: semantic contents and raster from both readers, no fallback glyphs."""
import json, subprocess, tempfile, unittest
from pathlib import Path
from test_writer import ROOT, pdf, WRITER, READER, HERE, run, compare
import re

class Font(unittest.TestCase):
    def test_subset_and_contents(self):
        text='Halo, ini teks é ñ'
        with tempfile.TemporaryDirectory() as tmp:
            base=Path(tmp)/'base.pdf';base.write_bytes(pdf())
            out=Path(tmp)/'copy.pdf'
            run(WRITER,base,out,'FreeTextID',text)
            self.assertTrue(out.read_bytes().startswith(base.read_bytes()))
            objects=out.read_bytes()[len(base.read_bytes()):]
            self.assertRegex(objects,rb'/BaseFont\s*/[A-Z]{6}\+Roboto-Regular')
            self.assertRegex(objects,rb'/ToUnicode\s+\d+ 0 R')
            fontref=int(re.search(rb'/FontFile2\s+(\d+) 0 R',objects)[1])
            embedded=re.search(rb'(?:^|\n)'+str(fontref).encode()+rb' 0 obj\s*<<(.*?)>>\s*stream\r?\n',objects,re.S)
            self.assertIsNotNone(embedded)
            length=int(re.search(rb'/Length1\s+(\d+)',embedded[1])[1])
            raw=objects[embedded.end():embedded.end()+length]
            self.assertEqual(raw[:4],b'\0\1\0\0')
            self.assertLess(length,(ROOT/'src-tauri/annotation-writer/assets/Roboto-Regular.ttf').stat().st_size//2)
            js=Path(tmp)/'js.ppm'
            for cmd in [(READER,out),('node',HERE/'read.mjs',out,js)]:
                a=json.loads(run(*cmd).decode().strip().splitlines()[-1])[0]
                self.assertEqual(a['type'],'FreeText');self.assertTrue(a['ap'])
                self.assertEqual(a['text'],text)
            run('pdftoppm','-f','1','-l','1','-singlefile','-r','144',out,Path(tmp)/'pp')
            compare(self,js,Path(tmp)/'pp.ppm',12,width=176)
            bad=subprocess.run([WRITER,base,Path(tmp)/'bad.pdf','FreeTextID','missing \U0010ffff'],capture_output=True)
            self.assertNotEqual(bad.returncode,0);self.assertIn(b'U+10FFFF',bad.stderr)
            self.assertFalse((Path(tmp)/'bad.pdf').exists())
if __name__=='__main__':unittest.main()
