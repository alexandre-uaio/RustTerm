"""Draws the RustTerm icon (blue rounded square with a white ">_").
No extra libraries needed.
Usage: python make_icon.py            -> rustterm.png (512 px) and rustterm.ico"""
import struct
import sys
import zlib


def icon(n):
    px = bytearray()
    r_corner = n * 0.22
    pad = n * 0.04
    for y in range(n):
        px.append(0)  # PNG filter byte
        for x in range(n):
            # rounded square mask with soft edge
            cx = min(max(x + 0.5, pad + r_corner), n - pad - r_corner)
            cy = min(max(y + 0.5, pad + r_corner), n - pad - r_corner)
            d = ((x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2) ** 0.5
            a = max(0.0, min(1.0, r_corner - d + 0.5))
            t = y / n
            r, g, b = 0x3d - int(20 * t), 0x8b - int(25 * t), 0xfd - int(30 * t)
            # ">" chevron
            u, v = x / n, y / n
            dy = abs(v - 0.5)
            chevron = 0.22 <= u <= 0.50 and dy <= 0.17 and abs((u - 0.22) - (0.17 - dy) * 1.6) <= 0.045
            underscore = 0.52 <= u <= 0.78 and 0.64 <= v <= 0.70
            if chevron or underscore:
                r, g, b = 255, 255, 255
            px += bytes((r, g, b, int(a * 255)))
    def chunk(tag, data):
        return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data) & 0xffffffff)
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', n, n, 8, 6, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(bytes(px), 9)) + chunk(b'IEND', b''))


def ico(sizes, out):
    """Windows .ico holding PNG images (supported since Windows Vista)."""
    pngs = [icon(s) for s in sizes]
    header = struct.pack('<HHH', 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    entries = b''
    for s, data in zip(sizes, pngs):
        entries += struct.pack('<BBBBHHII', s % 256, s % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    open(out, 'wb').write(header + entries + b''.join(pngs))
    print('wrote', out)


if __name__ == '__main__':
    import os
    here = os.path.dirname(os.path.abspath(__file__))
    open(here + '/rustterm.png', 'wb').write(icon(512))
    ico([16, 24, 32, 48, 64, 128, 256], here + '/rustterm.ico')
