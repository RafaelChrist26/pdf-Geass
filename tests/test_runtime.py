import os, pathlib, shutil, subprocess, tempfile, unittest
RUNTIME = pathlib.Path(os.getenv('IG_RUNTIME') or pathlib.Path(__file__).resolve().parents[1] / 'src-tauri/runtime')
WORKER = RUNTIME / ('ig-worker.exe' if os.name == 'nt' else 'ig-worker')

class Package(unittest.TestCase):
    def test_missing_companion_fails(self):
        if os.name == 'nt':
            import ctypes
            ctypes.windll.kernel32.SetErrorMode(1)
        with tempfile.TemporaryDirectory() as directory:
            standalone=shutil.copy2(WORKER,directory)
            run=subprocess.run([standalone,'--probe'],cwd=directory,capture_output=True,timeout=8)
            self.assertNotEqual(run.returncode,0)
    def test_native_probe(self):
        self.assertEqual(subprocess.check_output([WORKER, '--probe'], cwd=RUNTIME.parent).strip(), b'pdfium-ready')
