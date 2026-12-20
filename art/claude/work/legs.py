import numpy as np
from PIL import Image
from collections import deque
from seg import classify
W,H=64,96
def leg_colors(S):
    a=np.array(Image.open(f'{S}/frames/prince_v3_00.png'))
    s=set()
    for y in range(62,H):
        for x in range(36,W):
            if a[y,x,3]: s.add(tuple(a[y,x,:3]))
    return s
def extract_legs(a,S,ytop=60):
    LS=leg_colors(S); c=classify(a)
    m=np.zeros((H,W),bool); q=deque()
    for y in range(ytop,H):
        for x in range(W):
            if a[y,x,3]==0: continue
            if (c[y,x]==2 and y<80) or (y>=84 and tuple(a[y,x,:3]) in LS and x>=18):
                m[y,x]=True; q.append((x,y))
    while q:
        x,y=q.popleft()
        for dx,dy in ((1,0),(-1,0),(0,1),(0,-1)):
            nx,ny=x+dx,y+dy
            if 0<=nx<W and ytop<=ny<H and not m[ny,nx] and a[ny,nx,3] and tuple(a[ny,nx,:3]) in LS and c[ny,nx]!=4:
                m[ny,nx]=True; q.append((nx,ny))
    # close tiny holes inside legs
    m2=m.copy()
    for y in range(ytop,H):
        for x in range(1,W-1):
            if not m[y,x] and a[y,x,3] and m[y,x-1] and m[y,x+1]: m2[y,x]=True
    out=a.copy(); out[~m2]=0
    return out
