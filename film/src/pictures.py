"""The still pictures of the readme: python film/src/pictures.py [name …]

Every view is drawn by the program itself (`smooth --render`) with made-up data. This only paints the wallpapers, and puts
the views on them. Needs `numpy pillow`, and `cargo build --release` before it."""
import itertools
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

SMOOTH = Path('target/release/smooth.exe').resolve()
TMP = Path('target/pictures')
OUT = Path('docs/images')
W, H = 1920, 1080
COUNT = itertools.count()
FONTS = [Path(d, f) for d in (os.path.expandvars('%LOCALAPPDATA%/Microsoft/Windows/Fonts'), 'C:/Windows/Fonts') for f in ('Inter_28pt-SemiBold.ttf', 'Inter-SemiBold.ttf')] + [Path('C:/Windows/Fonts/seguisb.ttf')]
# How the bar of this version is meant to be used: the pill in the middle, and beside it what belongs together.
LOOK = [
    'look.font="Inter"', 'bar.order=["apps", "pill", "memory", "cpu", "disk"]', 'bar.left=[]', 'bar.right=["status", "ai"]', 'bar.meters="compact"', 'status.devices=true', 'status.hidden=["weather", "battery"]', 'pill.progress=true', 'pill.lyrics=true',
    'quick.tiles=["network", "bluetooth", "sound", "flux", "quiet", "focus", "theme", "screenshot", "colour-picker", "cast", "accessibility"]',
]
# Sky above, sky at the horizon, hills far and near, the sun or the moon (x, y, size), its light, stars, and the accent.
PHASES = {
    'dawn': ((92, 104, 168), (255, 190, 160), (150, 120, 160), (38, 34, 66), (0.30, 0.56, 0.030), (255, 226, 190), 0.0, '#ff9d7a'),
    'day': ((64, 132, 214), (206, 230, 246), (128, 170, 200), (28, 74, 92), (0.72, 0.20, 0.032), (255, 250, 226), 0.0, '#3f8fe0'),
    'dusk': ((62, 42, 112), (255, 142, 96), (140, 74, 120), (30, 18, 48), (0.66, 0.57, 0.034), (255, 206, 140), 0.15, '#ff8a5c'),
    'night': ((8, 12, 34), (34, 56, 104), (24, 40, 78), (5, 9, 22), (0.24, 0.17, 0.015), (226, 234, 255), 1.0, '#7c9cff'),
}


def wall(name):
    path = TMP / f'wall-{name}.png'
    top, low, far, near, (sx, sy, size), light, stars, _ = PHASES[name]
    y, x = np.mgrid[0:H, 0:W].astype(np.float32)
    c = lambda v: np.array(v, np.float32)
    t = np.clip(y / (H * 0.66), 0, 1)[..., None] ** 1.5
    img = c(top) * (1 - t) + c(low) * t
    rng = np.random.default_rng(7)
    if stars:
        sky = np.random.default_rng(3)
        for _ in range(420):
            px, py, b = int(sky.integers(W)), int(sky.integers(int(H * 0.5))), sky.random() ** 3
            img[py : py + 1 + (b > 0.6), px : px + 1 + (b > 0.6)] += 200 * b * stars
    d = np.hypot(x - sx * W, y - sy * H)
    r = size * W
    img += (c(light) - img) * (0.55 * np.exp(-((d / (r * 5)) ** 1.1)))[..., None]
    img += (c(light) - img) * np.clip(r - d + 0.5, 0, 1)[..., None]
    for i in range(6):
        k = i / 5
        ridge = H * (0.56 + 0.085 * i)
        for n in range(1, 6):
            ridge = ridge + H * 0.045 / n * np.sin(x[0] / W * 2.3 * n * (1.4 - 0.12 * i) + rng.random() * 9)
        body = c(far) * (1 - k) + c(near) * k
        # Mist gathers at the foot of each.
        mist = np.clip((y - ridge) / (H * 0.22), 0, 1)[..., None] * 0.35 * (1 - k)
        img += (body * (1 - mist) + c(low) * mist - img) * np.clip(y - ridge + 0.5, 0, 1)[..., None]
    img += rng.normal(0, 1.2, img.shape[:2])[..., None]
    Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).save(path)


def render(view, behind, *more):
    name = TMP / f'view-{next(COUNT)}.png'
    subprocess.run([SMOOTH, '--render', view, name, *(f'set={s}' for s in LOOK), *more, f'wall={TMP / behind}.png'], check=True)
    return np.asarray(Image.open(name).convert('RGB'), np.float32)


class Scene:
    """Part of a screen, from `x` and `y` on, `w` by `h` large."""

    def __init__(self, phase, w=W, h=H, x=0, y=0, light=False):
        full = Image.open(TMP / f'wall-{phase}.png')
        self.wall, self.soft = (np.asarray(i.crop((x, y, x + w, y + h)), np.float32) for i in (full, full.filter(ImageFilter.GaussianBlur(30))))
        self.more = [f'accent={PHASES[phase][7]}'] + ['light'] * light
        self.img = self.wall.copy()

    def put(self, view, x, y, *more, middle=False):
        """`x` and `y`: where the middle and the foot of it are, or its middle.

        Drawn on black and on white, which tells how much of what is behind shows through. A panel blurs that, and has a
        colour of its own; its shadow has none, and leaves the wallpaper sharp."""
        black, white = render(view, 'black', *self.more, *more), render(view, 'white', *self.more, *more)
        h, w = black.shape[:2]
        left, up = round(x - w / 2), round(y - h / (2 if middle else 1))
        x0, y0, x1, y1 = max(left, 0), max(up, 0), min(left + w, self.img.shape[1]), min(up + h, self.img.shape[0])
        cut = np.s_[y0 - up : y1 - up, x0 - left : x1 - left]
        black, white, at = black[cut], white[cut], np.s_[y0:y1, x0:x1]
        through = np.clip(white - black, 0, 255) / 255
        panel = np.clip(black.max(-1, keepdims=True) / 8, 0, 1)
        behind = self.wall[at] * (1 - panel) + self.soft[at] * panel
        self.img[at] = black + through * np.where(self.img[at] == self.wall[at], behind, self.img[at])
        return self

    def picture(self):
        return Image.fromarray(np.clip(self.img, 0, 255).astype(np.uint8))

    def save(self, name):
        path = OUT / f'{name}.jpg'
        path.parent.mkdir(parents=True, exist_ok=True)
        self.picture().save(path, quality=88, optimize=True, progressive=True)


def dark():
    s = Scene('night')
    s.put('bar', W / 2, H, 'open=pill-music-lyrics').put('quick', 1680, 990).put('home', W / 2, 990).put('start', 340, 990).save('dark')


def light():
    s = Scene('day', light=True)
    s.put('bar', W / 2, H, 'open=pill-music-lyrics').put('flux', 1680, 990).put('lyrics', W / 2, 990).put('weather', 230, 990).save('light')


def clipboard():
    s = Scene('dusk', 1500, 694, 300, 330)
    s.put('clips', 470, 347, middle=True).put('pill-shot', 1195, 155, middle=True).put('shot', 1195, 415, middle=True).save('clipboard')


def feature(name, view, phase, w, h, *more, at=(300, 300)):
    Scene(phase, w, h, *at).put(view, w / 2, h / 2, *more, middle=True).save(f'features/{name}')


def features():
    return [
        lambda: feature('flux', 'flux', 'dusk', 560, 600, at=(930, 330)),
        lambda: feature('night-light', 'quick-no-flux', 'dusk', 560, 600, at=(930, 330)),
        lambda: feature('lyrics', 'player-lyrics', 'night', 620, 480),
        lambda: feature('lyrics-pill', 'pill-music-lyrics', 'night', 1000, 150, 'scale=1.5', at=(200, 420)),
        lambda: feature('batteries', 'batteries', 'day', 620, 420, at=(500, 420)),
        lambda: feature('clean-memory', 'menu-bar', 'day', 620, 420, 'scale=1.3', at=(700, 420)),
        lambda: feature('download', 'pill-download', 'dawn', 620, 420, 'scale=1.6', at=(500, 420)),
        lambda: feature('wallpaper-settings', 'settings-look', 'dawn', 1040, 740, 'set=desktop.dynamic=true', 'scroll=560', at=(400, 200)),
        sun,
    ]


def centred():
    """The bar with a wide pill, a smaller one and the smallest."""
    s = Scene('dusk', W, 380, 0, 560)
    s.img[:, W // 2 - 1 : W // 2 + 1] += (255 - s.img[:, W // 2 - 1 : W // 2 + 1]) * 0.45
    for i, tells in enumerate(['music-lyrics', 'greeting', 'dot']):
        s.put('bar', W / 2, 136 + 116 * i, 'set=look.shadows=0', f'open=pill-{tells}')
    s.save('features/centred')


def sun():
    """The same place at four times of the day."""
    img, w, h = Image.new('RGB', (1600, 300)), 400, 300
    for i, name in enumerate(PHASES):
        part = Image.open(TMP / f'wall-{name}.png').resize((round(W * h / H), h), Image.LANCZOS)
        img.paste(part.crop(((part.width - w) // 2 - 30, 0, (part.width + w) // 2 - 30, h)), (i * w, 0))
    img.save(OUT / 'features/sun.jpg', quality=90, optimize=True)


def shape(w, h, round_, big=4):
    """How much of each pixel a rounded box covers."""
    m = Image.new('L', (w * big, h * big))
    ImageDraw.Draw(m).rounded_rectangle((0, 0, w * big - 1, h * big - 1), round_ * big, fill=255)
    return np.asarray(m.resize((w, h), Image.LANCZOS), np.float32)[..., None] / 255


class Bar:
    """The islands of one bar, each as `(left, top, light, through)`: the light it gives, and how much of what is behind shows."""

    def __init__(self, w, phase, tells):
        self.more = ['screen=1280x720', 'look.shadows=0', 'bar.order=["apps", "pill", "memory"]', 'bar.right=["status"]']
        self.more = [m if m.startswith('screen') else f'set={m}' for m in self.more] + [f'accent={PHASES[phase][7]}', f'open={tells}']
        black, white = render('bar', 'black', *self.more), render('bar', 'white', *self.more)
        self.h, through = black.shape[0], np.clip(white - black, 0, 255) / 255
        there = np.flatnonzero(np.diff((through.mean(-1) < 0.97).any(0).astype(int), prepend=0, append=0))
        self.parts = []
        for x0, x1 in there.reshape(-1, 2):
            rows = np.flatnonzero((through[:, x0:x1].mean(-1) < 0.97).any(1))
            y0, y1 = rows[0], rows[-1] + 1
            self.parts.append((x0, y0 - self.h, black[y0:y1, x0:x1], through[y0:y1, x0:x1]))
        middle = self.parts[1][0] + self.parts[1][2].shape[1] / 2
        assert len(self.parts) == 4 and abs(middle - w / 2) <= 1, f'{tells}: {[(p[0], p[2].shape) for p in self.parts]}'


def banner():
    """A loop for the top: from dawn to night, and what the pill tells meanwhile. It stays in the middle, and the others move."""
    w, h, stay, steps, step = 1280, 360, 2000, 18, 33
    tells = ['pill-music-lyrics', 'pill-greeting', 'pill-toast', 'pill-timer']
    big = 4
    font = ImageFont.truetype(next(p for p in FONTS if p.is_file()), 74 * big)
    # The sign and the name, drawn large and made smaller for smooth edges. Large letters stand closer together.
    tight, name = -0.025 * font.size, 'Smooth'
    left = 96 * big
    ends = [left + font.getlength(name[:i]) + i * tight for i in range(len(name) + 1)]
    sign = Image.new('RGBA', (round(ends[-1]) + 4 * big, 100 * big))
    d = ImageDraw.Draw(sign)
    for i, c in enumerate([(122, 162, 255), (166, 192, 255), (166, 192, 255), (122, 162, 255)]):
        a, b = i % 2 * 38 * big, (13 + i // 2 * 38) * big
        d.rounded_rectangle((a, b, a + 34 * big, b + 34 * big), 11 * big, fill=c)
    for x, letter in zip(ends, name):
        d.text((x, 49 * big), letter, (255, 255, 255), font, anchor='lm')
    sign = sign.resize((sign.width // big, sign.height // big), Image.LANCZOS)
    scenes = [Scene(phase, w, h, 320, 560) for phase in PHASES]
    with ThreadPoolExecutor(4) as pool:
        bars = list(pool.map(lambda p, t: Bar(w, p, t), PHASES, tells))

    def pill(a, b, k):
        """Its glass takes the new size, while what it told goes and the next comes."""
        if k == 0:
            return a
        lerp = lambda u, v: u + (v - u) * k
        (_, ay, al, at), (_, by, bl, bt) = a, b
        pw, ph = round(lerp(al.shape[1], bl.shape[1]) / 2) * 2, round(lerp(al.shape[0], bl.shape[0]))
        mask, inner = shape(pw, ph, min(23, ph / 2)), np.zeros((ph, pw, 1), np.float32)
        inner[1:-1, 1:-1] = shape(pw - 2, ph - 2, min(22, ph / 2 - 1))
        # The colour of the glass, from a place where nothing is written, and that of its border.
        glass, rim = (lerp(al[y, 60], bl[y, 60]) for y in (4, 0))
        clear = lerp(at[4, 60], bt[4, 60])
        light, through = glass * inner + rim * (mask - inner), 1 - (1 - clear) * mask
        for (l, t), much in (((al, at), 1 - k * 3), ((bl, bt), k * 3 - 2)):
            if much > 0:
                cw, ch = min(pw, l.shape[1]) - 12, min(ph, l.shape[0]) - 6
                of, to = (np.s_[(y - ch) // 2 : (y - ch) // 2 + ch, (x - cw) // 2 : (x - cw) // 2 + cw] for y, x in (l.shape[:2], (ph, pw)))
                # Only what is written, so that no edge of the old size shows.
                soft_ = np.minimum(1, np.minimum(np.arange(cw), np.arange(cw)[::-1]) / 10)[None, :, None] * much * inner[to]
                light[to] += (l[of] - l[4, 60]) * soft_
                through[to] += (t[of] - t[4, 60]) * soft_
        return (w - pw) // 2, round(lerp(ay + al.shape[0], by + bl.shape[0])) - ph, light, through

    def frame(i, k):
        a, b, j = bars[i], bars[(i + 1) % 4], (i + 1) % 4
        wall, soft = (getattr(scenes[i], v) * (1 - k) + getattr(scenes[j], v) * k for v in ('wall', 'soft'))
        parts = []
        for n, (p, q) in enumerate(zip(a.parts, b.parts)):
            if n == 1:
                parts.append(pill(p, q, k))
                continue
            # Its colours change with the light. One that is wider in the next scene keeps the side towards the pill.
            if p[2].shape == q[2].shape:
                light, through = p[2] * (1 - k) + q[2] * k, p[3] * (1 - k) + q[3] * k
            else:
                light, through = (p if k < 0.5 else q)[2:]
            side = (lambda o: o[0] + o[2].shape[1]) if n == 0 else (lambda o: o[0])
            x = side(p) * (1 - k) + side(q) * k - (light.shape[1] if n == 0 else 0)
            parts.append((round(x), p[1], light, through))
        shade = np.zeros((h, w), np.float32)
        for x, y, light, _ in parts:
            shade[h + y : h + y + light.shape[0], x : x + light.shape[1]] = shape(light.shape[1], light.shape[0], 20)[..., 0]
        dark = np.asarray(Image.fromarray((shade * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(12)), np.float32)[..., None] / 255
        img = wall * (1 - 0.4 * dark)
        for x, y, light, through in parts:
            at = np.s_[h + y : h + y + light.shape[0], x : x + light.shape[1]]
            inside = shape(light.shape[1], light.shape[0], 20)
            img[at] = light + through * (soft[at] * inside + img[at] * (1 - inside))
        img = Image.fromarray(np.clip(img, 0, 255).astype(np.uint8))
        img.paste(sign, ((w - sign.width) // 2, 96), sign)
        return img

    frames, times = [], []
    for i in range(4):
        for n in range(steps):
            k = n / steps
            frames.append(frame(i, k * k * (3 - 2 * k)))
            times.append(stay if n == 0 else step)
    # Every frame whole: what is left of the one before shows as squares.
    frames[0].save(OUT / 'banner.webp', save_all=True, append_images=frames[1:], duration=times, loop=0, quality=80, method=4, kmin=0, kmax=1)
    # Some moments of it, to look at.
    sheet = Image.new('RGB', (w, h * 6))
    for n, (i, k) in enumerate([(0, 0), (0, 0.1), (0, 0.25), (0, 0.8), (1, 0.8), (3, 0.9)]):
        sheet.paste(frame(i, k), (0, h * n))
    sheet.save(TMP / 'banner-sheet.png')


if __name__ == '__main__':
    TMP.mkdir(parents=True, exist_ok=True)
    for name, v in (('black', 0), ('white', 255)):
        Image.new('RGB', (64, 64), (v, v, v)).save(TMP / f'{name}.png')
    for name in PHASES:
        wall(name)
    jobs = {'dark': [dark], 'light': [light], 'clipboard': [clipboard], 'centred': [centred], 'features': features(), 'banner': [banner]}
    with ThreadPoolExecutor(4) as pool:
        for done in [pool.submit(j) for name in sys.argv[1:] or jobs for j in jobs[name]]:
            done.result()
