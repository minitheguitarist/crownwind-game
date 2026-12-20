"""Spike: layered prince built from the clean master. Nothing is rotated or warped:
boots are rigid pieces, trousers are drawn fresh each frame, upper body moves as one block,
the cape lining behind the legs is painted on purpose. python3 spike/rig.py <outdir>"""
import sys, os, math, numpy as np
from PIL import Image
OD=sys.argv[1]; os.makedirs(OD,exist_ok=True)
M=np.array(Image.open('spike/prince_master.png')).astype(int)
H,W=96,64
OUT=np.array([43,29,36,255])
def over(b,t):
    o=b.copy(); m=t[:,:,3]>0; o[m]=t[m]; return o
def shift(a,dx,dy):
    o=np.zeros_like(a)
    ys=slice(max(0,dy),min(H,H+dy)); yd=slice(max(0,-dy),min(H,H-dy))
    xs=slice(max(0,dx),min(W,W+dx)); xd=slice(max(0,-dx),min(W,W-dx))
    o[ys,xs]=a[yd,xd]; return o
def region(mask):
    o=np.zeros_like(M); o[mask]=M[mask]; o[~(M[:,:,3]>0)]=0; return o
yy,xx=np.mgrid[0:H,0:W]
# ---------------- part masks (from the class map) ----------------
back_boot_m =(yy>=70)&(((yy<79)&(xx>=33)&(xx<=40))|((yy>=79)&(xx>=30)&(xx<=40)))
front_boot_m=(yy>=69)&(xx>=41)
back_thigh_m=(yy>=63)&(yy<=69)&(xx>=35)&(xx<=42)
front_thigh_m=(yy>=63)&(yy<=68)&(xx>=45)&(xx<=55)
FRONT_BOOT=region(front_boot_m)
# lining colours (sampled where only cape lining exists) are not part of the back boot unless the front boot uses them too
LINING={tuple(M[y,x,:3]) for y in range(60,80) for x in range(20,29) if M[y,x,3]}
BOOTC={tuple(FRONT_BOOT[y,x,:3]) for y in range(H) for x in range(W) if FRONT_BOOT[y,x,3]}
bb=back_boot_m.copy()
for y,x in zip(*np.where(back_boot_m)):
    c=tuple(M[y,x,:3])
    if c in LINING and c not in BOOTC: bb[y,x]=False
back_boot_m=bb
BACK_BOOT=region(back_boot_m)
legs_m=back_boot_m|front_boot_m|back_thigh_m|front_thigh_m
BODY=M.copy(); BODY[legs_m]=0
# trouser palette sampled from the master thigh area
th=M[back_thigh_m|front_thigh_m]; th=th[th[:,3]>0]
blues=sorted({tuple(p[:3]) for p in th if p[2]>p[0]+15}, key=lambda c:sum(c))
P_DARK=np.array(list(blues[0])+[255]); P_MID=np.array(list(blues[len(blues)//2])+[255]); P_LIT=np.array(list(blues[-1])+[255])
# ---------------- hidden part: cape lining continues behind the legs ----------------
for y in range(63,84):
    src=None
    for x in range(32,26,-1):
        if BODY[y,x,3] and BODY[y,x,:3].max()>90: src=BODY[y,x]; break
    if src is None: continue
    for x in range(33,41):
        if BODY[y,x,3]==0: BODY[y,x]=src
    # darker fold every 3 px so it reads as cloth, not a flat block
    # the patch sits in shadow behind the legs: one step darker than the visible lining
    for x in range(33,41):
        if BODY[y,x,3] and (BODY[y,x]==src).all(): BODY[y,x,:3]=(src[:3]*0.82).astype(int)
for x in range(32,41):            # bottom hem of that patch
    if BODY[84,x,3]==0 and BODY[83,x,3]: BODY[84,x]=OUT
# ---------------- split upper parts ----------------
HEAD=BODY.copy(); HEAD[28:]=0
CAPE=BODY.copy(); CAPE[:30]=0; CAPE[(yy<63)&(xx>=30)]=0; CAPE[(yy>=63)&(xx>=41)]=0   # cape + the lining patch behind the legs
FARM=BODY.copy(); FARM[~((yy>=46)&(yy<=62)&(xx>=53))]=0
TORSO=BODY.copy(); TORSO[:28]=0; TORSO[CAPE[:,:,3]>0]=0; TORSO[FARM[:,:,3]>0]=0; TORSO[63:]=0
# under the front gauntlet: extend the torso edge so a 1px swing never opens a hole
for y in range(46,63):
    xs=np.where(TORSO[y,:,3]>0)[0]
    if len(xs) and xs.max()<55:
        e=xs.max()
        if TORSO[y,e,:3].max()<70: e-=1
        for x in range(e+1,min(e+3,64)): TORSO[x if False else y,x]=TORSO[y,e]
def boot_top(boot):
    ys,xs=np.where(boot[:,:,3]>0); y=ys.min(); return y, xs[ys==y].mean()
def draw_thigh(img, hip, top, width=6):
    """trouser leg from hip (x,y) down to the boot top (x,y): mid fill, shaded back edge, lit front edge, outline."""
    (hx,hy),(tx,ty)=hip,top
    for y in range(hy, ty+1):
        t=(y-hy)/max(1,ty-hy); cx=hx+(tx-hx)*t
        x0=int(round(cx-width/2)); x1=x0+width-1
        for x in range(x0,x1+1):
            if 0<=x<W:
                c=P_MID
                if x==x0+1: c=P_DARK
                if x==x1-1: c=P_LIT
                if x in (x0,x1): c=OUT
                img[y,x]=c
    return img
HIP_B=(38,61); HIP_F=(50,61)
def compose(legA, legB, bob=0, head_dy=0, arm_dx=0, cape_sway=0.0):
    """legA = front leg (dx, lift), legB = back leg (dx, lift)."""
    fr=np.zeros((H,W,4),int)
    # cape (behind everything), lower part sways
    cape=np.zeros_like(CAPE)
    for y in range(H):
        d=int(round(cape_sway*max(0,(y-52))/32)) if y>=52 else 0
        cape[y]=np.roll(CAPE[y],d,axis=0)
        if d>0: cape[y,:d]=0
        if d<0: cape[y,d:]=0
    fr=over(fr,shift(cape,0,bob))
    # legs: back leg first
    for (dx,lift),boot,hip in (((legB[0],legB[1]),BACK_BOOT,HIP_B),((legA[0],legA[1]),FRONT_BOOT,HIP_F)):
        b=shift(boot,dx,-lift)
        ty,tx=boot_top(b)
        layer=np.zeros_like(fr)
        layer=draw_thigh(layer,(hip[0],hip[1]+bob),(int(round(tx)),ty+1))
        layer=over(layer,b)
        fr=over(fr,layer)
    fr=over(fr,shift(TORSO,0,bob))
    fr=over(fr,shift(HEAD,0,bob+head_dy))
    fr=over(fr,shift(FARM,arm_dx,bob))
    fr[88:]=0          # nothing hangs below the ground line (pivot y88)
    return fr
frames={}
# idle: 4 frames, breathing (body 1px), head a frame late, cape hem drifts
IDLE=[dict(bob=0,head_dy=0,cape=0.0),dict(bob=1,head_dy=-1,cape=0.6),dict(bob=1,head_dy=0,cape=1.0),dict(bob=0,head_dy=1,cape=0.4)]
for k,p in enumerate(IDLE):
    frames[f'idle_{k}']=compose((0,0),(0,0),bob=p['bob'],head_dy=p['head_dy'],cape_sway=p['cape'])
# walk: 6 frames. planted foot travels back ~3.3 px/frame; swing foot lifts and comes forward
A=[(6,0),(2,0),(-2,0),(-6,0),(-1,3),(4,2)]
B=[A[(k+3)%6] for k in range(6)]
BOB=[1,0,-1,1,0,-1]                    # contact low, passing high
HLAG=[int(round(0.5*(BOB[k-1]-BOB[k]))) for k in range(6)]   # k-1 wraps to the last frame
ARM=[-1,0,1,1,0,-1]                     # front arm swings against the front leg
for k in range(6):
    frames[f'walk_{k}']=compose(A[k],B[k],bob=BOB[k],head_dy=HLAG[k],arm_dx=ARM[k],cape_sway=-1.5*math.sin(2*math.pi*k/6+0.8))
for n,f in frames.items(): Image.fromarray(f.astype(np.uint8)).save(f'{OD}/{n}.png')
print('ok',len(frames))
