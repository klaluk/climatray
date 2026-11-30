from PIL import Image, ImageDraw
import math
import sys

S = 1024
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
grad = Image.new("RGBA", (S, S))
gd = ImageDraw.Draw(grad)
top = (0xC6, 0xE2, 0xFA)
bot = (0x86, 0xB8, 0xE8)
for y in range(S):
    t = y / (S - 1)
    gd.line([(0, y), (S, y)], fill=tuple(int(top[i] + (bot[i] - top[i]) * t) for i in range(3)) + (255,))
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([72, 72, S - 72, S - 72], radius=210, fill=255)
img.paste(grad, (0, 0), mask)
d = ImageDraw.Draw(img)
W = (255, 255, 255, 255)
cx = 430
d.rounded_rectangle([cx - 70, 220, cx + 70, 640], radius=70, fill=W)
d.ellipse([cx - 125, 560, cx + 125, 810], fill=W)
fill = (0x7F, 0xB3, 0xE8, 255)
d.rounded_rectangle([cx - 30, 330, cx + 30, 660], radius=30, fill=fill)
d.ellipse([cx - 80, 605, cx + 80, 765], fill=fill)
for i, y in enumerate(range(300, 600, 70)):
    d.rounded_rectangle([cx + 95, y, cx + 150 if i % 2 == 0 else cx + 125, y + 18], radius=9, fill=(255, 255, 255, 210))
for k, y in enumerate([360, 500, 640]):
    pts = [(x, y + 28 * math.sin((x - 600) / 260 * 2 * math.pi + k)) for x in range(600, 860, 4)]
    d.line(pts, fill=W, width=34, joint="curve")
    for px, py in (pts[0], pts[-1]):
        d.ellipse([px - 17, py - 17, px + 17, py + 17], fill=W)
img.save(sys.argv[1])
