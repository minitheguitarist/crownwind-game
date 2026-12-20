import numpy as np
from PIL import Image
W,H=64,96
def cut(y):
    if y<40: return 0
    if y<48: return 24
    if y<61: return 26
    if y<68: return 32
    return 28
def idle_mask(S):
    a=np.array(Image.open(f'{S}/frames/prince_v3_00.png'))
    m=np.zeros((H,W),bool)
    for y in range(H):
        for x in range(cut(y)):
            if a[y,x,3]: m[y,x]=True
    return a,m
def shift(arr,dx,dy):
    o=np.zeros_like(arr)
    ys=slice(max(0,dy),min(H,H+dy)); yd=slice(max(0,-dy),min(H,H-dy))
    xs=slice(max(0,dx),min(W,W+dx)); xd=slice(max(0,-dx),min(W,W-dx))
    o[ys,xs]=arr[yd,xd]; return o
def split_frame(a,S):
    ia,im=idle_mask(S)
    best=None
    for dx in range(-4,5):
        for dy in range(-4,5):
            sm=shift(im,dx,dy); sa=shift(ia,dx,dy)
            eq=(sm & (a[:,:,3]>0) & (a[:,:,:3]==sa[:,:,:3]).all(2)).sum()
            if best is None or eq>best[0]: best=(eq,dx,dy)
    _,dx,dy=best
    sm=shift(im,dx,dy); sa=shift(ia,dx,dy)
    capem= sm & (a[:,:,:3]==sa[:,:,:3]).all(2) & (a[:,:,3]>0)
    # also treat shifted-mask pixels whose 3x3 neighbourhood is mostly cape as cape (outline drift)
    body=a.copy(); body[capem]=0
    cape=sa.copy(); cape[~sm]=0
    return body,cape,(dx,dy),best[0]/max(1,sm.sum())
