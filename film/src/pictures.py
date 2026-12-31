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
# What this version looks like when it is started for the first time, as in `first.toml`.
FIRST = [
    'look.font="Inter"', 'bar.order=["pill"]', 'bar.left=["apps"]', 'bar.right=["ai", "tray", "status", "show-desktop"]', 'status.devices=true', 'pill.progress=true', 'pill.lyrics=true', 'ai.detail="marks"',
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
    subprocess.run([SMOOTH, '--render', view, name, *(f'set={s}' for s in FIRST), *more, f'wall={TMP / behind}.png'], check=True)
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


def sun():
    """The same place at four times of the day."""
    img, w, h = Image.new('RGB', (1600, 300)), 400, 300
    for i, name in enumerate(PHASES):
        part = Image.open(TMP / f'wall-{name}.png').resize((round(W * h / H), h), Image.LANCZOS)
        img.paste(part.crop(((part.width - w) // 2 - 30, 0, (part.width + w) // 2 - 30, h)), (i * w, 0))
    img.save(OUT / 'features/sun.jpg', quality=90, optimize=True)


def banner():
    """A loop for the top: from dawn to night, and what the pill tells meanwhile."""
    w, h, stay, steps, step = 1280, 360, 2200, 14, 50
    tells = ['pill-music-lyrics', 'pill-toast', 'pill-download', 'pill-timer']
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

    def still(phase, tell):
        s = Scene(phase, w, h, 320, 560).put('bar', w / 2, h, 'screen=1280x720', 'set=bar.right=["tray", "status", "show-desktop"]', f'open={tell}')
        img = s.picture()
        img.paste(sign, ((w - sign.width) // 2, 96), sign)
        return img

    with ThreadPoolExecutor(4) as pool:
        stills = list(pool.map(still, PHASES, tells))
    frames, times = [], []
    for a, b in zip(stills, stills[1:] + stills[:1]):
        frames.append(a)
        times.append(stay)
        for n in range(1, steps):
            k = n / steps
            frames.append(Image.blend(a, b, k * k * (3 - 2 * k)))
            times.append(step)
    # Every frame whole: what is left of the one before shows as squares.
    frames[0].save(OUT / 'banner.webp', save_all=True, append_images=frames[1:], duration=times, loop=0, quality=80, method=4, kmin=0, kmax=1)


if __name__ == '__main__':
    TMP.mkdir(parents=True, exist_ok=True)
    for name, v in (('black', 0), ('white', 255)):
        Image.new('RGB', (64, 64), (v, v, v)).save(TMP / f'{name}.png')
    for name in PHASES:
        wall(name)
    jobs = {'dark': [dark], 'light': [light], 'clipboard': [clipboard], 'features': features(), 'banner': [banner]}
    with ThreadPoolExecutor(4) as pool:
        for done in [pool.submit(j) for name in sys.argv[1:] or jobs for j in jobs[name]]:
            done.result()
