"""Draws what lies about the site: netting.webp (orange debris netting with real holes),
drawings.jpg (the sheets on the site table and the plates of the pipe run, an atlas) and
somebody's tally of the whale's laps (the third under the stains of damp.webp) and signs.jpg (signs and towels, an atlas).

  python3 -I assets/whale/tools/paint_site.py <picture of orange netting>
"""
import math, os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fonts = os.path.join(os.path.dirname(here), "shared", "fonts")
font = lambda size: ImageFont.truetype(os.path.join(fonts, "Inter-SemiBold.ttf"), size)
rng = np.random.default_rng(5)

def noise(w, h, cells, seed):
    r = np.random.default_rng(seed)
    small = Image.fromarray((r.random((cells, cells)) * 255).astype(np.uint8))
    return np.asarray(small.resize((w, h), Image.BICUBIC), np.float32) / 255

# --- Netting ------------------------------------------------------------------------------
S, N = 1024, 64
y, x = np.mgrid[0:S, 0:S].astype(np.float32) / S * N
row = np.floor(y)
fx = np.abs(((x + 0.5 * (row % 2)) % 1) - 0.5) * 2
fy = np.abs((y % 1) - 0.5) * 2
hole = np.clip((1 - np.hypot(fx / 0.62, fy / 0.60)) * 5 + 0.5, 0, 1)
pic = np.asarray(Image.open(sys.argv[1]).convert("L").resize((S, S), Image.LANCZOS).filter(ImageFilter.GaussianBlur(7)), np.float32) / 255
fold = np.clip(0.72 + 1.1 * (pic - pic.mean()), 0.4, 1.35)
knit = 0.78 + 0.30 * np.abs(np.sin(x * math.pi * 2)) * fy
col = np.stack([0.93 * fold * knit, 0.34 * fold * knit, 0.10 * fold * knit], -1)
dust = noise(S, S, 14, 3)[..., None]
col = col * (0.86 + 0.14 * dust) + 0.10 * (1 - dust) * np.array([0.8, 0.75, 0.68])
a = 1 - hole
Image.fromarray((np.clip(np.dstack([col, a]), 0, 1) * 255).astype(np.uint8), "RGBA").resize((512, 512), Image.LANCZOS).save(
    os.path.join(here, "netting.webp"), quality=82, method=6)

# --- Chalk tally ---------------------------------------------------------------------------
W, H = 1024, 512
ch = Image.new("L", (W, H), 0); d = ImageDraw.Draw(ch)
r = np.random.default_rng(11)
j = lambda a: float(r.uniform(-a, a))
cx, cy = 30, 46
while cy < H - 60:
    for k in range(4):
        d.line([(cx + k * 15 + j(2), cy + j(3)), (cx + k * 15 + j(3), cy + 46 + j(4))], fill=int(200 + j(40)), width=5)
    if not (cy > H - 130 and cx > 560):
        d.line([(cx - 9 + j(3), cy + 38 + j(3)), (cx + 56 + j(3), cy + 9 + j(3))], fill=int(205 + j(40)), width=5)
    cx += 88 + int(j(6))
    if cy > H - 130 and cx > 640: break
    if cx > W - 90: cx, cy = 30 + int(j(12)), cy + 72
arr = np.asarray(ch.filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255
tooth = rng.random((H, W)); tooth = np.asarray(Image.fromarray((tooth * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.9)), np.float32) / 255
arr = arr * np.clip((tooth - 0.36) * 6, 0.05, 1)
smear = np.asarray(ch.filter(ImageFilter.GaussianBlur(14)), np.float32) / 255 * 0.16
arr = np.clip(arr + smear, 0, 1)
rgb = np.ones((H, W, 3)) * np.array([0.93, 0.93, 0.90])
tally = Image.fromarray((np.dstack([rgb, arr * 0.85]) * 255).astype(np.uint8), "RGBA")
under = Image.new("RGBA", (1024, 1536))
under.paste(Image.open(os.path.join(here, "damp.webp")).convert("RGBA").crop((0, 0, 1024, 1024)), (0, 0))
under.paste(tally, (0, 1024))
under.save(os.path.join(here, "damp.webp"), quality=80, method=6, exact=True)

# --- The drawings --------------------------------------------------------------------------
# An atlas of 2048 x 1024: the plan (left half), the whale (top right), small things below it.
A = Image.new("RGB", (2048, 1024), (228, 224, 212))
INK, RED = (38, 52, 92), (176, 52, 40)
def sheet(w, h, blue=False):
    im = Image.new("RGB", (w * 2, h * 2), (38, 74, 128) if blue else (233, 229, 217))
    return im, ImageDraw.Draw(im)
def frame(d, w, h, title, lines, ink):
    d.rectangle([24, 24, w * 2 - 24, h * 2 - 24], outline=ink, width=4)
    d.rectangle([w * 2 - 560, h * 2 - 210, w * 2 - 24, h * 2 - 24], outline=ink, width=3)
    d.text((w * 2 - 540, h * 2 - 200), title, font=font(46), fill=ink)
    for k, l in enumerate(lines):
        d.text((w * 2 - 540, h * 2 - 136 + k * 34), l, font=font(26), fill=ink)

im, d = sheet(1024, 1024)
def P(px, pz):  # metres of the hall to the sheet
    return (1024 + px * 60, 900 + pz * 60)
d.rectangle([*P(-15, -12), *P(15, 12)], outline=INK, width=12)
d.rectangle([*P(-15.25, -12.25), *P(15.25, 12.25)], outline=INK, width=3)
for z in (-8, -4, 0, 4, 8):
    d.line([P(-15, z), P(15, z)], fill=(150, 158, 178), width=2)
    for k in (-14.8, 14.8):
        a_, b_ = P(k, z); d.rectangle([a_ - 9, b_ - 12, a_ + 9, b_ + 12], fill=INK)
riv = lambda t: 0.9 + 2.7 * math.sin(0.27 * (t + 2.2))
for off in (-1.72, -1.45, 1.45, 1.72):
    pts = []
    for k in range(121):
        t = -15 + 30 * k / 120; s = 2.7 * 0.27 * math.cos(0.27 * (t + 2.2)); n = math.hypot(1, s)
        pts.append(P(t - s / n * off, riv(t) + off / n))
    d.line(pts, fill=INK, width=4 if abs(off) < 1.5 else 2, joint="curve")
for k in range(16):
    t = -14 + 1.85 * k; a_, b_ = P(t, riv(t)); d.text((a_ - 20, b_ - 14), "~", font=font(44), fill=(90, 120, 170))
d.text(P(4.6, 1.2), "LAZY RIVER", font=font(40), fill=INK)
d.rectangle([*P(-15, -12), *P(-10.2, 6)], outline=INK, width=4)
d.text(P(-14.2, -6), "SUN DECK", font=font(36), fill=INK)
for x0, z0, up in ((-6.5, -12, 1), (-4, 12, -1)):
    d.rectangle([*P(x0 - 0.9, min(z0, z0 + up * 1.0)), *P(x0 + 0.9, max(z0, z0 + up * 1.0))], outline=INK, width=5)
# Where the whale was to hang at first, and the rounds it makes without its rail, added later in red.
for px, pz in ((-1.2, 0), (3.4, 0), (1.0, -4), (1.4, 4)):
    a_, b_ = P(px, pz); d.line([(a_ - 14, b_ - 14), (a_ + 14, b_ + 14)], fill=INK, width=4); d.line([(a_ - 14, b_ + 14), (a_ + 14, b_ - 14)], fill=INK, width=4)
d.text(P(-0.6, -2.3), "WHALE (ON RAIL)", font=font(34), fill=INK)
for lap in range(4):
    pts = [P(2.1 + (8.0 + j(0.15)) * math.cos(t_ / 40 * math.tau + lap) + j(0.05), (6.7 + j(0.12)) * math.sin(t_ / 40 * math.tau + lap) + j(0.05)) for t_ in range(41)]
    d.line(pts, fill=RED, width=4, joint="curve")
d.text(P(-1.0, -9.6), "?", font=font(110), fill=RED)
d.text(P(6.0, -10.6), "no rail?", font=font(40), fill=RED)
frame(d, 1024, 1024, "PHASE TWO", ["HALL, GROUND FLOOR   1:100", "DRG 2/07   REV F", "MAY 1988"], INK)
A.paste(im.resize((1024, 1024), Image.LANCZOS), (0, 0))

im, d = sheet(1024, 512, blue=True)
WHITE = (214, 226, 238)
prof = [(0, .015, .085), (.03, .125, .3), (.06, .18, .44), (.1, .245, .61), (.15, .345, .79), (.2, .475, .93), (.28, .64, 1.05), (.36, .735, 1.07),
        (.45, .755, .99), (.55, .7, .82), (.65, .59, .61), (.75, .445, .41), (.84, .315, .265), (.9, .235, .185), (.965, .12, .09)]
X = lambda s: 130 + s * 1500; Y = lambda v: 430 - v * 166
d.line([(X(s), Y(t)) for s, t, _ in prof], fill=WHITE, width=5, joint="curve")
d.line([(X(s), Y(-b)) for s, _, b in prof], fill=WHITE, width=5, joint="curve")
for k in range(9):
    d.line([(X(0.02 + k * 0.004), Y(-0.1 - k * 0.028)), (X(0.30 + 0.02 * k), Y(-0.18 - k * 0.095))], fill=WHITE, width=2)
d.line([(X(.965), Y(.12)), (X(1.02), Y(.2)), (X(1.0), Y(0)), (X(1.02), Y(-.16)), (X(.965), Y(-.09))], fill=WHITE, width=5, joint="curve")
d.line([(X(.29), Y(-.55)), (X(.40), Y(-1.35)), (X(.46), Y(-1.5)), (X(.43), Y(-1.2)), (X(.36), Y(-.6))], fill=WHITE, width=5, joint="curve")
d.line([(X(.64), Y(.6)), (X(.70), Y(.86)), (X(.71), Y(.52))], fill=WHITE, width=5, joint="curve")
d.ellipse([X(.213) - 12, Y(.05) - 9, X(.213) + 12, Y(.05) + 9], outline=WHITE, width=4)
for s in (.2, .4, .6, .8):
    d.line([(X(s), Y(1.15)), (X(s), Y(-1.2))], fill=(130, 160, 196), width=2)
d.line([(X(0), 725), (X(1), 725)], fill=WHITE, width=3)
for s in (0, 1): d.line([(X(s), 705), (X(s), 745)], fill=WHITE, width=3)
d.text((X(.45), 735), "9 000", font=font(38), fill=WHITE)
for s in (.25, .6):
    d.line([(X(s), Y(.6)), (X(s), 70)], fill=WHITE, width=3)
d.text((X(.27), 66), "2 No. STEEL CABLES", font=font(30), fill=WHITE)
frame(d, 1024, 512, "WHALE, 1 OFF", ["GLASS FIBRE   1:25", "HANGS FROM ROOF"], WHITE)
A.paste(im.resize((1024, 512), Image.LANCZOS), (1024, 0))

# A letter, a pad and a photograph-sized delivery docket.
im, d = sheet(340, 480)
d.text((60, 70), "TO ALL TRADES", font=font(44), fill=(60, 60, 64))
d.line([(60, 130), (620, 130)], fill=(60, 60, 64), width=3)
for k in range(13):
    w = 560 if k % 5 != 4 else 300
    xx = 60
    while xx < 60 + w - 40:
        step = int(r.uniform(20, 70)); d.rectangle([xx, 190 + k * 38, min(xx + step, 60 + w), 200 + k * 38], fill=(96, 96, 102)); xx += step + 14
d.text((60, 720), "ALL WORK TO STOP", font=font(50), fill=RED)
d.text((60, 790), "UNTIL FURTHER NOTICE", font=font(40), fill=RED)
A.paste(im.resize((340, 480), Image.LANCZOS), (1024 + 8, 520))

im, d = sheet(300, 480)
d.rectangle([0, 0, 600, 90], fill=(170, 44, 36))
for k in range(20): d.line([(30, 150 + k * 40), (570, 150 + k * 40)], fill=(170, 190, 210), width=2)
hand = font(38)
for k, t in enumerate(["MON  still up there", "TUE  still up there", "WED  moved the lamp,", "     it does not mind", "THU  the lads waved", "FRI  it came round", "     to look"]):
    d.text((40 + j(6), 112 + k * 80 + j(4)), t, font=hand, fill=(40, 48, 96))
A.paste(im.resize((300, 480), Image.LANCZOS), (1024 + 356, 520))

# Plates for the finished run: three, in the colours of their pipes, words drawn here.
for k, (name, hexc) in enumerate([("MAIN FEED", (182, 48, 38)), ("RIVER FEED", (214, 160, 30)), ("SLIDE FEED", (34, 92, 158))]):
    im, d = sheet(330, 150)
    d.rectangle([0, 0, 660, 300], fill=(236, 232, 220)); d.rectangle([10, 10, 650, 290], outline=hexc, width=12)
    d.text((330, 96), name, font=font(84), fill=(30, 32, 36), anchor="mm")
    d.polygon([(490, 205), (230, 205), (230, 180), (160, 224), (230, 268), (230, 243), (490, 243)], fill=hexc)
    A.paste(im.resize((330, 150), Image.LANCZOS), (1024 + 672, 520 + k * 160))
px = np.asarray(A, np.float32) / 255
n = noise(2048, 1024, 40, 8)[..., None] * 0.07 + noise(2048, 1024, 9, 9)[..., None] * 0.07
px = np.clip(px * (0.97 - n), 0, 1)
Image.fromarray((px * 255).astype(np.uint8)).save(os.path.join(here, "drawings.jpg"), quality=86)

# --- Signs and towels ------------------------------------------------------------------------
# signs.jpg, 1024 x 1024: the sign of the finished hall, the board on the slide's gate, the sign
# at the river, two towels.
G = Image.new("RGB", (2048, 2048), (236, 231, 216)); d = ImageDraw.Draw(G)
NAVY, SEA_, CREAM, CORAL = (24, 52, 92), (46, 132, 148), (240, 234, 218), (206, 78, 54)
d.rectangle([0, 0, 2048, 768], fill=NAVY)
d.rectangle([28, 28, 2020, 740], outline=CREAM, width=8)
d.text((110, 92), "PHASE TWO", font=font(210), fill=CREAM)
d.text((118, 330), "THE WHALE HALL", font=font(104), fill=(238, 190, 84))
d.rectangle([118, 486, 1150, 494], fill=CREAM)
d.text((118, 540), "LAZY RIVER   SUN DECK   SLIDE", font=font(60), fill=CREAM)
WX = lambda s: 1330 + s * 620; WY = lambda v: 400 - v * 120
body = [(WX(s), WY(t * 1.5)) for s, t, _ in prof] + [(WX(1.07), WY(.75)), (WX(1.0), WY(.12)), (WX(1.07), WY(-.4))] + [(WX(s), WY(-b * 1.2)) for s, _, b in reversed(prof)]
d.polygon(body, fill=(150, 190, 206))
d.polygon([(WX(.30), WY(-.7)), (WX(.44), WY(-2.2)), (WX(.52), WY(-2.3)), (WX(.42), WY(-.8))], fill=(110, 156, 176))
d.ellipse([WX(.213) - 9, WY(.1) - 9, WX(.213) + 9, WY(.1) + 9], fill=NAVY)
for k in range(6):
    d.line([(WX(0.03 + k * .006), WY(-.16 - k * .07)), (WX(.30), WY(-.30 - k * .17))], fill=NAVY, width=4)
d.rectangle([0, 768, 1024, 1280], fill=(214, 206, 186))
d.rectangle([26, 794, 998, 1254], outline=(176, 44, 34), width=16)
d.text((88, 840), "SLIDE CLOSED", font=font(116), fill=(176, 44, 34))
d.text((90, 1000), "NO WATER YET", font=font(84), fill=(44, 44, 48))
d.text((90, 1120), "finish the run first", font=font(58), fill=(44, 44, 48))
d.rectangle([1024, 768, 2048, 1280], fill=SEA_)
d.text((1094, 830), "LAZY RIVER", font=font(130), fill=CREAM)
d.text((1098, 1010), "0.6 m deep", font=font(82), fill=CREAM)
d.text((1098, 1120), "PLEASE DO NOT TICKLE THE WHALE", font=font(45), fill=CREAM)
for x0, pair in ((0, ((236, 228, 208), CORAL)), (1024, ((236, 228, 208), (44, 108, 148)))):
    for k in range(16):
        d.rectangle([x0 + k * 64, 1280, x0 + k * 64 + 64, 2048], fill=pair[(k // 2 + (k % 5 == 0)) % 2])
wear = noise(2048, 2048, 22, 8)[..., None]; weave = rng.random((2048, 2048, 1)) * 0.05
g = np.asarray(G, np.float32) / 255 * (0.86 + 0.14 * wear) * (0.96 + weave)
Image.fromarray((np.clip(g, 0, 1) * 255).astype(np.uint8)).resize((1024, 1024), Image.LANCZOS).save(os.path.join(here, "signs.jpg"), quality=86)
