import sys, math, json, os
S=sys.argv[1]; sys.path.insert(0,S)
import numpy as np
from PIL import Image
from mask3 import idle_mask, shift, cut
from legs import extract_legs
from seg import classify
W,H=64,96; GROUND=87
def load(i): return np.array(Image.open(f'{S}/frames/prince_v3_{i:02d}.png'))
def over(b,t):
    o=b.copy(); m=t[:,:,3]>0; o[m]=t[m]; return o
def components(mask):
    lab=np.zeros(mask.shape,int); n=0; sizes={}
    for y in range(H):
        for x in range(W):
            if mask[y,x] and not lab[y,x]:
                n+=1; st=[(x,y)]; lab[y,x]=n; s=0
                while st:
                    cx,cy=st.pop(); s+=1
                    for dx in(-1,0,1):
                        for dy in(-1,0,1):
                            nx,ny=cx+dx,cy+dy
                            if 0<=nx<W and 0<=ny<H and mask[ny,nx] and not lab[ny,nx]: lab[ny,nx]=n; st.append((nx,ny))
                sizes[n]=s
    return lab,sizes
def clean(img,minsize=30):
    lab,sz=components(img[:,:,3]>0); o=img.copy()
    for k,s in sz.items():
        if s<minsize: o[lab==k]=0
    return o
idle,IM=idle_mask(S)
SPLIT=62
UPPER=idle.copy(); UPPER[IM]=0; UPPER[SPLIT:]=0
CAPE=idle.copy(); CAPE[~IM]=0
# front forearm/gauntlet block (right side, beside torso)
c0=classify(idle)
ARM=np.zeros((H,W),bool)
for y in range(40,60):
    for x in range(45,W):
        if idle[y,x,3]: ARM[y,x]=True
def head_shift(a):
    best=None
    for dx in range(-4,5):
        for dy in range(-5,5):
            s=shift(idle,dx,dy)
            eq=((a[0:30,:,3]>0)&(a[0:30,:,:3]==s[0:30,:,:3]).all(2)).sum()
            if best is None or eq>best[0]: best=(eq,dx,dy)
    return best[1],best[2]
def cape_bend(theta, wave=0.0, phase=0.0, piv=(26,34), R=55.0, expo=1.2, scale=1.0):
    out=np.zeros_like(CAPE); px,py=piv
    for y in range(H):
        for x in range(W):
            dx,dy=x-px,y-py; r=math.hypot(dx,dy)
            if r<0.5: continue
            t=min(r/R,1.3)
            ang=math.radians(theta*(t**expo) + wave*math.sin(phase-3.5*t)*t)
            c,s=math.cos(ang),math.sin(ang)
            sx=( c*dx + s*dy)/scale; sy=(-s*dx + c*dy)/scale
            sx=int(round(px+sx)); sy=int(round(py+sy))
            if 0<=sx<W and 0<=sy<H and CAPE[sy,sx,3]: out[y,x]=CAPE[sy,sx]
    return out
def legs_from(i, squash=0):
    a=load(i); dx,dy=head_shift(a)
    L=extract_legs(a,S,ytop=60)
    L[60:63,:29]=0          # drop hem/seam pixels on the back side
    v=L[:,:,:3].max(2)
    L[(v>=242)]=0
    L=clean(L,60)
    L=shift(L,-dx,-dy)
    if squash:
        k0=70; rows=[r for r in range(H) if not(k0<=r<k0+squash)]
        n=np.zeros_like(L)
        for j,r in enumerate(reversed(rows)): n[H-1-j]=L[r]
        L=n
    return L
def pose(legs, sink=0, head_dx=0, chest_dx=0, upper_dy=0, arm=(0,0), cape=None, cape_dxy=(0,0), legs_dy=0, ground=None, air=0):
    up=UPPER.copy()
    armimg=up.copy(); armimg[~ARM]=0; up[ARM]=0
    parts=np.zeros_like(up)
    waist=up.copy(); waist[:45]=0
    chest=up.copy(); chest[:26]=0; chest[45:]=0
    head=up.copy(); head[26:]=0
    upper_dy_=upper_dy
    upper_dy=upper_dy+sink
    parts=over(parts,shift(waist,0,upper_dy))
    parts=over(parts,shift(chest,chest_dx,upper_dy))
    parts=over(parts,shift(head,head_dx,upper_dy))
    L=shift(legs,0,legs_dy+upper_dy_)
    # fill hip seam if upper moved up relative to legs
    fig=np.zeros_like(up)
    if cape is not None: fig=over(fig,shift(cape,chest_dx+cape_dxy[0],upper_dy+cape_dxy[1]))
    fig=over(fig,L)
    fig=over(fig,parts)
    fig=over(fig,shift(armimg,chest_dx+arm[0],upper_dy+arm[1]))
    # place on ground
    ys=np.where(fig[:,:,3]>0)[0]
    if ground is not None:
        lb=np.where(L[:,:,3]>0)[0].max()
        gy=ground-lb-air
        fig=shift(fig,0,gy)
    return fig
frames={}
air=[0,0,0,2, 0,0,0,2]
arm=[(2,0),(1,0),(-1,0),(-2,-1),(-2,0),(-1,0),(1,0),(2,-1)]
for k,i in enumerate(range(4,12)):
    ph=2*math.pi*k/4
    cp=cape_bend(34+9*math.sin(ph-1.3), wave=9, phase=ph, scale=0.92)
    frames[f'run_{k}']=pose(legs_from(i),sink=[0,1,0,0][k%4],head_dx=1,chest_dx=1,arm=arm[k],cape=cp,ground=GROUND,air=air[k])
frames['jump_0']=pose(legs_from(0,squash=4),head_dx=1,chest_dx=1,arm=(1,1),cape=cape_bend(-6,wave=2),ground=GROUND)
frames['jump_1']=pose(legs_from(8),head_dx=1,chest_dx=1,arm=(1,-3),cape=cape_bend(-14,wave=3,phase=1,scale=1.04),ground=GROUND,air=1)
frames['jump_2']=pose(legs_from(7),head_dx=1,chest_dx=0,arm=(1,-4),cape=cape_bend(12,wave=6,phase=2,scale=0.95),ground=GROUND,air=3)
frames['jump_3']=pose(legs_from(11),head_dx=0,chest_dx=0,arm=(2,-4),cape=cape_bend(80,wave=8,phase=3,expo=0.8,scale=0.75),ground=GROUND,air=4)
for k in range(4):
    cp=cape_bend(150+10*math.sin(k*math.pi/2), wave=14, phase=k*math.pi/2, expo=0.6, scale=0.5+0.04*math.cos(k*math.pi/2))
    frames[f'fall_{k}']=pose(legs_from([13,13,15,15][k]),head_dx=-1,chest_dx=0,arm=(2,-6+(k%2)),cape=cp,ground=GROUND,air=3)
od='work/review_frames'; os.makedirs(od,exist_ok=True)
pass
for n,f in frames.items(): Image.fromarray(f).save(f'{od}/{n}.png')
print('ok',len(frames))
