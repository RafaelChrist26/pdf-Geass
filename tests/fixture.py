"""Original deterministic PDF; no external fonts, images or document metadata."""
import zlib
def pdf(raw_image=False):
    objs = []
    def add(s):
        objs.append(s.encode() if isinstance(s, str) else s)
        return len(objs)
    def stream(data, attr=''):
        return add(f'<< {attr} /Length {len(data)} >>\nstream\n'.encode() + data + b'\nendstream')
    add('<< /Type /Catalog /Pages 2 0 R >>')
    add('<< /Type /Pages /Count 3 /Kids [4 0 R 6 0 R 8 0 R] >>')
    add('<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>')
    def page(content, box, extra='', image=False):
        res = '/XObject << /Im 10 0 R >>' if image else '/Font << /F 3 0 R >>'
        add(f'<< /Type /Page /Parent 2 0 R /MediaBox [{box}] {extra} /Resources << {res} >> /Contents {content} 0 R >>')
    page(5,'0 0 200 300')
    stream(b'1 0 0 rg 10 10 40 50 re f 0 g BT /F 18 Tf 20 180 Td (Leaf LEAF caf\\351) Tj ET')
    page(7,'0 0 300 400','/Rotate 90 /CropBox [20 30 220 330]')
    stream(b'BT /F 18 Tf 40 220 Td (leaf) Tj ET')
    page(9,'0 0 1200 1800',image=True)
    stream(b'q 1200 0 0 1800 0 0 cm /Im Do Q')
    row = bytes(range(256))*8
    image=row*3072
    stream(image if raw_image else zlib.compress(image), '/Type /XObject /Subtype /Image /Width 2048 /Height 3072 /ColorSpace /DeviceGray /BitsPerComponent 8'+('' if raw_image else ' /Filter /FlateDecode'))
    out = bytearray(b'%PDF-1.7\n')
    offsets = [0]
    for n, obj in enumerate(objs, 1):
        offsets.append(len(out))
        out.extend(f'{n} 0 obj\n'.encode()+obj+b'\nendobj\n')
    start = len(out)
    out.extend(f'xref\n0 {len(offsets)}\n0000000000 65535 f \n'.encode())
    for offset in offsets[1:]:
        out.extend(f'{offset:010d} 00000 n \n'.encode())
    out.extend(f'trailer\n<< /Size {len(offsets)} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n'.encode())
    return bytes(out)
if __name__ == '__main__':
    import sys, pathlib
    pathlib.Path(sys.argv[1]).write_bytes(pdf())
