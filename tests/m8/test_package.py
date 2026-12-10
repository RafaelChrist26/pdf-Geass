import importlib.util,tempfile,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
class Payload(unittest.TestCase):
    def test_reject_extra_changed_or_missing(self):
        spec=importlib.util.spec_from_file_location('audit',ROOT/'scripts/package-audit.py');mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
        with tempfile.TemporaryDirectory() as t:
            a,b=Path(t)/'stage',Path(t)/'installed';a.mkdir();b.mkdir();(a/'ig-pages').write_bytes(b'known');(b/'ig-pages').write_bytes(b'known');mod.verify(a,b)
            (b/'ig-pages').write_bytes(b'other')
            with self.assertRaises(ValueError):mod.verify(a,b)
            (b/'ig-pages').unlink()
            with self.assertRaises(ValueError):mod.verify(a,b)
            (b/'ig-pages').write_bytes(b'known');(b/'unexpected.dll').touch()
            with self.assertRaises(ValueError):mod.verify(a,b)
