"""Writer feasibility gate. Only synthetic inputs and temporary output; no product save API."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from fixture import pdf


def xref_offset(data):
    return int(re.search(rb'startxref\s+(\d+)\s+%%EOF\s*$', data)[1])


def xref_stream(data):
    start = xref_offset(data)
    offsets = [int(n) for n in re.findall(rb'^(\d{10}) 00000 n', data[start:], re.M)]
    entries = b'\x00' + bytes(4) + b'\xff\xff'
    for pos in offsets + [start]:
        entries += b'\x01' + pos.to_bytes(4, 'big') + bytes(2)
    n = len(offsets) + 1
    return (data[:start] + f'{n} 0 obj\n<< /Type /XRef /W [1 4 2] /Root 1 0 R /Size {n+1} /Length {len(entries)} >>\nstream\n'.encode()
            + entries + f'\nendstream\nendobj\nstartxref\n{start}\n%%EOF\n'.encode())


class Incremental(unittest.TestCase):
    def test_two_revisions_and_two_independent_readers(self):
        import gi
        gi.require_version('Poppler', '0.18')
        from gi.repository import Poppler
        for kind, original in [('table', pdf()), ('stream', xref_stream(pdf()))]:
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as tmp:
                source = original
                for rev in (1, 2):
                    candidate = subprocess.run([os.environ['IG_M2_PROBE']], input=source, stdout=subprocess.PIPE,
                                               check=True, timeout=10).stdout
                    self.assertGreater(len(candidate), len(source))
                    self.assertTrue(candidate.startswith(source), 'rewritten prefix: reject candidate')
                    new_xref = xref_offset(candidate)
                    self.assertGreaterEqual(new_xref, len(source))
                    self.assertEqual(int(re.search(rb'/Prev\s+(\d+)\b', candidate[new_xref:])[1]), xref_offset(source))
                    path = Path(tmp) / f'rev{rev}.pdf'
                    path.write_bytes(candidate)
                    doc = Poppler.Document.new_from_file(path.as_uri(), None)
                    annots = doc.get_page(0).get_annot_mapping()
                    self.assertEqual([(a.annot.get_annot_type(), a.annot.get_contents()) for a in annots],
                                     [(Poppler.AnnotType.TEXT, 'M2 probe')] * rev)
                    result = subprocess.check_output(['node', HERE/'read-note.mjs', path], text=True, timeout=20)
                    self.assertEqual(json.loads(result.strip().splitlines()[-1]), [['Text', 'M2 probe']] * rev)
                    source = candidate

if __name__ == '__main__': unittest.main()
