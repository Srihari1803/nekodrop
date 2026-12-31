"""Generate original, antialiased MSIX PNG logos using the Python standard library."""
import math
import pathlib
import struct
import sys
import zlib

OUT = pathlib.Path(sys.argv[1])
OUT.mkdir(parents=True, exist_ok=True)

def segment_distance(x, y, x1, y1, x2, y2):
    dx, dy = x2-x1, y2-y1
    t = max(0, min(1, ((x-x1)*dx+(y-y1)*dy)/(dx*dx+dy*dy)))
    return math.hypot(x-x1-t*dx, y-y1-t*dy)

def shade(x, y):
    # A distinct abstract L-shaped flight path, on a dark blue gradient.
    radius = 0.17
    dx, dy = max(abs(x-.5)-(.5-radius), 0), max(abs(y-.5)-(.5-radius), 0)
    if math.hypot(dx, dy) > radius:
        return (0, 0, 0, 0)
    if min(segment_distance(x,y,.27,.25,.27,.69), segment_distance(x,y,.27,.69,.70,.69)) < .063:
        return (215, 239, 255, 255)
    if min(segment_distance(x,y,.47,.45,.73,.19), segment_distance(x,y,.59,.19,.73,.19),
           segment_distance(x,y,.73,.19,.73,.33)) < .041:
        return (102, 194, 248, 255)
    return (int(22+27*x), int(46+47*y), int(76+58*(1-x)), 255)

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind+data)&0xffffffff)

def render(name, size):
    raw = bytearray()
    for y in range(size):
        raw.append(0)
        for x in range(size):
            colors=[shade((x+(a+.5)/4)/size, (y+(b+.5)/4)/size) for a in range(4) for b in range(4)]
            raw.extend(round(sum(c[i] for c in colors)/16) for i in range(4))
    png=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",size,size,8,6,0,0,0))+chunk(b"IDAT",zlib.compress(raw,9))+chunk(b"IEND",b"")
    (OUT/name).write_bytes(png)

for filename, size in [("StoreLogo.png",50), ("Square44x44Logo.png",44), ("Square150x150Logo.png",150)]:
    render(filename,size)
