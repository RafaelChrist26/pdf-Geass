import json,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
class IdleConfiguration(unittest.TestCase):
    def test_windows_requests_no_optional_background_networking(self):
        config=json.loads((ROOT/'src-tauri/tauri.conf.json').read_text())
        args=config['app']['windows'][0].get('additionalBrowserArgs','').split()
        self.assertIn('--disable-background-networking',args)
        self.assertFalse(any(a.startswith(('--proxy','--host-resolver','--ignore-certificate','--disable-web-security')) for a in args))
