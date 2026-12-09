"""Independent low-resolution occupancy golden. Regenerate manually with Poppler."""
from pathlib import Path
import json, subprocess,tempfile
from fixture import pdf
def blocks(rgb,w,h):
    # Per 10x10 cell count colored/dark pixels; insensitive to edge subpixel order.
    out=[]
    for y in range(0,h,10):
        for x in range(0,w,10):
            weight=sum(min(rgb[(j*w+i)*3:(j*w+i)*3+3])<160 for j in range(y,y+10) for i in range(x,x+10))
            if weight: out.append([y//10,x//10,weight])
    return out
if __name__=='__main__':
    gold=[]
    with tempfile.TemporaryDirectory() as d:
        source=Path(d)/'input.pdf';source.write_bytes(pdf())
        subprocess.run(['pdftoppm','-cropbox','-r','72','-f','1','-l','2',source,Path(d)/'page'],check=True)
        for p in sorted(Path(d).glob('*.ppm')):
            _,wh,_,rgb=p.read_bytes().split(b'\n',3);w,h=map(int,wh.split())
            gold.append(blocks(rgb,w,h))
    Path(__file__).with_name('golden.json').write_text(json.dumps(gold)+'\n')
