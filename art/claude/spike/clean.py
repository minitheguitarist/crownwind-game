"""Clean the extracted master: background-fringe pixels -> outline, single dark outline around the silhouette.
python3 spike/clean.py in.png out.png"""
import sys, numpy as np, colorsys
from PIL import Image
a=np.array(Image.open(sys.argv[1]).convert('RGBA')).astype(int)
H,W=a.shape[:2]
OUT=np.array([43,29,36,255])
bg=np.array([248,228,210])
op=a[:,:,3]>0
p=np.pad(op,1); edge=op&~(p[:-2,1:-1]&p[2:,1:-1]&p[1:-1,:-2]&p[1:-1,2:])
# 1) fringe: edge pixels that are close to the paper background -> transparent
near_bg=np.abs(a[:,:,:3]-bg).sum(2)<45
a[edge&near_bg]=0
# interior transparent holes (not reachable from outside) are filled from the pixel above
from collections import deque
tr=a[:,:,3]==0; ext=np.zeros_like(tr); q=deque()
for y in range(H):
    for x in (0,W-1):
        if tr[y,x]: ext[y,x]=True; q.append((y,x))
for x in range(W):
    for y in (0,H-1):
        if tr[y,x] and not ext[y,x]: ext[y,x]=True; q.append((y,x))
while q:
    y,x=q.popleft()
    for dy,dx in ((1,0),(-1,0),(0,1),(0,-1)):
        ny,nx=y+dy,x+dx
        if 0<=ny<H and 0<=nx<W and tr[ny,nx] and not ext[ny,nx]: ext[ny,nx]=True; q.append((ny,nx))
for y,x in zip(*np.where(tr&~ext)):
    a[y,x]=a[y-1,x] if a[y-1,x,3] else a[y,x-1]
op=a[:,:,3]>0
# 1b) paper background trapped between the boots and the floor line (rows below the knees)
for y in range(int(H*0.82),H):
    for x in range(W):
        if a[y,x,3] and np.abs(a[y,x,:3]-bg).sum()<70: a[y,x]=0
op=a[:,:,3]>0
# 2) outline: every opaque pixel touching transparency that is not already dark becomes the outline colour
p=np.pad(op,1); edge=op&~(p[:-2,1:-1]&p[2:,1:-1]&p[1:-1,:-2]&p[1:-1,2:])
lum=a[:,:,:3].max(2)
a[edge&(lum>95)]=OUT
# 3) drop lone pixels
op=a[:,:,3]>0; p=np.pad(op,1)
n=sum(np.roll(np.roll(p,dy,0),dx,1) for dy in(-1,0,1) for dx in(-1,0,1))[1:-1,1:-1]-op
a[op&(n<=1)]=0
# pad into a 64x96 frame, feet on y=87 (pivot 32,88), centred on the body
ys,xs=np.where(a[:,:,3]>0); a=a[ys.min():ys.max()+1, xs.min():xs.max()+1]
F=np.zeros((96,64,4),int); h,w=a.shape[:2]
oy=88-h; ox=32-w//2+2
F[oy:oy+h, ox:ox+w]=a
Image.fromarray(F.astype(np.uint8)).save(sys.argv[2]); print('frame offset',ox,oy,'size',w,h)
