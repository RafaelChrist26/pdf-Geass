"""Original shared text stream; no real documents or fonts embedded."""
def document(pages=1001):
    kids=' '.join(f'{n+5} 0 R' for n in range(pages))
    stream=b'BT /F 12 Tf 10 60 Td (Synthetic page) Tj ET'
    objs=[b'<< /Type /Catalog /Pages 2 0 R >>',f'<< /Type /Pages /Kids [{kids}] /Count {pages} >>'.encode(),
          b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',b'<< /Length %d >>\nstream\n'%len(stream)+stream+b'\nendstream']
    objs += [b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] /Resources << /Font << /F 3 0 R >> >> /Contents 4 0 R >>']*pages
    data=bytearray(b'%PDF-1.7\n');offsets=[]
    for n,o in enumerate(objs,1):
        offsets.append(len(data));data.extend(b'%d 0 obj\n'%n+o+b'\nendobj\n')
    x=len(data);data.extend(b'xref\n0 %d\n0000000000 65535 f \n'%(len(objs)+1))
    for pos in offsets:data.extend(b'%010d 00000 n \n'%pos)
    data.extend(b'trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n'%(len(objs)+1,x))
    return bytes(data)
