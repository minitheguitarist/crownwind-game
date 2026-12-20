"""Shared constants and pixel helpers for the Crownwind character sprites."""
import numpy as np
from PIL import Image

FRAME = (64, 96)            # width, height
W, H = FRAME
PIVOT = (32, 88)            # game may assume (32, 89): verify with Codex at hand-off
SOLE_ROW = PIVOT[1] - 1     # lowest opaque row
OUTLINE = np.array([43, 29, 36, 255])

def load(path):
    return np.array(Image.open(path).convert('RGBA')).astype(int)

def save(arr, path):
    Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8)).save(path)

def over(base, top):
    o = base.copy(); m = top[:, :, 3] > 0; o[m] = top[m]; return o

def shift(a, dx, dy):
    dx, dy = int(dx), int(dy); h, w = a.shape[:2]; o = np.zeros_like(a)
    ys = slice(max(0, dy), min(h, h + dy)); yd = slice(max(0, -dy), min(h, h - dy))
    xs = slice(max(0, dx), min(w, w + dx)); xd = slice(max(0, -dx), min(w, w - dx))
    o[ys, xs] = a[yd, xd]; return o

def take(img, mask):
    o = np.zeros_like(img); m = mask & (img[:, :, 3] > 0); o[m] = img[m]; return o

def thick_line(img, p0, p1, width, cols):
    """Filled limb segment with 1 px outline; cols = (dark, mid, lit) RGBA rows."""
    (x0, y0), (x1, y1) = p0, p1
    n = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
    h, w = img.shape[:2]
    for t in range(n):
        cx = x0 + (x1 - x0) * t / max(1, n - 1); cy = y0 + (y1 - y0) * t / max(1, n - 1)
        for y in range(int(cy) - 1, int(cy) + 2):
            for x in range(int(round(cx - width / 2)), int(round(cx + width / 2)) + 1):
                if 0 <= x < w and 0 <= y < h:
                    d = x - (cx - width / 2)
                    img[y, x] = OUTLINE if (d < 0.8 or d > width - 0.2) else (cols[0] if d < 2 else (cols[2] if d > width - 1.5 else cols[1]))
    return img
