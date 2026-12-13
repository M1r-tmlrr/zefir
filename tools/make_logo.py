import sys
from pathlib import Path
from PIL import Image, ImageDraw

INK = (0x1C, 0x22, 0x30)
BONE = (0xE4, 0xDF, 0xD2)
AMBER = (0xF0, 0xB2, 0x3A)
SS = 8


def squircle(n, exp=5.0):
    m = Image.new("L", (n, n), 0)
    px = m.load()
    r = n / 2
    for y in range(n):
        for x in range(n):
            dx, dy = abs(x + 0.5 - r) / r, abs(y + 0.5 - r) / r
            if dx**exp + dy**exp <= 1.0:
                px[x, y] = 255
    return m


def draw(size):
    n = size * SS
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    bg = Image.new("RGBA", (n, n), INK + (255,))
    img.paste(bg, (0, 0), squircle(n))
    d = ImageDraw.Draw(img)
    small = size <= 24
    w = n * (0.10 if small else 0.068)
    P = lambda x, y: (x * n, y * n)

    def stroke(x0, x1, y, c):
        d.line([P(x0, y), P(x1, y)], fill=c, width=int(w))
        for x in (x0, x1):
            cx, cy = P(x, y)
            d.ellipse([cx - w / 2, cy - w / 2, cx + w / 2, cy + w / 2], fill=c)

    def curl(cx, cy, r, start, end, c):
        x, y = P(cx, cy)
        rr = r * n
        o = rr + w / 2
        d.arc([x - o, y - o, x + o, y + o], start, end, fill=c, width=int(w))
        import math
        a = math.radians(end)
        ex, ey = x + rr * math.cos(a), y + rr * math.sin(a)
        d.ellipse([ex - w / 2, ey - w / 2, ex + w / 2, ey + w / 2], fill=c)

    if small:
        stroke(0.22, 0.66, 0.30, BONE)
        stroke(0.16, 0.82, 0.50, AMBER)
        stroke(0.30, 0.62, 0.70, BONE)
    else:
        stroke(0.22, 0.60, 0.36, BONE)
        curl(0.60, 0.255, 0.105, 190, 90, BONE)
        stroke(0.16, 0.81, 0.52, AMBER)
        stroke(0.30, 0.56, 0.68, BONE)
        curl(0.56, 0.785, 0.105, 270, 170, BONE)
    return img.resize((size, size), Image.LANCZOS)


out = Path(sys.argv[1] if len(sys.argv) > 1 else "assets")
out.mkdir(parents=True, exist_ok=True)
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
imgs = {s: draw(s) for s in sizes}
imgs[256].save(out / "zefir.ico", sizes=[(s, s) for s in sizes], append_images=[imgs[s] for s in sizes[:-1]])
imgs[256].save(out / "zefir.png")
(out / "icon64.rgba").write_bytes(imgs[64].tobytes())
print("ok")
