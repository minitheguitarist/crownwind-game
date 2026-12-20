"""Pull a clean master sprite out of a reference sheet (spike/extract.py + spike/clean.py)."""
import numpy as np
from collections import deque
from PIL import Image
from .common import W, H, SOLE_ROW, OUTLINE

def _flood_bg(reg, bg, tol=60):
    near = np.abs(reg - bg).sum(2) <= tol; h, w = near.shape
    m = np.zeros_like(near); q = deque()
    for y in range(h):
        for x in (0, w - 1):
            if near[y, x] and not m[y, x]: m[y, x] = True; q.append((y, x))
    for x in range(w):
        for y in (0, h - 1):
            if near[y, x] and not m[y, x]: m[y, x] = True; q.append((y, x))
    while q:
        y, x = q.popleft()
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ny, nx = y + dy, x + dx
            if 0 <= ny < h and 0 <= nx < w and near[ny, nx] and not m[ny, nx]: m[ny, nx] = True; q.append((ny, nx))
    return m

def _largest_blob(a):
    lab = np.zeros(a.shape, int); best = (0, 0); n = 0
    for y in range(a.shape[0]):
        for x in range(a.shape[1]):
            if a[y, x] and not lab[y, x]:
                n += 1; q = deque([(y, x)]); lab[y, x] = n; c = 0
                while q:
                    cy, cx = q.popleft(); c += 1
                    for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        ny, nx = cy + dy, cx + dx
                        if 0 <= ny < a.shape[0] and 0 <= nx < a.shape[1] and a[ny, nx] and not lab[ny, nx]: lab[ny, nx] = n; q.append((ny, nx))
                if c > best[0]: best = (c, n)
    return lab == best[1]

def extract_master(ref, crop, height, colors=32, x_anchor=None):
    """64x96 RGBA frame, soles on SOLE_ROW, ~`height` px tall, <= `colors` colours."""
    im = np.array(Image.open(ref).convert('RGB')).astype(int)
    x0, y0, x1, y1 = crop; reg = im[y0:y1, x0:x1]
    bg = reg[2, 2].copy()
    BG = _flood_bg(reg, bg)
    rows = np.where((~BG).sum(1) > 3)[0]; top, bot = rows.min(), rows.max()
    for r in range(bot, bot - 8, -1):                    # floor line under the feet
        if (~BG[r]).sum() > 0.6 * BG.shape[1]: bot = r - 1
    scale = (bot - top + 1) / height
    w = int(np.ceil(reg.shape[1] / scale))
    out = np.zeros((height, w, 4), int)
    for j in range(height):
        for i in range(w):
            ya, yb = int(top + j * scale), int(top + (j + 1) * scale); xa, xb = int(i * scale), int((i + 1) * scale)
            fg = ~BG[ya:max(yb, ya + 1), xa:max(xb, xa + 1)]
            if fg.size == 0 or fg.mean() < 0.5: continue
            cy, cx = (ya + yb) // 2, (xa + xb) // 2
            out[j, i, :3] = np.median(reg[max(0, cy - 1):cy + 1, max(0, cx - 1):cx + 1].reshape(-1, 3), axis=0)
            out[j, i, 3] = 255
    a = out[:, :, 3] > 0
    pal = Image.fromarray(out[:, :, :3].astype(np.uint8)).quantize(colors=colors, method=Image.Quantize.MAXCOVERAGE, dither=Image.Dither.NONE).convert('RGB')
    o = np.dstack([np.array(pal).astype(int), out[:, :, 3]])
    keep = _largest_blob(a); o[~keep] = 0
    # clean (spike/clean.py): fringe -> transparent, trapped paper under the knees, holes, outline, specks
    hh, ww = o.shape[:2]
    def edge_of(op):
        p = np.pad(op, 1); return op & ~(p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:])
    op = o[:, :, 3] > 0
    o[edge_of(op) & (np.abs(o[:, :, :3] - bg).sum(2) < 45)] = 0
    for y in range(int(hh * 0.82), hh):
        for x in range(ww):
            if o[y, x, 3] and np.abs(o[y, x, :3] - bg).sum() < 70: o[y, x] = 0
    tr = o[:, :, 3] == 0
    ext = _flood_bg(np.where(tr[:, :, None], 0, 999), 0, 0)
    for y, x in zip(*np.where(tr & ~ext)):
        o[y, x] = o[y - 1, x] if o[y - 1, x, 3] else o[y, x - 1]
    op = o[:, :, 3] > 0
    o[edge_of(op) & (o[:, :, :3].max(2) > 95)] = OUTLINE
    op = o[:, :, 3] > 0; p = np.pad(op, 1)
    nb = sum(np.roll(np.roll(p, dy, 0), dx, 1) for dy in (-1, 0, 1) for dx in (-1, 0, 1))[1:-1, 1:-1] - op
    o[op & (nb <= 1)] = 0
    ys, xs = np.where(o[:, :, 3] > 0); o = o[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    F = np.zeros((H, W, 4), int); h2, w2 = o.shape[:2]
    oy = SOLE_ROW + 1 - h2; ox = (x_anchor if x_anchor is not None else 32 - w2 // 2 + 2)
    F[oy:oy + h2, ox:ox + w2] = o
    return F
