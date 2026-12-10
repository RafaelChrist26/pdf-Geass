import unittest
from test_content import pdf,job,rows
def fields():
    s=pdf()
    for name,value in [('Units','3'),('Rate','14'),('Total','0')]:
        r=job('create',[s],[1],rect=[10,10,80,30],form={'kind':'text','name':name,'value':value,'choices':[]});r.check_returncode();s=r.stdout
    return s
class Calculation(unittest.TestCase):
    def test_bounded_expression_and_range(self):
        s=fields();r=job('calculate',[s],content={'original':'Total','value':'Units * Rate','min':0,'max':50})
        self.assertEqual(r.returncode,0,r.stderr);a,_=rows(r.stdout,'--pixels');self.assertEqual(next(v['fieldValue'] for v in a[0]['annotations'] if v.get('fieldName')=='Total'),'42')
        for expr,hi in [('Units * Rate',40),('fetch(Units)',50),('Units / 0',50),('999999999999999999 * 99',50)]:
            bad=job('calculate',[s],content={'original':'Total','value':expr,'min':0,'max':hi});self.assertNotEqual(bad.returncode,0);self.assertFalse(bad.stdout)
