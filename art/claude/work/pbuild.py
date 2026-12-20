"""Princess V4 cleanup pass. Usage: python3 pbuild.py <scratch_with_frames> <outdir>"""
import sys, math, os
S=sys.argv[1]; OD=sys.argv[2]
import numpy as np
from PIL import Image
W,H=64,96
OUT=np.array([45,29,33,255],np.uint8)
def load(i): return np.array(Image.open(f'{S}/frames/princess_v4_{i:02d}.png'))
def over(b,t):
    o=b.copy(); m=t[:,:,3]>0; o[m]=t[m]; return o
def shift(arr,dx,dy):
    o=np.zeros_like(arr)
    ys=slice(max(0,dy),min(H,H+dy)); yd=slice(max(0,-dy),min(H,H-dy))
    xs=slice(max(0,dx),min(W,W+dx)); xd=slice(max(0,-dx),min(W,W-dx))
    o[ys,xs]=arr[yd,xd]; return o

def back_line(y):
    if y<20: return -1
    if y<56: return 34
    if y<=82: return int(round(30-(y-56)*(9/26)))
    return 21
import colorsys
def arm_mask(img, box=(20,32,50,60), grow=2):
    """sleeve+hand: cream pixels (low sat, bright) in the arm box, connected, then dilated to take in hand/contour."""
    x0,y0,x1,y1=box
    m=np.zeros((H,W),bool)
    for y in range(y0,y1):
        for x in range(x0,x1):
            if img[y,x,3]:
                h,s_,v=colorsys.rgb_to_hsv(*(img[y,x,:3]/255))
                if s_<0.30 and v>0.80: m[y,x]=True
    for _ in range(grow):
        p=np.pad(m,1); m=m|p[:-2,1:-1]|p[2:,1:-1]|p[1:-1,:-2]|p[1:-1,2:]
        m&=img[:,:,3]>0
    # hand: warm skin-ish pixels touching the sleeve bottom
    for y in range(y0,y1):
        for x in range(x0,x1):
            if img[y,x,3] and not m[y,x]:
                h,s_,v=colorsys.rgb_to_hsv(*(img[y,x,:3]/255)); h*=360
                if (h<=40 or h>=340) and 0.2<=s_<=0.55 and v>0.65 and m[max(0,y-2):y+3,max(0,x-2):x+3].any(): m[y,x]=True
    return m
def trail_wave(img, amp, phase, k=0.16, tipgain=1.6, ramp=4, y0=20, protect=None):
    if protect is None: protect=arm_mask(img)
    """horizontal travelling wave on everything behind the back line (hair, ribbons)."""
    o=img.copy()
    for y in range(y0,H):
        B=back_line(y)
        if B<0: continue
        t=min(1.0,(y-y0)/18.0)
        for x in range(0,B):
            # tips (far from the body) move more
            far=min(1.0,(B-x)/ramp)
            gain=1.0+(tipgain-1.0)*min(1.0,(B-x)/20.0)
            d=amp*t*gain*math.sin(phase - k*(y-y0) - 0.08*(B-x))*far*min(1.0,x/5.0)
            if protect[y,x]: continue          # arm stays put (it is in front of the hair)
            sx=int(round(x-d))
            if 0<=sx<W and protect[y,sx]: continue   # never smear arm pixels into the hair
            o[y,x]=img[y,sx] if 0<=sx<W else 0
        if o[y,0,3]>0 and img[y,0,3]==0: o[y,0]=0
    return o
def body_bob(img, dy, seam=76):
    """move everything above `seam` by dy (feet/hem stay planted). 1px row dropped/duplicated at the seam."""
    if dy==0: return img.copy()
    top=img.copy(); top[seam:]=0
    bot=img.copy(); bot[:seam]=0
    o=over(bot, shift(top,0,dy))
    if dy<0:  # moved up: duplicate seam-1 row into the gap
        for y in range(seam+dy,seam):
            m=(o[y,:,3]==0)&(img[seam-1,:,3]>0); o[y][m]=img[seam-1][m]
    return o
def skirt_sway(img, s, y0=60, y1=82):
    o=img.copy()
    for y in range(y0,y1+1):
        d=int(round(s*(y-y0)/(y1-y0)))
        if d==0: continue
        row=img[y].copy(); nr=np.zeros_like(row)
        if d>0: nr[d:]=row[:-d]
        else: nr[:d]=row[-d:]
        # keep ribbons behind the skirt fixed: only sway pixels right of the back line
        B=back_line(y)
        nr[:B]=img[y,:B]
        o[y]=nr
        # fill gaps at the skirt back edge
        for x in range(B,W-1):
            if o[y,x,3]==0 and img[y,x,3]>0 and o[y,x+1,3]>0: o[y,x]=o[y,x+1]
    return o
def fill_slits(img, xmin=20, maxw=2, rows=range(30,60), col=OUT):
    o=img.copy()
    for y in rows:
        for x in range(xmin,W-1):
            if o[y,x,3]==0:
                l=o[y,max(0,x-maxw):x,3].any(); r=o[y,x+1:x+1+maxw,3].any()
                u=o[max(0,y-2):y,x,3].any(); d=o[y+1:y+3,x,3].any()
                if l and r and (u or d): o[y,x]=col
    return o

# ---------- feet from frame 10 ----------
base=load(10)
FEET_TOP=83
def foot_blob(x0,x1,minsize=8):
    f=np.zeros_like(base); f[FEET_TOP:,x0:x1+1]=base[FEET_TOP:,x0:x1+1]
    a=f[:,:,3]>0; seen=np.zeros_like(a)
    for y,x in zip(*np.where(a)):
        if seen[y,x]: continue
        st=[(y,x)]; seen[y,x]=True; comp=[]
        while st:
            cy,cx=st.pop(); comp.append((cy,cx))
            for dy in(-1,0,1):
                for dx in(-1,0,1):
                    ny,nx=cy+dy,cx+dx
                    if 0<=ny<H and 0<=nx<W and a[ny,nx] and not seen[ny,nx]: seen[ny,nx]=True; st.append((ny,nx))
        if len(comp)<minsize:
            for cy,cx in comp: f[cy,cx]=0
    return f
FOOT_B=foot_blob(20,33)   # back/far foot
FOOT_A=shift(foot_blob(38,56),0,1)   # front/near foot (dropped 1px so its sole sits on y87 like the back foot)
CA,CB=47,27               # their centres in frame 10
LOWER_NOFEET=base.copy(); LOWER_NOFEET[FEET_TOP:,18:]=0
# hem bottom line (row 82) stays; ribbons tips at x<18 stay

def walk_frame(k, src_arms):
    # foot offsets (planted foot moves back steadily; swing foot lifts & comes forward)
    OFF=[(+5,0),(+1,0),(-3,0),(-6,-1),(-1,-2),(+3,-1)]
    oa,la=OFF[k]; ob,lb=OFF[(k+3)%6]
    centre=37
    a=load(src_arms)
    fig=LOWER_NOFEET.copy()
    fig[:72]=a[:72]            # upper body + arm exactly as drawn in that phase (no stitching)
    feet=np.zeros_like(fig)
    feet=over(feet, shift(FOOT_B, centre+ob-CB-3, lb))
    feet=over(feet, shift(FOOT_A, centre+oa-CA+3, la))
    # feet sit under the hem: draw feet first, then figure (hem covers lifted feet)
    fig=over(feet, fig)
    fig=skirt_sway(fig, [1,0,-1,-1,0,1][k])
    fig=body_bob(fig, [1,-1,0,1,-1,0][k])
    fig=trail_wave(fig, 1.6, 2*math.pi*k/6)
    return fig

frames={}
for k,src in enumerate(range(10,16)):
    frames[f'walk_{k}']=walk_frame(k,src)
for k,i in enumerate(range(4,10)):
    frames[f'wind_{k}']=trail_wave(load(i), 1.6, 2*math.pi*k/6, k=0.18, tipgain=1.6)
for k,i in enumerate(range(16,20)):
    frames[f'reaction_{k}']=fill_slits(load(i))
os.makedirs(OD,exist_ok=True)
for n,f in frames.items(): Image.fromarray(f).save(f'{OD}/{n}.png')
print('ok',len(frames))
