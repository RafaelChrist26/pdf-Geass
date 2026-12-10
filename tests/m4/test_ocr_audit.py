"""Fail closed even if the unapproved library has a benign-looking filename."""
import sys,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts'))
from ocr_audit import check_components, verify_tree, windows_runtime

class Audit(unittest.TestCase):
    def test_new_or_copyleft_component_blocks_build(self):
        for name,license in [('jbigkit','GPL-2.0'),('engine','AGPL-3.0'),('extra','MIT'),('tesseract','UNKNOWN'),('leptonica','BSD-2-Clause OR GPL-3.0')]:
            with self.subTest(name=name,license=license),self.assertRaises(ValueError):
                check_components({name:license})
    def test_staged_tree_drift(self):
        import hashlib,tempfile
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);p=root/'ig-ocr';p.write_bytes(b'worker')
            recorded={'ig-ocr':hashlib.sha256(p.read_bytes()).hexdigest()}
            verify_tree(root,recorded)
            (root/'jbig.dll').touch()
            with self.assertRaises(ValueError):verify_tree(root,recorded)
            (root/'jbig.dll').unlink();p.write_bytes(b'replaced')
            with self.assertRaises(ValueError):verify_tree(root,recorded)
    def test_windows_allows_only_the_system_ocr_wrapper(self):
        import tempfile
        from unittest import mock
        import ocr_audit
        patcher=mock.patch.object(ocr_audit,'WRAPPER_IMPORTS',None);patcher.start();self.addCleanup(patcher.stop)  # fake MZ stubs here; real imports are checked in CI
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);(root/'pdfium.dll').touch();windows_runtime(root)
            (root/'ocr').mkdir();(root/'ocr/ig-ocr.exe').write_bytes(b'MZ');(root/'ig-layer.exe').write_bytes(b'MZ');windows_runtime(root)
            for name in ('ocr/tesseract.exe','ocr/eng.traineddata','ocr/ind.traineddata','ocr/jbig.dll','ocr/ig-ocr.dll','ig-ocr.exe','ind.traineddata','jbig.dll','licenses/renamed.bin','notices/extra.DLL','ocr/sub/ig-ocr.exe'):
                with self.subTest(name=name):
                    f=root/name;f.parent.mkdir(parents=True,exist_ok=True);f.write_bytes(b'MZ')
                    with self.assertRaises(ValueError):windows_runtime(root)
                    f.unlink()
                    if f.parent not in (root,root/'ocr'):f.parent.rmdir()
    def test_reviewed_licenses(self):
        check_components({'tesseract':'Apache-2.0','leptonica':'BSD-2-Clause + permissive notices'})
