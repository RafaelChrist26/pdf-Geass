"""M2 feasibility gate: creation of the actual subtype, not just a similar picture."""
import json
import os
import subprocess
import unittest
from test_incremental import pdf, xref_stream


class WriterTypes(unittest.TestCase):
    def test_required_native_subtypes(self):
        for kind, data in [('table', pdf()), ('stream', xref_stream(pdf()))]:
            output = subprocess.check_output([os.environ['IG_M2_PROBE'], '--types'], input=data, timeout=10)
            report = json.loads(output)
            for name in ('Highlight', 'Underline', 'StrikeOut', 'Text', 'FreeText', 'Line',
                         'Square', 'Circle', 'Polygon', 'Ink'):
                with self.subTest(xref=kind, subtype=name):
                    self.assertEqual(report[name], {'declared': True, 'created': True, 'exact': True})


if __name__ == '__main__': unittest.main()
