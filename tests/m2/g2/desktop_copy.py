"""Independently inspect the file actually published by the desktop test, not a writer specimen."""
import json, subprocess, sys, unittest
from pathlib import Path
from test_writer import READER,HERE,run
from raster import compare,ppm
def check(path):
    case=unittest.TestCase()
    for page,expected in [
        (1,['Highlight','Underline','StrikeOut','Text','FreeText','Line','Polygon','Circle','Ink']),
        (2,['Square'])
    ]:
        js=path.with_name(f'p{page}js.ppm');prefix=path.with_name(f'p{page}pop')
        for cmd in [(READER,path,str(page)),('node',HERE/'read.mjs',path,js,str(page))]:
            data=json.loads(run(*cmd).decode().strip().splitlines()[-1])
            case.assertEqual([a['type'] for a in data],expected)
            case.assertTrue(all(a['ap'] for a in data))
            if page==1:case.assertEqual(data[4]['text'],'Halo, ini teks é ñ')
        run('pdftoppm','-cropbox','-f',str(page),'-l',str(page),'-singlefile','-r','144',path,prefix)
        if page==1:compare(case,js,prefix.with_suffix('.ppm'),12,width=176)
        else:
            for img in [js,prefix.with_suffix('.ppm')]:
                w,h,px=ppm(img);case.assertEqual((w,h),(600,400))
                # Pointer gesture in display space, crop and Rotate 90 already applied by reader.
                for x,y in [(180,60),(90,138),(300,138),(180,200)]:
                    case.assertTrue(any(px[(v*w+u)*3+1]>px[(v*w+u)*3]+35 for u in range(x-5,x+6) for v in range(y-5,y+6)),f'rotated square edge {x},{y}')
if __name__=='__main__':check(Path(sys.argv[1]))
