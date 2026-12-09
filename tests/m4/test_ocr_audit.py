"""Fail closed even if the unapproved library has a benign-looking filename."""
import sys,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts'))
from ocr_audit import check_components, verify_tree, windows_without_ocr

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
    def test_windows_rejects_ocr_payload_or_unknown_binary(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);(root/'pdfium.dll').touch();windows_without_ocr(root)
            for name in ('ocr/ig-ocr.exe','ind.traineddata','ig-layer.exe','jbig.dll','licenses/renamed.bin','notices/extra.DLL'):
                with self.subTest(name=name):
                    f=root/name;f.parent.mkdir(exist_ok=True);f.write_bytes(b'MZ')
                    with self.assertRaises(ValueError):windows_without_ocr(root)
                    f.unlink()
                    if f.parent!=root:f.parent.rmdir()
    def test_reviewed_licenses(self):
        check_components({'tesseract':'Apache-2.0','leptonica':'BSD-2-Clause + permissive notices'})
