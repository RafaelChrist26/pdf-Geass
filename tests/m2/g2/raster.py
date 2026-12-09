"""Compare 144 dpi RGB pixels inside each specimen, away from page content.
Ignore antialias-only pixels; require colored ink, overlap and color agreement.
"""
def ppm(path):
    magic, size, depth, pixels=path.read_bytes().split(b'\n',3)
    width,height=map(int,size.split())
    assert (magic,depth,len(pixels))==(b'P6',b'255',width*height*3)
    return width,height,pixels

def compare(case,pdfjs,poppler,x,width=60):
    w,h,a=ppm(pdfjs); v,z,b=ppm(poppler)
    case.assertEqual((w,h),(400,600));case.assertEqual((w,h),(v,z))
    both=union=distance=colored=0
    for y in range(h-240*2,h-210*2):
        for u in range(x*2,(x+width)*2):
            j=(y*w+u)*3
            p=a[j:j+3];q=b[j:j+3]
            m=min(p)<210;n=min(q)<210
            if not(m or n): continue
            union+=1;both+=m and n
            colored+=p[1]>p[0]+25 and q[1]>q[0]+25
            distance+=sum(abs(i-j) for i,j in zip(p,q))
    case.assertGreater(colored,45,'no emerald AP visible in both renders')
    case.assertGreaterEqual(both/union,.86,'ink-mask IoU')
    mae=distance/(union*3*255)
    case.assertLessEqual(mae,.16,'RGB MAE on ink union')
    return both/union,mae
