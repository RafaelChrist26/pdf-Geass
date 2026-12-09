import sys, unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts'))
from ocr_audit import map_symbols

HEADER=' Address         Publics by Value              Rva+Base               Lib:Object'
ROW=' 0001:00000010       ?word@@YAXXZ              0000000140001010 f   '
def parse(public,static=()):
    return map_symbols([' Start Length Name Class',' 0001:00000000 00000100H .text CODE',HEADER,'',*public,' entry point at 0001:00000000',' Static symbols','',*static])

class Map(unittest.TestCase):
    def test_public_and_static(self):
        rows=parse([ROW+'tesseract55:word.obj'],[ROW+'*'])
        self.assertEqual([x['origin'] for x in rows],['tesseract55:word.obj']*2)
        self.assertEqual([x['table'] for x in rows],['public','static'])
        self.assertNotEqual(rows[0]['line'],rows[1]['line'])
    def test_failure_keeps_resolved_and_unresolved_rows(self):
        rows=[]
        with self.assertRaisesRegex(ValueError,'Unattributed object'):
            map_symbols([HEADER,ROW+'* Linker Defined Symbol *',ROW.replace('word','other')+'ocr.obj'],rows.extend)
        self.assertEqual([(r['symbol'],r['origin']) for r in rows],[('?word@@YAXXZ',None),('?other@@YAXXZ','ocr.obj')])
    def test_unknown_or_ambiguous_fails(self):
        for pub,stat in [([ROW+'*'],[]),([ROW+'*'],[ROW.replace('word','alias')+'ocr.obj']),([ROW+'*'],[ROW+'tesseract55:x.obj',ROW+'ocr.obj']),([ROW+'tesseract55:*'],[]),([ROW+'foo.obj *'],[]),([ROW+''],[]),([ROW+'ocr.obj'],[' 0002:00000000 broken'])]:
            with self.subTest(pub=pub,stat=stat),self.assertRaises(ValueError):parse(pub,stat)
