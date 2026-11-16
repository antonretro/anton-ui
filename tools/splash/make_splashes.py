"""Draws the start-up splash for every AntonSuite app, all in one style.

Each splash is a 960x640 card: a dark panel on the left for the name and the
loading line, and a piece of abstract "glass and light" art on the right in
the app's own colour, with the app's symbol floating in it.

Writes, per app, into assets/splashes/:
  <app>.rgba         the 960x640 card with no text, rings or symbol. The app
                     draws those live, so they can move and the version and
                     loading line are always real and sharp
  <app>-symbol.rgba  the 384x384 symbol with its glow, on its own so the app
                     can pop it in and let it breathe. Premultiplied alpha:
                     the glow has colour but no alpha, so it adds light
  <app>-preview.png  everything put together with sample text, to look at
and into assets/icons/:
  <app>.png          the 1024x1024 app icon, the same symbol on a tile of the
                     same glass and light
  <app>.ico          the Windows icon, 16 to 256 pixels

Run:  python -I tools/splash/make_splashes.py
"""
import math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageChops

W, H, SS = 960, 640, 2            # card size, supersampling
PANEL = 384                        # width of the dark left panel
RADIUS = 20
SYMBOL = 384                       # side of the symbol sprite
FOCAL = (0.56, 0.44)               # where the symbol floats, as a fraction of the art
ASSETS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets")
OUT = os.path.join(ASSETS, "splashes")
ICONS = os.path.join(ASSETS, "icons")
FONTS = os.path.join(os.environ.get("WINDIR", "C:/Windows"), "Fonts")

# name suffix, accent, second hue for depth, tagline
APPS = [
    ("Cut",    (230, 0, 18),    (255, 122, 26),  "Video editor"),
    ("Record", (255, 45, 85),   (168, 85, 247),  "Screen and game recorder"),
    ("Photo",  (168, 85, 247),  (79, 140, 255),  "Photo editor"),
    ("Docs",   (79, 140, 255),  (56, 189, 248),  "Writing and scripts"),
    ("Slides", (255, 122, 26),  (245, 190, 60),  "Presentations"),
    ("Audio",  (20, 200, 170),  (79, 140, 255),  "Audio editor"),
    ("Music",  (236, 72, 153),  (245, 190, 60),  "Music maker"),
    ("Sheets", (72, 199, 120),  (20, 200, 170),  "Spreadsheets"),
    ("Clean",  (56, 189, 248),  (72, 199, 120),  "File clean-up"),
    ("Animate", (132, 204, 22), (20, 200, 170),  "Animation maker"),
    ("Player", (245, 158, 11),  (255, 45, 85),   "Video and music player"),
    ("Suite",  (230, 0, 18),    (168, 85, 247),  "Creative apps"),
    ("Studio", (245, 190, 60),  (56, 189, 248),  "Level editor"),
    ("Wad",    (56, 189, 248),  (228, 228, 233), "Channel maker"),
]

# Apps whose name is not "Anton" + the word above: the white part of the name,
# and the file name its pictures are saved under.
OTHER_NAMES = {"Studio": ("SMW ", "smwstudio"), "Wad": ("WAD ", "wadstudio", "Studio")}


def font(name, size):
    return ImageFont.truetype(os.path.join(FONTS, name), size)


def lerp(a, b, t):
    return a + (b - a) * t


def blob(size, cx, cy, r, colour, strength):
    """A soft round glow, as a float RGB layer to add on."""
    w, h = size
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    d = np.sqrt((x - cx) ** 2 + (y - cy) ** 2) / r
    a = np.clip(1.0 - d, 0.0, 1.0) ** 2.2 * strength
    return a[..., None] * np.array(colour, np.float32)[None, None, :]


def ribbon(size, pts_top, pts_bot, colour, alpha, blur):
    """A translucent glass band between two curves, brighter along its top edge."""
    m = Image.new("L", size, 0)
    ImageDraw.Draw(m).polygon(pts_top + pts_bot[::-1], fill=255)
    m = m.filter(ImageFilter.GaussianBlur(blur))
    edge = Image.new("L", size, 0)
    ImageDraw.Draw(edge).line(pts_top, fill=255, width=max(2, int(1.5 * SS)))
    edge = edge.filter(ImageFilter.GaussianBlur(1.0 * SS))
    glow = edge.filter(ImageFilter.GaussianBlur(10 * SS))
    col = np.array(colour, np.float32)
    layer = (np.asarray(m, np.float32) / 255.0)[..., None] * col * alpha
    layer += (np.asarray(edge, np.float32) / 255.0)[..., None] * 255.0 * 0.45
    layer += (np.asarray(glow, np.float32) / 255.0)[..., None] * col * 0.9
    return layer


def curve(x0, x1, y_of, n=90):
    return [(lerp(x0, x1, i / n), y_of(i / n)) for i in range(n + 1)]


# ---- app symbols: white shapes drawn around (0,0), s = half-size -------------

def sym_cut(d, s):      # a play triangle sliced by a cut
    d.polygon([(-0.62 * s, -0.78 * s), (0.86 * s, 0), (-0.62 * s, 0.78 * s)], fill=255)
    d.line([(-0.95 * s, 0.62 * s), (0.55 * s, -0.98 * s)], fill=0, width=int(0.16 * s))


def sym_record(d, s):
    d.ellipse([-s, -s, s, s], outline=255, width=int(0.13 * s))
    d.ellipse([-0.52 * s, -0.52 * s, 0.52 * s, 0.52 * s], fill=255)


def sym_photo(d, s):    # a lens: rings and a highlight
    d.ellipse([-s, -s, s, s], outline=255, width=int(0.13 * s))
    d.ellipse([-0.6 * s, -0.6 * s, 0.6 * s, 0.6 * s], outline=255, width=int(0.10 * s))
    d.ellipse([-0.22 * s, -0.22 * s, 0.22 * s, 0.22 * s], fill=255)
    d.ellipse([0.62 * s, -1.0 * s, 0.9 * s, -0.72 * s], fill=255)


def sym_docs(d, s):
    d.rounded_rectangle([-0.72 * s, -s, 0.72 * s, s], radius=int(0.12 * s), outline=255, width=int(0.12 * s))
    for i, wd in enumerate((0.42, 0.42, 0.42, 0.18)):
        y = (-0.5 + i * 0.34) * s
        d.line([(-0.42 * s, y), ((-0.42 + 2 * wd) * s, y)], fill=255, width=int(0.10 * s))


def sym_slides(d, s):
    d.rounded_rectangle([-s, -0.72 * s, s, 0.5 * s], radius=int(0.12 * s), outline=255, width=int(0.12 * s))
    for i, hgt in enumerate((0.3, 0.55, 0.8)):
        x = (-0.5 + i * 0.4) * s
        d.rectangle([x, (0.28 - hgt) * s, x + 0.22 * s, 0.28 * s], fill=255)
    d.line([(-0.45 * s, 0.95 * s), (0.45 * s, 0.95 * s)], fill=255, width=int(0.12 * s))
    d.line([(0, 0.5 * s), (0, 0.95 * s)], fill=255, width=int(0.12 * s))


def sym_audio(d, s):
    for i, hgt in enumerate((0.3, 0.62, 1.0, 0.5, 0.82, 0.38, 0.2)):
        x = (-0.9 + i * 0.3) * s
        d.rounded_rectangle([x - 0.08 * s, -hgt * s, x + 0.08 * s, hgt * s], radius=int(0.08 * s), fill=255)


def sym_music(d, s):    # two beamed notes
    w = int(0.13 * s)
    for x, top in ((-0.38 * s, -0.62 * s), (0.72 * s, -0.9 * s)):
        d.line([(x, top), (x, 0.52 * s)], fill=255, width=w)
        d.ellipse([x - 0.52 * s, 0.26 * s, x + 0.06 * s, 0.82 * s], fill=255)
    d.polygon([(-0.44 * s, -0.68 * s), (0.78 * s, -0.96 * s), (0.78 * s, -0.6 * s), (-0.44 * s, -0.32 * s)], fill=255)


def sym_studio(d, s):   # a staircase of level blocks under a crescent moon
    g, b = 0.68 * s, 0.6 * s
    for row, first in enumerate((2, 1, 0)):
        for col in range(first, 3):
            x, y = (col - 1.5) * g + (g - b) / 2, (row - 1.5) * g + (g - b) / 2
            d.rounded_rectangle([x, y, x + b, y + b], radius=int(0.09 * s), fill=255)
    # The moon sits in the open corner; a second circle bites the crescent out.
    mx, my, r = -0.62 * s, -0.66 * s, 0.38 * s
    d.ellipse([mx - r, my - r, mx + r, my + r], fill=255)
    bx, by, br = mx + 0.17 * s, my - 0.11 * s, 0.32 * s
    d.ellipse([bx - br, by - br, bx + br, by + br], fill=0)


def sym_wad(d, s):      # a channel tile with a play mark, and a row of small tiles under it
    w = int(0.12 * s)
    d.rounded_rectangle([-s, -0.92 * s, s, 0.34 * s], radius=int(0.2 * s), outline=255, width=w)
    d.polygon([(-0.2 * s, -0.62 * s), (0.34 * s, -0.29 * s), (-0.2 * s, 0.04 * s)], fill=255)
    for i in range(3):
        x = (-1.0 + i * 0.7) * s
        d.rounded_rectangle([x, 0.56 * s, x + 0.6 * s, 0.96 * s], radius=int(0.1 * s), fill=255)


def sym_animate(d, s):  # a ball bouncing along its path: three keyframes
    pts = [(-0.95 * s + 1.9 * s * i / 40, 0.62 * s - abs(math.sin(math.pi * 2 * i / 40)) * (1.25 * s if i < 20 else 0.8 * s)) for i in range(41)]
    for i in range(0, 40, 2):
        d.line([pts[i], pts[i + 1]], fill=255, width=int(0.07 * s))
    for (x, y), r in ((pts[0], 0.16), (pts[20], 0.2), (pts[30], 0.34)):
        d.ellipse([x - r * s, y - r * s, x + r * s, y + r * s], fill=255)
    d.line([(-s, 0.86 * s), (s, 0.86 * s)], fill=255, width=int(0.1 * s))


def sym_player(d, s):   # a play triangle in a ring, with a progress line under it
    r = 0.8 * s
    d.ellipse([-r, -s, r, -s + 2 * r], outline=255, width=int(0.12 * s))
    d.polygon([(-0.22 * s, -0.56 * s), (0.4 * s, -0.2 * s), (-0.22 * s, 0.16 * s)], fill=255)
    d.line([(-0.8 * s, 0.9 * s), (0.8 * s, 0.9 * s)], fill=255, width=int(0.1 * s))
    d.ellipse([-0.2 * s, 0.74 * s, 0.12 * s, 1.06 * s], fill=255)


def sym_suite(d, s):    # the family: a grid of app tiles, one lit larger
    g, b = 0.68 * s, 0.56 * s
    for row in range(3):
        for col in range(3):
            if row < 2 and col > 0:
                continue
            x, y = (col - 1.5) * g + (g - b) / 2, (row - 1.5) * g + (g - b) / 2
            d.rounded_rectangle([x, y, x + b, y + b], radius=int(0.14 * s), fill=255)
    d.rounded_rectangle([-0.5 * g + (g - b) / 2, -1.5 * g + (g - b) / 2, 1.5 * g - (g - b) / 2, 0.5 * g - (g - b) / 2], radius=int(0.2 * s), fill=255)


def sym_sheets(d, s):
    d.rounded_rectangle([-s, -0.8 * s, s, 0.8 * s], radius=int(0.12 * s), outline=255, width=int(0.12 * s))
    for f in (-0.27, 0.27):
        d.line([(-s, f * s), (s, f * s)], fill=255, width=int(0.09 * s))
    for f in (-0.34, 0.34):
        d.line([(f * s, -0.8 * s), (f * s, 0.8 * s)], fill=255, width=int(0.09 * s))


def star(d, cx, cy, r):
    pts = []
    for i in range(8):
        a = math.pi / 4 * i - math.pi / 2
        rr = r if i % 2 == 0 else r * 0.26
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
    d.polygon(pts, fill=255)


def sym_clean(d, s):    # three sparkles
    star(d, -0.15 * s, 0.1 * s, 0.85 * s)
    star(d, 0.7 * s, -0.62 * s, 0.38 * s)
    star(d, 0.62 * s, 0.72 * s, 0.26 * s)


SYMBOLS = {"Cut": sym_cut, "Record": sym_record, "Photo": sym_photo, "Docs": sym_docs,
           "Slides": sym_slides, "Audio": sym_audio, "Music": sym_music, "Sheets": sym_sheets, "Clean": sym_clean,
           "Studio": sym_studio, "Animate": sym_animate, "Player": sym_player, "Suite": sym_suite, "Wad": sym_wad}


class Shift:
    """Lets a symbol be drawn around (0,0) and land at (fx, fy)."""

    def __init__(self, d, fx, fy):
        self.d, self.fx, self.fy = d, fx, fy

    def _p(self, pts):
        return [(px + self.fx, py + self.fy) for px, py in pts]

    def _b(self, b):
        return [b[0] + self.fx, b[1] + self.fy, b[2] + self.fx, b[3] + self.fy]

    def polygon(self, pts, **k):
        self.d.polygon(self._p(pts), **k)

    def line(self, pts, **k):
        self.d.line(self._p(pts), **k)

    def ellipse(self, b, **k):
        self.d.ellipse(self._b(b), **k)

    def rectangle(self, b, **k):
        self.d.rectangle(self._b(b), **k)

    def rounded_rectangle(self, b, **k):
        self.d.rounded_rectangle(self._b(b), **k)


def art(app, accent, second, whole):
    """The right-hand art, at supersampled size, as a float RGB array.

    `whole` bakes in the fine rings and the symbol, for the preview. The app's
    copy leaves both out, because it draws them live and animated.
    """
    w, h = (W - PANEL) * SS, H * SS
    size = (w, h)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    t = (x / w * 0.55 + y / h * 0.45)
    dark = np.array([9, 9, 14], np.float32)
    deep = np.array(accent, np.float32) * 0.20 + np.array(second, np.float32) * 0.06
    img = dark[None, None, :] + (deep - dark)[None, None, :] * (t[..., None] ** 1.3)

    fx, fy = w * FOCAL[0], h * FOCAL[1]
    img += blob(size, fx, fy, w * 0.62, accent, 0.62)
    img += blob(size, w * 0.95, h * 0.05, w * 0.55, second, 0.42)
    img += blob(size, w * 0.10, h * 1.02, w * 0.60, second, 0.30)
    img += blob(size, fx, fy, w * 0.20, (255, 255, 255), 0.16)

    # sweeping glass ribbons, back to front
    for k, (amp, base, thick, col, a) in enumerate([
        (0.16, 0.70, 0.20, second, 0.26),
        (0.22, 0.60, 0.13, accent, 0.34),
        (0.12, 0.82, 0.09, (255, 255, 255), 0.10),
    ]):
        ph = 0.9 + k * 1.7
        top = curve(-0.05 * w, 1.05 * w, lambda u: h * (base - amp * math.sin(u * math.pi * 1.15 + ph)))
        bot = [(px, py + h * thick * (0.55 + 0.45 * math.sin(i / 90 * math.pi))) for i, (px, py) in enumerate(top)]
        img += ribbon(size, top, bot, col, a, 2.0 * SS)

    # fine rings round the focal point
    rings = Image.new("L", size, 0)
    rd = ImageDraw.Draw(rings)
    for i, r in enumerate((0.27, 0.36, 0.47, 0.60)):
        rr = w * r
        rd.ellipse([fx - rr, fy - rr, fx + rr, fy + rr], outline=int(120 - i * 24), width=SS)
    rings = rings.filter(ImageFilter.GaussianBlur(0.6 * SS))
    if whole:
        img += (np.asarray(rings, np.float32) / 255.0)[..., None] * 70.0

    if whole:
        spr = np.asarray(symbol(app, accent, SS), np.float32)
        n = spr.shape[0]
        x0, y0 = int(fx - n / 2), int(fy - n / 2)
        ya, yb, xa, xb = max(y0, 0), min(y0 + n, h), max(x0, 0), min(x0 + n, w)
        part = spr[ya - y0: yb - y0, xa - x0: xb - x0]
        img[ya:yb, xa:xb] = img[ya:yb, xa:xb] * (1.0 - part[..., 3:4] / 255.0) + part[..., :3]

    # vignette, and a little film grain so the gradients never band
    vx, vy = (x / w - 0.5), (y / h - 0.5)
    img *= (1.0 - 0.55 * (vx ** 2 + vy ** 2))[..., None]
    rng = np.random.default_rng(7)
    img += rng.normal(0.0, 2.2, (h, w, 1)).astype(np.float32)
    return np.clip(img, 0, 255)


def symbol(app, accent, scale):
    """The symbol with its shadow and glow, premultiplied RGBA, SYMBOL*scale square."""
    n = SYMBOL * scale
    c = n / 2
    s = (W - PANEL) * scale * 0.150
    mask = Image.new("L", (n, n), 0)
    SYMBOLS[app](Shift(ImageDraw.Draw(mask), c, c), s)
    mask = mask.filter(ImageFilter.GaussianBlur(0.35 * scale))
    m = np.asarray(mask, np.float32) / 255.0 * 0.94
    halo = np.asarray(mask.filter(ImageFilter.GaussianBlur(13 * scale)), np.float32) / 255.0
    shadow = np.asarray(ImageChops.offset(mask, 0, int(5 * scale)).filter(ImageFilter.GaussianBlur(7 * scale)), np.float32) / 255.0
    y = np.mgrid[0:n, 0:n][0].astype(np.float32)
    shade = 1.0 - 0.22 * np.clip((y - (c - s)) / (2 * s), 0, 1)
    # fade everything out before the sprite's edge so no square ever shows
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32)
    edge = np.clip((1.0 - np.sqrt((xx - c) ** 2 + (yy - c) ** 2) / c) / 0.18, 0, 1)
    glow = halo[..., None] * np.array(accent, np.float32) * 1.1 * edge[..., None]
    rgb = glow * (1.0 - m[..., None]) + (m * shade)[..., None] * 255.0
    alpha = m + (1.0 - m) * 0.45 * shadow * edge
    return np.clip(np.dstack([rgb, alpha * 255.0]), 0, 255).astype(np.uint8)


def icon(app, accent, second):
    """The app icon: a rounded dark tile lit in the app's colour, with its symbol."""
    n = 1024
    y, x = np.mgrid[0:n, 0:n].astype(np.float32)
    dark = np.array([10, 10, 15], np.float32)
    deep = np.array(accent, np.float32) * 0.30 + np.array(second, np.float32) * 0.08
    img = dark + (deep - dark) * (((x + y) / (2 * n)) ** 1.2)[..., None]
    img += blob((n, n), n * 0.5, n * 0.47, n * 0.60, accent, 0.75)
    img += blob((n, n), n * 0.95, n * 0.02, n * 0.60, second, 0.45)
    top = curve(-0.05 * n, 1.05 * n, lambda u: n * (0.80 - 0.10 * math.sin(u * math.pi * 1.1 + 0.6)))
    bot = [(px, py + n * 0.30) for px, py in top]
    img += ribbon((n, n), top, bot, second, 0.30, 4.0) * 0.8
    # the symbol, larger in the tile than in the splash
    s_ = n * 0.27
    mask = Image.new("L", (n, n), 0)
    SYMBOLS[app](Shift(ImageDraw.Draw(mask), n * 0.5, n * 0.47), s_)
    mask = mask.filter(ImageFilter.GaussianBlur(1.2))
    m = np.asarray(mask, np.float32) / 255.0 * 0.96
    halo = np.asarray(mask.filter(ImageFilter.GaussianBlur(46)), np.float32) / 255.0
    shadow = np.asarray(ImageChops.offset(mask, 0, 18).filter(ImageFilter.GaussianBlur(24)), np.float32) / 255.0
    img *= (1.0 - 0.45 * shadow[..., None])
    img += halo[..., None] * np.array(accent, np.float32) * 1.0
    shade = (1.0 - 0.20 * np.clip((y - (n * 0.47 - s_)) / (2 * s_), 0, 1))[..., None]
    img = img * (1.0 - m[..., None]) + m[..., None] * 255.0 * shade
    # a soft light along the top edge, like the rim of a glass tile
    img += (np.clip(1.0 - y / (n * 0.10), 0, 1) ** 2)[..., None] * 26.0
    im = Image.fromarray(np.clip(img, 0, 255).astype(np.uint8), "RGB")
    tile = Image.new("L", (n * 2, n * 2), 0)
    ImageDraw.Draw(tile).rounded_rectangle([0, 0, n * 2 - 1, n * 2 - 1], radius=int(n * 2 * 0.225), fill=255)
    im.putalpha(tile.resize((n, n), Image.LANCZOS))
    return im


def card(app, accent, second, whole):
    """The whole card with no text, RGBA at final size."""
    full = np.zeros((H * SS, W * SS, 3), np.float32)
    # left panel: near-black with the faintest lift toward the art
    px = np.linspace(0.0, 1.0, PANEL * SS, dtype=np.float32)[None, :, None]
    full[:, : PANEL * SS] = np.array([11, 11, 13], np.float32) + px * np.array([5, 5, 7], np.float32)
    full[:, PANEL * SS:] = art(app, accent, second, whole)
    # a soft shadow from the panel onto the art, and a hairline where they meet
    sh = np.clip(1.0 - np.arange((W - PANEL) * SS, dtype=np.float32) / (46 * SS), 0, 1) ** 2
    full[:, PANEL * SS:] *= (1.0 - 0.55 * sh)[None, :, None]
    full[:, PANEL * SS: PANEL * SS + SS] = full[:, PANEL * SS: PANEL * SS + SS] * 0.5 + 40
    im = Image.fromarray(np.clip(full, 0, 255).astype(np.uint8), "RGB").resize((W, H), Image.LANCZOS)
    corner = Image.new("L", (W * 4, H * 4), 0)
    ImageDraw.Draw(corner).rounded_rectangle([0, 0, W * 4 - 1, H * 4 - 1], radius=RADIUS * 4, fill=255)
    im.putalpha(corner.resize((W, H), Image.LANCZOS))
    return im


def preview(base, app, accent, tagline):
    """The card with the text the app draws live, for looking at."""
    S = 3
    im = base.resize((W * S, H * S), Image.LANCZOS)
    d = ImageDraw.Draw(im)
    bold, semi, reg = font("segoeuib.ttf", 46 * S), font("seguisb.ttf", 13 * S), font("segoeui.ttf", 13 * S)
    small = font("segoeui.ttf", 11 * S)
    x = 44 * S
    first = OTHER_NAMES.get(app, ("Anton", ""))[0]
    d.text((x, 92 * S), first, font=bold, fill=(255, 255, 255, 255))
    shown = OTHER_NAMES[app][2] if len(OTHER_NAMES.get(app, ())) > 2 else app   # the coloured word, if not the key
    d.text((x + d.textlength(first, font=bold), 92 * S), shown, font=bold, fill=accent + (255,))
    d.text((x + 2 * S, 160 * S), tagline, font=reg, fill=(190, 190, 198, 255))
    d.text((x + 2 * S, 182 * S), "Version 0.3.0", font=reg, fill=(138, 138, 148, 255))
    d.text((x + 2 * S, 508 * S), "Loading title presets...", font=reg, fill=(190, 190, 198, 255))
    d.rectangle([x + 2 * S, 536 * S, x + 298 * S, 536 * S + 2 * S], fill=(42, 42, 50, 255))
    d.rectangle([x + 2 * S, 536 * S, x + 190 * S, 536 * S + 2 * S], fill=accent + (255,))
    d.text((x + 2 * S, 562 * S), "Part of AntonSuite", font=semi, fill=(228, 228, 233, 255))
    d.text((x + 2 * S, 584 * S), "\u00a9 2026 Anton Retro", font=small, fill=(138, 138, 148, 255))
    return im.resize((W, H), Image.LANCZOS)


def main():
    os.makedirs(OUT, exist_ok=True)
    os.makedirs(ICONS, exist_ok=True)
    only = [a.lower() for a in sys.argv[1:]]
    for app, accent, second, tagline in APPS:
        if only and app.lower() not in only:
            continue
        name = OTHER_NAMES[app][1] if app in OTHER_NAMES else "anton" + app.lower()
        with open(os.path.join(OUT, name + ".rgba"), "wb") as f:
            f.write(card(app, accent, second, False).tobytes())
        spr = Image.fromarray(symbol(app, accent, 3), "RGBA").resize((SYMBOL, SYMBOL), Image.LANCZOS)
        with open(os.path.join(OUT, name + "-symbol.rgba"), "wb") as f:
            f.write(spr.tobytes())
        preview(card(app, accent, second, True), app, accent, tagline).save(os.path.join(OUT, name + "-preview.png"))
        ic = icon(app, accent, second)
        ic.save(os.path.join(ICONS, name + ".png"))
        with open(os.path.join(ICONS, name + "-64.rgba"), "wb") as f:   # the window icon
            f.write(ic.convert("RGBA").resize((64, 64), Image.LANCZOS).tobytes())
        ic.save(os.path.join(ICONS, name + ".ico"), sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
        print("wrote", name)


if __name__ == "__main__":
    main()
