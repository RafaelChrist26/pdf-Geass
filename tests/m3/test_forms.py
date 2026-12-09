from test_pages import ROOT,job,pdf
import json,subprocess,tempfile,unittest
from pathlib import Path

class Forms(unittest.TestCase):
    def test_create_fill_flatten_all_types(self):
        source=pdf();current=source
        defs=[('text','Owner','Halo é',[]),('checkbox','Accept','Yes',[]),
              ('radio','Size','Large',['Small','Large']),('dropdown','Color','Green',['Red','Green'])]
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'form.pdf'
            for i,(kind,name,value,choices) in enumerate(defs):
                opts=dict(kind=kind,name=name,value='',choices=choices)
                res=job('create',[current],[1],rect=[18,20+i*33,180,48+i*33],form=opts)
                self.assertEqual(res.returncode,0,res.stderr);current=res.stdout
                res=job('fill',[current],[],form=dict(opts,value=value))
                self.assertEqual(res.returncode,0,res.stderr);current=res.stdout
            path.write_bytes(current)
            def fields():return json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-form.mjs',path]).decode().strip().splitlines()[-1])
            got=fields();self.assertEqual({a['name'] for a in got},{d[1] for d in defs})
            for kind,name,value,_ in defs:
                self.assertTrue(all(a['value']==value for a in got if a['name']==name),(name,got))
            def raster(name):
                out=Path(tmp)/name;subprocess.run(['pdftoppm','-singlefile','-r','100','-f','1','-l','1',path,out],check=True)
                return out.with_suffix('.ppm').read_bytes()
            before=raster('before')
            res=job('flatten',[current],[]);self.assertEqual(res.returncode,0,res.stderr)
            path.write_bytes(res.stdout);self.assertEqual(fields(),[])
            self.assertEqual(raster('after'),before)
            text=subprocess.check_output(['pdftotext',path,'-']).decode();self.assertIn('Halo é',text);self.assertIn('Green',text)
            self.assertEqual(source,pdf())
    def test_invalid_form_input(self):
        r=job('create',[pdf()],[1],rect=[10,30,90,55],form=dict(kind='dropdown',name='Fruit',choices=['Apple','Pear'],value=''))
        self.assertEqual(r.returncode,0,r.stderr)
        for name,val in [('Fruit','Banana'),('Missing','Apple')]:
            fail=job('fill',[r.stdout],[],form=dict(kind='dropdown',name=name,value=val,choices=[]))
            self.assertNotEqual(fail.returncode,0);self.assertEqual(fail.stdout,b'')
if __name__=='__main__':unittest.main()
