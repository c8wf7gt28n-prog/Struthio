"""Contact sheet of simulator frames, drawn at 2x on e-paper grey. Usage: python3 frames_sheet.py sim_out sheet.png [every]"""
import os, sys
from PIL import Image, ImageDraw
src, out = sys.argv[1], sys.argv[2]
step = int(sys.argv[3]) if len(sys.argv) > 3 else 1
names = sorted(n for n in os.listdir(src) if n.endswith('.pbm'))[::step]
K, cols = 2, 3
W, H = 250 * K + 16, 122 * K + 30
sheet = Image.new('RGB', (W * cols, H * ((len(names) + cols - 1) // cols)), (60, 60, 60))
d = ImageDraw.Draw(sheet)
for i, n in enumerate(names):
    im = Image.open(os.path.join(src, n)).convert('L').point(lambda v: 40 if v < 128 else 222)
    im = im.convert('RGB').resize((250 * K, 122 * K), Image.NEAREST)
    x, y = (i % cols) * W + 8, (i // cols) * H + 22
    sheet.paste(im, (x, y))
    d.text((x, y - 15), n[:-4], fill=(230, 230, 230))
sheet.save(out)
print(len(names), 'frames ->', out)
