"""Product writer protocol (stdin: little-endian JSON length, JSON, PDF)."""
import json, re, struct, subprocess, sys, tempfile, unittest
from pathlib import Path
from test_writer import pdf, ROOT, EXE, HERE, READER, run, xref_offset, xref_stream

sys.path.insert(0,str(ROOT/'tests/m3'))
from test_pages import locked_pdf

WORKER=ROOT/f'src-tauri/target/debug/ig-write{EXE}'
def job(mode,source,marks,base_len=None):
    request=json.dumps(dict(mode=mode,marks=marks,base_len=base_len)).encode()
    return subprocess.run([WORKER],input=struct.pack('<I',len(request))+request+source,capture_output=True,timeout=20)
def mark(kind,page=0):
    points=[[20,210],[80,240]]
    if kind=='Polygon' or kind=='Ink': points.insert(1,[90,225])
    return dict(kind=kind,page=page,points=points,id='test-'+kind,text='Halo, ini teks é ñ')
class Batch(unittest.TestCase):
    def test_one_revision_all_subtypes_then_verify(self):
        marks=[mark(k) for k in ['Highlight','Underline','StrikeOut','Text','FreeText','Square','Circle','Line','Polygon','Ink']]
        marks.append(dict(mark('Square',1),id='rotated-page'))
        source=pdf()
        result=job('append',source,marks)
        self.assertEqual(result.returncode,0,result.stderr);self.assertTrue(result.stdout.startswith(source))
        self.assertEqual(result.stdout[len(source):].count(b'startxref'),1)
        self.assertEqual(job('verify',result.stdout,marks,len(source)).returncode,0)
        self.assertNotEqual(job('verify',source,marks).returncode,0)
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'out.pdf';path.write_bytes(result.stdout)
            for command in [(READER,path),('node',HERE/'read.mjs',path)]:
                seen=json.loads(run(*command).decode().strip().splitlines()[-1])
                self.assertEqual([a['type'] for a in seen],[m['kind'] for m in marks[:-1]])
                self.assertTrue(all(a['ap'] for a in seen))
    def test_indirect_existing_annots_survive_successive_revisions(self):
        for source in (pdf(),xref_stream(pdf())):
            for i in range(2):
                marks=[dict(mark('Square'),id=f'copy-{i}')]
                update=job('append',source,marks)
                self.assertEqual(update.returncode,0,update.stderr)
                out=update.stdout;self.assertTrue(out.startswith(source))
                self.assertEqual(int(re.search(rb'/Prev\s+(\d+)',out[xref_offset(out):])[1]),xref_offset(source))
                seen=[dict(mark('Square'),id=f'copy-{j}') for j in range(i+1)]
                self.assertEqual(job('verify',out,seen,len(source)).returncode,0)
                source=out
    def test_verify_rejects_lost_eof_and_wrong_parent(self):
        source=pdf();marks=[mark('Line')]
        out=job('append',source,marks).stdout
        for bad in [out[:-5],out[:len(source)]+out[len(source):].replace(b'/Prev',b'/Fake')]:
            self.assertNotEqual(job('verify',bad,marks,len(source)).returncode,0)
        self.assertNotEqual(job('verify',out,marks,len(out)).returncode,0)
    def test_rejects_damaged_encrypted_and_signed(self):
        source=pdf();start=xref_offset(source)
        damaged=source.replace(str(start).encode()+b'\n%%EOF',b'0\n%%EOF')
        # Synthetic certification marker in catalog; adjust xref via equal-length replacement.
        signed=source.replace(b'/Type /Catalog',b'/Perms << >>  ')
        for bad in [damaged,source[:start],signed,locked_pdf()]:
            result=job('append',bad,[mark('Square')])
            self.assertNotEqual(result.returncode,0);self.assertEqual(result.stdout,b'')
    def test_invalid_mark_or_id_fails_without_bytes(self):
        for marks in [[],[mark('Square'),mark('Square')],[dict(mark('Ink'),points=[])],[mark('Fake')]]:
            self.assertNotEqual(job('append',pdf(),marks).returncode,0)
if __name__=='__main__': unittest.main()
