"""The painted sea of 1988, the signs and papers of that Sunday, and wet feet.

paint_sunday.py FISH.jpg WEED.jpg OUT_DIR

FISH and WEED are sheets of motifs on white (see SOURCES.md). Writes frieze.webp, sunday.jpg,
wet.webp and gloss.webp, and prints where every motif lies in the first.
"""
import os
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from scipy import ndimage as nd

ROOT = os.path.abspath(__file__).rsplit('/assets/', 1)[0] + '/assets/'
INTER = ROOT + 'hud/InterVariable.ttf'
MONO = ROOT + 'hud/IBMPlexMono-Medium.ttf'
NAVY, CREAM, RED, TEAL = (22, 42, 78), (243, 236, 219), (196, 62, 44), (44, 128, 138)
MUSTARD, INK = (226, 168, 48), (34, 32, 34)


def font(size, weight=800):
    f = ImageFont.truetype(INTER, size)
    axes = f.get_variation_axes()
    f.set_variation_by_axes([weight if b'eight' in a['name'] else a['default'] for a in axes])
    return f


def motifs(path, rows, least=900):
    """The motifs of one sheet from left to right and top to bottom, cut out of the white."""
    rgb = np.asarray(Image.open(path).convert('RGB')).astype(np.float32)
    low = rgb.min(2)
    paper, n = nd.label(low > 243)
    size = nd.sum(np.ones_like(low), paper, np.arange(n + 1))
    size[0] = 0
    back = (size > 45)[paper]
    # The rim of every motif is half paper: soft there, and in the colour of what is inside.
    inside = nd.binary_erosion(~back, iterations=2)
    near = nd.distance_transform_edt(~inside, return_distances=False, return_indices=True)
    clean = rgb[near[0], near[1]]
    alpha = np.clip((248 - low) / 40, 0, 1)
    alpha = np.where(nd.binary_dilation(back, iterations=2), alpha, 1) * ~back
    solid = nd.binary_dilation(~back, iterations=4)
    lab, n = nd.label(solid)
    found = []
    for k, box in enumerate(nd.find_objects(lab), 1):
        own = lab[box] == k
        if own.sum() < least:
            continue
        cut = np.dstack([np.where(inside[box][..., None], rgb[box], clean[box]), alpha[box] * own * 255])
        row = (box[0].start + box[0].stop) / 2 // (len(rgb) / rows)
        found.append((row, box[1].start, Image.fromarray(cut.astype(np.uint8))))
    found.sort(key=lambda f: f[:2])
    return [f[2] for f in found]


def frieze(sheets, out):
    """Shelves of motifs in one square, the tallest first."""
    pics = [p for s in sheets for p in motifs(*s)]
    side, gap = 1024, 8
    scale = 1.0
    while True:
        sized = [(i, p.resize((max(1, int(p.width * scale)), max(1, int(p.height * scale))), Image.LANCZOS)) for i, p in enumerate(pics)]
        sized.sort(key=lambda s: -s[1].height)
        x = y = gap
        shelf, places = 0, {}
        for i, p in sized:
            if x + p.width + gap > side:
                x, y, shelf = gap, y + shelf + gap, 0
            places[i] = (x, y, p)
            x += p.width + gap
            shelf = max(shelf, p.height)
        if y + shelf + gap <= side:
            break
        scale *= 0.985
    sheet = Image.new('RGBA', (side, side), (0, 0, 0, 0))
    for x, y, p in places.values():
        sheet.paste(p, (x, y))
    # No dark seam in the smaller mip levels: the colour runs on where nothing is.
    a = np.asarray(sheet).copy()
    idx = nd.distance_transform_edt(a[..., 3] < 8, return_distances=False, return_indices=True)
    a[..., :3] = a[..., :3][idx[0], idx[1]]
    Image.fromarray(a).save(out, quality=86, alpha_quality=90, method=6, exact=True)
    print('scale', round(scale, 3))
    for i in range(len(pics)):
        x, y, p = places[i]
        print(f'    [{x}.0, {y}.0, {p.width}.0, {p.height}.0],')


def text(d, at, words, size, fill, weight=800, anchor='mm', spread=0):
    f = font(size, weight)
    if not spread:
        d.text(at, words, font=f, fill=fill, anchor=anchor)
        return
    wide = sum(f.getlength(c) + spread for c in words) - spread
    x = at[0] - (wide / 2 if anchor[0] == 'm' else 0)
    for c in words:
        d.text((x, at[1]), c, font=f, fill=fill, anchor='l' + anchor[1])
        x += f.getlength(c) + spread


def arrow(d, tip, size, fill, way=1):
    x, y = tip
    s = size
    d.polygon([(x, y), (x - way * s, y - s * .62), (x - way * s, y + s * .62)], fill=fill)
    d.rectangle(sorted_box(x - way * s * 2.1, y - s * .22, x - way * s * .9, y + s * .22), fill=fill)


def sorted_box(x0, y0, x1, y1):
    return min(x0, x1), min(y0, y1), max(x0, x1), max(y0, y1)


def plate(d, box, field, line, inset=14, wide=5):
    d.rectangle(box, fill=field)
    x0, y0, x1, y1 = box
    d.rounded_rectangle((x0 + inset, y0 + inset, x1 - inset, y1 - inset), 20, outline=line, width=wide)


def signs(out):
    """Everything with words on it. Drawn twice as large as it is kept."""
    im = Image.new('RGB', (2048, 2048), CREAM)
    d = ImageDraw.Draw(im)
    rng = np.random.default_rng(88)
    # What there is at the bar: white letters pushed into black felt.
    d.rectangle((0, 0, 1023, 767), fill=(26, 27, 30))
    for y in range(0, 768, 12):
        d.line((0, y, 1023, y), fill=(17, 18, 20), width=3)
    text(d, (512, 78), 'TEAS  &  ICES', 92, (247, 243, 230), 800, spread=6)
    d.rectangle((70, 138, 954, 144), fill=RED)
    rows = [('POT OF TEA', '35p'), ('COFFEE', '30p'), ('ORANGE SQUASH', '15p'), ('CHEESE ROLL', '55p'),
            ('CRISPS', '18p'), ('CORNET', '40p'), ('LOLLY', '20p'), ('CHOC ICE', '32p')]
    for k, (what, price) in enumerate(rows):
        y = 196 + 60 * k
        lean = float(rng.normal(0, 1.5))
        text(d, (80, y + lean), what, 47, (240, 236, 224), 620, 'lm', spread=3)
        text(d, (944, y + lean), price, 47, (247, 208, 92), 680, 'rm')
    text(d, (512, 706), 'PLEASE RETURN YOUR CUPS', 36, (190, 188, 178), 560, spread=4)
    # When she swims.
    plate(d, (1024, 0, 2047, 383), NAVY, CREAM)
    text(d, (1535, 76), 'SUNDAY 14 AUGUST', 52, MUSTARD, 720, spread=6)
    text(d, (1535, 176), 'THE WHALE SWIMS AT', 78, CREAM, 820, spread=2)
    text(d, (1535, 292), '11 · 12.30 · 2 · 3.30 · 5', 80, CREAM, 820)
    # What one does not do.
    plate(d, (1024, 384, 2047, 767), CREAM, RED)
    text(d, (1535, 452), 'PLEASE', 58, RED, 800, spread=14)
    for k, words in enumerate(['NO RUNNING', 'NO DUCKING', 'NO BOMBING', 'NO PUSHING']):
        x, y = 1290 + 490 * (k % 2), 560 + 108 * (k // 2)
        text(d, (x, y), words, 62, NAVY, 820)
    plate(d, (0, 768, 1023, 959), RED, CREAM, 12)
    text(d, (512, 864), 'LIFEGUARD ON DUTY', 80, CREAM, 820, spread=2)
    plate(d, (1024, 768, 2047, 959), TEAL, CREAM, 12)
    text(d, (1620, 864), 'TO THE SLIDE', 92, CREAM, 820, spread=3)
    arrow(d, (1080, 864), 62, CREAM, -1)
    for x, words, small in [(0, '0.6 m', 'DEPTH'), (512, 'SHOWERS', 'PLEASE USE THE')]:
        plate(d, (x, 960, x + 511, 1215), CREAM, NAVY, 10)
        text(d, (x + 256, 1030), small, 44, TEAL, 720, spread=4)
        text(d, (x + 256, 1122), words, 98 if x == 0 else 84, NAVY, 840)
    plate(d, (1024, 960, 2047, 1215), NAVY, CREAM, 12)
    text(d, (1535, 1052), 'BARE FEET', 104, CREAM, 840, spread=4)
    text(d, (1535, 1150), 'SHOES HERE PLEASE', 52, MUSTARD, 720, spread=6)
    # A clock: twenty five past two.
    d.rectangle((0, 1216, 383, 1599), fill=(246, 243, 234))
    for k in range(60):
        a = k / 60 * 2 * np.pi
        r0, w = (146, 9) if k % 5 == 0 else (160, 3)
        s, c = np.sin(a), -np.cos(a)
        d.line((192 + s * r0, 1408 + c * r0, 192 + s * 172, 1408 + c * 172), fill=INK, width=w)
    for turn, long, w in [((2 + 25 / 60) / 12, 92, 15), (25 / 60, 144, 10)]:
        a = turn * 2 * np.pi
        d.line((192 - np.sin(a) * 22, 1408 + np.cos(a) * 22, 192 + np.sin(a) * long, 1408 - np.cos(a) * long), fill=INK, width=w)
    d.ellipse((178, 1394, 206, 1422), fill=RED)
    # The front of a wireless with a cassette deck.
    x0, y0 = 384, 1216
    d.rectangle((x0, y0, x0 + 767, y0 + 383), fill=(52, 54, 58))
    for cx in (x0 + 140, x0 + 628):
        d.ellipse((cx - 118, y0 + 120, cx + 118, y0 + 356), fill=(24, 25, 27), outline=(176, 178, 178), width=8)
        for r in range(16, 108, 12):
            d.ellipse((cx - r, y0 + 238 - r, cx + r, y0 + 238 + r), outline=(46, 48, 50), width=4)
        d.ellipse((cx - 30, y0 + 208, cx + 30, y0 + 268), fill=(70, 72, 74))
    d.rectangle((x0 + 24, y0 + 22, x0 + 742, y0 + 92), fill=(212, 206, 184))
    for k in range(34):
        x = x0 + 48 + k * 20
        d.line((x, y0 + 58, x, y0 + (80 if k % 4 else 88)), fill=INK, width=3)
    for k, n in enumerate(['88', '92', '96', '100', '104', '108']):
        text(d, (x0 + 70 + k * 122, y0 + 40), n, 26, INK, 640)
    d.rectangle((x0 + 430, y0 + 24, x0 + 438, y0 + 90), fill=RED)
    d.rounded_rectangle((x0 + 278, y0 + 130, x0 + 490, y0 + 268), 12, fill=(30, 31, 34), outline=(150, 152, 152), width=5)
    d.rounded_rectangle((x0 + 304, y0 + 156, x0 + 464, y0 + 240), 8, fill=(228, 222, 206))
    for cx in (x0 + 346, x0 + 422):
        d.ellipse((cx - 17, y0 + 181, cx + 17, y0 + 215), fill=(30, 31, 34))
    for k in range(5):
        c = RED if k == 4 else (176, 178, 178)
        d.rectangle((x0 + 282 + k * 42, y0 + 296, x0 + 316 + k * 42, y0 + 330), fill=c)
    # A paperback, front and back.
    d.rectangle((1152, 1216, 1407, 1599), fill=(232, 150, 60))
    d.ellipse((1196, 1330, 1364, 1498), fill=(246, 214, 116))
    for k in range(6):
        y = 1462 + 24 * k
        d.line([(1152 + i * 8, y + 7 * np.sin(i * .6 + k)) for i in range(33)], fill=(26, 74, 106), width=13)
    text(d, (1280, 1258), 'THE SLOW', 42, INK, 840)
    text(d, (1280, 1304), 'RIVER', 50, INK, 860)
    d.rectangle((1408, 1216, 1663, 1599), fill=(238, 232, 214))
    for k in range(15):
        d.rectangle((1434, 1246 + 18 * k, 1636 - int(rng.integers(0, 60)), 1254 + 18 * k), fill=(140, 134, 124))
    d.rectangle((1560, 1530, 1640, 1576), fill=(250, 250, 248))
    for k in range(17):
        d.line((1566 + k * 4, 1536, 1566 + k * 4, 1570), fill=INK, width=int(rng.integers(1, 4)))
    # A packet of crisps, empty.
    d.rectangle((1664, 1216, 2047, 1599), fill=(38, 92, 160))
    d.rectangle((1664, 1216, 2047, 1250), fill=(206, 210, 212))
    d.rectangle((1664, 1565, 2047, 1599), fill=(206, 210, 212))
    d.ellipse((1704, 1310, 2008, 1500), fill=(244, 202, 76))
    text(d, (1856, 1384), 'CRISPS', 78, RED, 860)
    text(d, (1856, 1452), 'SALT & VINEGAR', 34, NAVY, 760)
    # The paper of that day, folded once.
    d.rectangle((0, 1600, 639, 2047), fill=(226, 221, 206))
    text(d, (320, 1642), 'SUNDAY POST-HERALD', 50, INK, 860)
    d.rectangle((24, 1676, 616, 1681), fill=INK)
    text(d, (30, 1728), 'HOTTEST DAY', 72, INK, 880, 'lm')
    text(d, (30, 1796), 'OF THE YEAR', 72, INK, 880, 'lm')
    d.rectangle((356, 1846, 616, 2022), fill=(150, 148, 140))
    d.polygon([(356, 1980), (440, 1900), (520, 1950), (616, 1890), (616, 2022), (356, 2022)], fill=(104, 103, 98))
    for col, (x, y, n) in enumerate([(28, 1846, 12), (192, 1846, 12)]):
        for k in range(n):
            d.rectangle((x, y + 15 * k, x + 140 - int(rng.integers(0, 24)), y + 5 + 15 * k), fill=(122, 118, 110))
    # Sun cream; a checked cloth; half a crossword.
    d.rectangle((640, 1600, 895, 2047), fill=(240, 196, 84))
    d.rectangle((640, 1690, 895, 1890), fill=(250, 244, 226))
    text(d, (768, 1744), 'SUN', 78, RED, 880)
    text(d, (768, 1822), 'MILK', 78, RED, 880)
    text(d, (768, 1940), '4', 110, NAVY, 880)
    d.rectangle((896, 1600, 1407, 2047), fill=(244, 240, 230))
    for k in range(8):
        for j in range(8):
            t = (k % 2) + (j % 2)
            c = [(244, 240, 230), (214, 120, 104), (186, 48, 40)][t]
            d.rectangle((896 + 64 * k, 1600 + 56 * j, 959 + 64 * k, 1655 + 56 * j), fill=c)
    d.rectangle((1408, 1600, 2047, 2047), fill=(228, 224, 212))
    for k in range(13):
        for j in range(13):
            x, y = 1440 + 30 * k, 1628 + 30 * j
            black = (k * 5 + j * 3 + k * j) % 7 == 0 or (12 - k) * 5 % 7 == (12 - j) % 7
            d.rectangle((x, y, x + 30, y + 30), fill=INK if black else (250, 248, 240), outline=INK, width=2)
            if not black and j < 6 and rng.random() < .62:
                text(d, (x + 15, y + 16), 'ESTRALINOWHC'[int(rng.integers(12))], 20, (40, 60, 130), 520)
    for k in range(24):
        d.rectangle((1858, 1634 + 17 * k, 2020 - int(rng.integers(0, 70)), 1640 + 17 * k), fill=(126, 122, 114))
    im = im.resize((1024, 1024), Image.LANCZOS)
    # Not one of them is perfectly even.
    g = nd.gaussian_filter(rng.normal(0, 1, (1024, 1024)), 22)
    a = np.asarray(im).astype(np.float32) * (1 + g[..., None] / g.std() * .012)
    Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).save(out, quality=88)


def wet(out):
    """Bare feet, left and right, in three stages of drying, and what drips off a swimmer."""
    rng = np.random.default_rng(14)
    im = Image.new('L', (1024, 1024), 0)
    d = ImageDraw.Draw(im)

    def foot(cx, cy, side):
        def egg(x, y, rx, ry, lean=0):
            pts = [(np.cos(t) * rx, np.sin(t) * ry) for t in np.linspace(0, 2 * np.pi, 40)]
            s, c = np.sin(lean), np.cos(lean)
            d.polygon([(cx + side * (x + p * c - q * s), cy + y + p * s + q * c) for p, q in pts], fill=255)
        egg(6, 150, 46, 60)
        egg(30, 60, 27, 112, .04)
        egg(4, -54, 66, 58, -.25)
        for x, y, r in [(-50, -158, 25), (-8, -176, 17), (25, -167, 15), (52, -146, 13), (72, -118, 12)]:
            egg(x, y, r, r * 1.15)
    foot(128, 256, 1)
    noise = nd.gaussian_filter(rng.normal(0, 1, (512, 256)), 9)
    noise /= noise.std()
    fine = nd.gaussian_filter(rng.normal(0, 1, (512, 256)), 2.2)
    fine /= fine.std()
    base = np.asarray(im.crop((0, 0, 256, 512)).filter(ImageFilter.GaussianBlur(3))).astype(np.float32) / 255
    sheet = np.zeros((1024, 1024), np.float32)
    for stage, dry in enumerate([0.0, 0.9, 1.75]):
        own = base * 1.0 - dry * .20 * (1 + .55 * noise + .30 * fine)
        a = np.clip((own - .44) / .12, 0, 1) * [1, .85, .62][stage]
        sheet[0:512, stage * 256:(stage + 1) * 256] = a
    yy, xx = np.mgrid[0:512, 0:512].astype(np.float32)
    for k, (n, far) in enumerate([(70, 215), (34, 200)]):
        a = np.zeros((512, 512), np.float32)
        for i in range(n):
            t, r = rng.uniform(0, 2 * np.pi), far * rng.random() ** .8
            s = rng.uniform(3, 9) if i > 7 else rng.uniform(24, 62) * (1 - .5 * k)
            if i <= 7:
                r *= .42
            q = np.hypot(xx - 256 - np.cos(t) * r, yy - 256 - np.sin(t) * r)
            a = np.maximum(a, np.clip((s - q) / 14 + .5, 0, 1) if i > 7 else np.clip((s - q) / 26 + .5, 0, 1))
        sheet[512:, k * 512:(k + 1) * 512] = np.clip((nd.gaussian_filter(a, 3) - .38) / .16, 0, 1)
    a = (np.clip(sheet, 0, 1) * 255).astype(np.uint8)
    white = np.full_like(a, 255)
    Image.fromarray(np.dstack([white, white, white, a])).resize((512, 512), Image.LANCZOS).save(out, quality=80, alpha_quality=88, method=6, exact=True)


def gloss(out, relief):
    """Enamel put on with a wide brush: the sea, pale under the line and deeper down. Repeats
    sideways. `relief` gets the ridges the bristles left."""
    rng = np.random.default_rng(5)
    high, wide = 512, 1024
    n = rng.normal(0, 1, (high, wide))
    # Strokes are long and mostly level; where two meet, the later one ends in a lip.
    bristle = nd.gaussian_filter(n, (1.1, 46), mode='wrap')
    broad = nd.gaussian_filter(rng.normal(0, 1, (high, wide)), (13, 80), mode='wrap')
    norm = lambda a: a / a.std()
    ridge = norm(bristle) + .5 * norm(broad)
    lips = np.zeros_like(ridge)
    for _ in range(46):
        x, y, tall = rng.integers(0, wide), rng.integers(0, high), int(rng.integers(26, 60))
        rows = (np.arange(tall) + y) % high
        bend = (6 * np.sin(np.linspace(0, np.pi, tall)) + rng.normal(0, 1.2, tall)).astype(int)
        for k in range(26):
            lips[rows, (x + bend - k) % wide] += 1.6 * np.exp(-k / 7)
    ridge += nd.gaussian_filter(lips, (.8, .8), mode='wrap')
    v = np.linspace(0, 1, high)[:, None]
    stops = np.array([[150, 208, 208], [104, 182, 190], [62, 146, 164], [40, 112, 138]], np.float32)
    f = np.clip(v * 3 + .20 * norm(broad) + .05 * norm(bristle), 0, 2.999)
    i = f.astype(int)
    colour = stops[i] * (1 - (f - i)[..., None]) + stops[i + 1] * (f - i)[..., None]
    colour *= 1 + .035 * ridge[..., None]
    alpha = np.clip(.80 + .055 * ridge, .55, .96)
    rgba = np.dstack([np.clip(colour, 0, 255), alpha * 255]).astype(np.uint8)
    Image.fromarray(rgba).save(out, quality=82, alpha_quality=80, method=6)
    h = ridge * .9
    gy, gx = np.gradient(h)
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) / 2
    nrm = np.dstack([-gx * .55, gy * .55, np.ones_like(h)])
    nrm /= np.linalg.norm(nrm, axis=2, keepdims=True)
    Image.fromarray(((nrm * .5 + .5) * 255).astype(np.uint8)).resize((512, 512), Image.LANCZOS).save(relief, quality=84)


if __name__ == '__main__':
    fish, weed, out = sys.argv[1:4]
    frieze([(fish, 3), (weed, 2)], out + '/frieze.webp')
    signs(out + '/sunday.jpg')
    wet(out + '/wet.webp')
    gloss(out + '/gloss.webp', out + '/gloss_normal.jpg')
