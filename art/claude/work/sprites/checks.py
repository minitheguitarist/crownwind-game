"""Automatic sprite checks (spec §5.4)."""
import numpy as np
from collections import deque
from .common import W, H, SOLE_ROW

def _block_offset(ref, img, box, r=8):
    y0, y1, x0, x1 = box; A = ref[y0:y1, x0:x1]; best = None
    for dy in range(-r, r + 1):
        for dx in range(-r, r + 1):
            if y0 + dy < 0 or x0 + dx < 0 or y1 + dy > img.shape[0] or x1 + dx > img.shape[1]: continue
            B = img[y0 + dy:y1 + dy, x0 + dx:x1 + dx]
            d = int(((A != B).any(2) & ((A[:, :, 3] > 0) | (B[:, :, 3] > 0))).sum())
            if best is None or d < best[0] or (d == best[0] and abs(dx) + abs(dy) < abs(best[1]) + abs(best[2])):
                best = (d, dx, dy)
    return best

def face_offsets(frames, box):
    """(dx, dy, residual px) of the face block of every frame vs frame 1; residual 0 = face identical."""
    out = []
    for f in frames:
        d, dx, dy = _block_offset(frames[0], f, box)
        out.append((dx, dy, d))
    return out

def _components(mask):
    lab = np.zeros(mask.shape, int); sizes = []; k = 0
    for y, x in zip(*np.where(mask)):
        if lab[y, x]: continue
        k += 1; q = deque([(y, x)]); lab[y, x] = k; c = 0
        while q:
            cy, cx = q.popleft(); c += 1
            for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                ny, nx = cy + dy, cx + dx
                if 0 <= ny < mask.shape[0] and 0 <= nx < mask.shape[1] and mask[ny, nx] and not lab[ny, nx]:
                    lab[ny, nx] = k; q.append((ny, nx))
        sizes.append(c)
    return lab, sizes

def leg_blobs(frame, region):
    y0, y1, x0, x1 = region
    m = np.zeros(frame.shape[:2], bool); m[y0:y1, x0:x1] = frame[y0:y1, x0:x1, 3] > 0
    return len([s for s in _components(m)[1] if s >= 4])

def ground_ok(frame):
    return not frame[SOLE_ROW + 1:, :, 3].any()

def edges_clear(frame):
    a = frame[:, :, 3] > 0
    return not (a[:, 0].any() or a[:, -1].any() or a[0, :].any())

def interior_holes(frame, region, max_size=3):
    """Pinholes: enclosed transparent areas of <= max_size px (larger enclosed areas are negative space between limbs)."""
    y0, y1, x0, x1 = region
    tr = frame[:, :, 3] == 0; ext = np.zeros_like(tr); q = deque()
    h, w = tr.shape
    for y in range(h):
        for x in (0, w - 1):
            if tr[y, x] and not ext[y, x]: ext[y, x] = True; q.append((y, x))
    for x in range(w):
        for y in (0, h - 1):
            if tr[y, x] and not ext[y, x]: ext[y, x] = True; q.append((y, x))
    while q:
        y, x = q.popleft()
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ny, nx = y + dy, x + dx
            if 0 <= ny < h and 0 <= nx < w and tr[ny, nx] and not ext[ny, nx]: ext[ny, nx] = True; q.append((ny, nx))
    holes = tr & ~ext
    lab, sizes = _components(holes)
    small = np.isin(lab, [i + 1 for i, s in enumerate(sizes) if s <= max_size])
    return int(small[y0:y1, x0:x1].sum())

def _holes_mask(frame, max_size):
    tr = frame[:, :, 3] == 0; ext = np.zeros_like(tr); q = deque(); h, w = tr.shape
    for y in range(h):
        for x in (0, w - 1):
            if tr[y, x] and not ext[y, x]: ext[y, x] = True; q.append((y, x))
    for x in range(w):
        for y in (0, h - 1):
            if tr[y, x] and not ext[y, x]: ext[y, x] = True; q.append((y, x))
    while q:
        y, x = q.popleft()
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ny, nx = y + dy, x + dx
            if 0 <= ny < h and 0 <= nx < w and tr[ny, nx] and not ext[ny, nx]: ext[ny, nx] = True; q.append((ny, nx))
    lab, sizes = _components(tr & ~ext)
    return np.isin(lab, [i + 1 for i, s in enumerate(sizes) if s <= max_size])

def fill_pinholes(frame, max_size=3):
    """Fill pinholes (enclosed transparent areas <= max_size px) with the opaque pixel above (or left)."""
    o = frame.copy()
    for y, x in sorted(zip(*np.where(_holes_mask(o, max_size)))):
        o[y, x] = o[y - 1, x] if y > 0 and o[y - 1, x, 3] else o[y, max(0, x - 1)]
    return o

def _contacts(frame):
    """x-centres of the blobs touching the sole rows."""
    m = np.zeros(frame.shape[:2], bool); m[SOLE_ROW - 1:SOLE_ROW + 1] = frame[SOLE_ROW - 1:SOLE_ROW + 1, :, 3] > 0
    lab, sizes = _components(m)
    return [float(np.where(lab == i + 1)[1].mean()) for i in range(len(sizes))]

def slide_ratio(frames, fps, ground_speed_px_s, loop=False):
    """Planted foot backward travel per second / ground speed. 1.0 = no sliding."""
    n = len(frames); steps = []
    pairs = range(n) if loop else range(n - 1)
    for k in pairs:
        a, b = _contacts(frames[k]), _contacts(frames[(k + 1) % n])
        if not a or not b: continue
        dx = min((bb - aa for aa in a for bb in b), key=abs)
        steps.append(-dx)
    if not steps or ground_speed_px_s == 0: return 0.0
    return float(np.mean(steps)) * fps / ground_speed_px_s
