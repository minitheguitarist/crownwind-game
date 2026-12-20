"""Prince V3 cleanup rig (pass 2). Usage: python3 build2.py <scratch_dir_with_frames> [outdir]"""
import sys, math, os
S=sys.argv[1]; sys.path.insert(0,S)
OD=sys.argv[2] if len(sys.argv)>2 else 'work/review_frames'
import numpy as np
from PIL import Image
from mask3 import idle_mask, shift
from legs import extract_legs
from seg import classify
W,H=64,96; GROUND=87
OUTLINE=np.array([37,27,41,255],np.uint8)
def load(i): return np.array(Image.open(f'{S}/frames/prince_v3_{i:02d}.png'))
def over(b,t):
    o=b.copy(); m=t[:,:,3]>0; o[m]=t[m]; return o

# ---------- supersampled rigid transform ----------
SS=4
def transform(src, fn_inv, ss=SS):
    """fn_inv(xd,yd)->(xs,ys) in pixel-centre float coords. majority vote of ss*ss samples."""
    off=(np.arange(ss)+0.5)/ss-0.5
    yy,xx=np.mgrid[0:H,0:W]
    votes=[]
    for oy in off:
        for ox in off:
            xs,ys=fn_inv(xx+ox,yy+oy)
            xi=np.floor(xs+0.5).astype(int); yi=np.floor(ys+0.5).astype(int)
            ok=(xi>=0)&(xi<W)&(yi>=0)&(yi<H)
            s=np.zeros((H,W,4),np.uint8)
            s[ok]=src[yi[ok],xi[ok]]
            votes.append(s)
    V=np.stack(votes)            # n,H,W,4
    alpha=(V[...,3]>0)
    cover=alpha.sum(0)
    out=np.zeros((H,W,4),np.uint8)
    keep=cover*2>=len(votes)     # majority coverage
    # pick the most frequent opaque colour per pixel
    keys=(V[...,0].astype(np.int64)<<16)|(V[...,1].astype(np.int64)<<8)|V[...,2]
    for y,x in zip(*np.where(keep)):
        k=keys[:,y,x][alpha[:,y,x]]
        vals,cnt=np.unique(k,return_counts=True)
        kk=vals[cnt.argmax()]
        out[y,x]=[(kk>>16)&255,(kk>>8)&255,kk&255,255]
    return out
def rot_inv(px,py,ang_fn,scale=1.0,tx=0,ty=0):
    """forward: rotate around (px,py) by ang (deg, + = tip of a hanging part swings toward -x/up?) see below; then translate."""
    def f(xd,yd):
        dx=xd-tx-px; dy=yd-ty-py
        a=np.radians(ang_fn(np.hypot(dx,dy)))
        c,s=np.cos(a),np.sin(a)
        sx=( c*dx + s*dy)/scale; sy=(-s*dx + c*dy)/scale
        return px+sx, py+sy
    return f
# convention: for a part hanging below its pivot, ang>0 swings it toward -x (backward for a right-facing hero)

def keep_big(img,minsize=60):
    from collections import deque
    a=img[:,:,3]>0; lab=np.zeros((H,W),int); n=0; o=img.copy()
    for y in range(H):
        for x in range(W):
            if a[y,x] and not lab[y,x]:
                n+=1; q=deque([(x,y)]); lab[y,x]=n; pts=[]
                while q:
                    cx,cy=q.popleft(); pts.append((cx,cy))
                    for dx in(-1,0,1):
                        for dy in(-1,0,1):
                            nx,ny=cx+dx,cy+dy
                            if 0<=nx<W and 0<=ny<H and a[ny,nx] and not lab[ny,nx]: lab[ny,nx]=n; q.append((nx,ny))
                if len(pts)<minsize:
                    for cx,cy in pts: o[cy,cx]=0
    return o
def despeckle(img, minn=2):
    a=img[:,:,3]>0; o=img.copy()
    p=np.pad(a,1)
    n=sum(np.roll(np.roll(p,dy,0),dx,1) for dy in(-1,0,1) for dx in(-1,0,1))[1:-1,1:-1]-a
    o[a&(n<minn)]=0
    return o
def outline(img, col=OUTLINE, protect=None):
    """make every opaque pixel that touches transparency (4-neigh) dark, unless already dark."""
    a=img[:,:,3]>0; p=np.pad(a,1)
    edge=a&~(p[:-2,1:-1]&p[2:,1:-1]&p[1:-1,:-2]&p[1:-1,2:])
    v=img[:,:,:3].max(2)
    m=edge&(v>70)
    if protect is not None: m&=~protect
    o=img.copy(); o[m]=col; return o
def fill_holes(img, maxw=3, rows=None):
    """fill short horizontal transparent runs enclosed by opaque pixels (copy left neighbour)."""
    o=img.copy()
    for y in (rows if rows is not None else range(H)):
        x=0
        while x<W:
            if o[y,x,3]==0 and x>0 and o[y,x-1,3]>0:
                e=x
                while e<W and o[y,e,3]==0: e+=1
                if e<W and e-x<=maxw:
                    for k in range(x,e): o[y,k]=o[y,x-1] if (k-x)<(e-x)/2 else o[y,e]
                x=e
            else: x+=1
    return o

# ---------- parts from the approved idle frame ----------
idle,IM=idle_mask(S)
C0=classify(idle)
SPLIT=62
UPPER=idle.copy(); UPPER[IM]=0; UPPER[SPLIT:]=0
CAPE=idle.copy(); CAPE[~IM]=0
FRONT_ARM=np.zeros((H,W),bool); FRONT_ARM[40:60,45:]=idle[40:60,45:,3]>0
BACK_ARM=np.zeros((H,W),bool)
for y in range(45,62):
    for x in range(24,35):
        if idle[y,x,3] and C0[y,x]!=2: BACK_ARM[y,x]=True
# legs of the idle frame split into thigh/shin per side
LEGS=idle.copy(); LEGS[:SPLIT]=0
for y in range(SPLIT,H):
    LEGS[y,:27 if y<82 else 24]=0
def side_mask(front):
    m=np.zeros((H,W),bool)
    for y in range(SPLIT,H):
        sx=40 if y<79 else 37
        if front: m[y,sx:]=True
        else: m[y,:sx]=True
    return m&(LEGS[:,:,3]>0)
KNEE_Y=74
LEG={}
for side,front in (('back',False),('front',True)):
    m=side_mask(front)
    th=LEGS.copy(); th[~m]=0; th[KNEE_Y+3:]=0
    sh=LEGS.copy(); sh[~m]=0; sh[:KNEE_Y-2]=0
    hip=(45,63) if front else (34,63)
    knee=(44,KNEE_Y) if front else (33,KNEE_Y)
    LEG[side]=dict(th=th,sh=sh,hip=hip,knee=knee)

def leg_pose(side, thigh_deg, shin_deg):
    """thigh_deg: + = knee forward (toward +x). shin_deg: knee bend, + = foot swings back."""
    L=LEG[side]; hx,hy=L['hip']; kx,ky=L['knee']
    a=-thigh_deg  # our rot convention: + swings toward -x
    th=transform(L['th'], rot_inv(hx,hy,lambda r:a))
    # new knee position
    ra=math.radians(a); dx,dy=kx-hx,ky-hy
    nkx=hx+math.cos(ra)*dx-math.sin(ra)*dy; nky=hy+math.sin(ra)*dx+math.cos(ra)*dy
    b=a+shin_deg
    sh=transform(L['sh'], rot_inv(kx,ky,lambda r:b,tx=nkx-kx,ty=nky-ky))
    return over(th,sh)
def legs_rig(back=(0,0), front=(0,0), back_dx=0, parts=False):
    b=shift(leg_pose('back',*back),back_dx,0); f=leg_pose('front',*front)
    return (over(b,f),b,f) if parts else over(b,f)

def legs_from_atlas(i):
    a=load(i)
    best=None
    for dx in range(-4,5):
        for dy in range(-5,5):
            s=shift(idle,dx,dy)
            eq=((a[0:30,:,3]>0)&(a[0:30,:,:3]==s[0:30,:,:3]).all(2)).sum()
            if best is None or eq>best[0]: best=(eq,dx,dy)
    _,dx,dy=best
    L=extract_legs(a,S,ytop=60)
    L[60:63,:29]=0
    v=L[:,:,:3].max(2); L[v>=242]=0
    # drop cape-lining crumbs: light warm pixels high on the back side
    r,g,b_=[L[:,:,k].astype(int) for k in range(3)]
    lining=(L[:,:,3]>0)&(r>=205)&(g>=130)&(b_<=140)
    yy,xx=np.mgrid[0:H,0:W]
    L[lining&(xx<32)&(yy<82)]=0
    L=keep_big(L,60)
    return shift(L,-dx,-dy)

def cape_bend(theta, wave=0.0, phase=0.0, piv=(26,34), R=55.0, expo=1.2, scale=1.0):
    def ang(r):
        t=np.minimum(r/R,1.3)
        return theta*(t**expo) + wave*np.sin(phase-3.5*t)*t
    best=None
    for sc in np.arange(scale,0.35,-0.03):
        c=transform(CAPE, rot_inv(piv[0],piv[1],ang,scale=sc))
        xs=np.where(c[:,:,3].any(0))[0]; ys=np.where(c[:,:,3].any(1))[0]
        if len(xs)==0: break
        best=c
        if xs.min()>=1 and ys.min()>=1: break
    c=despeckle(best,2)
    return c

def pose(legs, sink=0, head_dx=0, chest_dx=0, upper_dy=0, arm=(0,0), back_arm=(0,0), cape=None,
         ground=GROUND, air=0, planted=None, gy=None):
    up=UPPER.copy()
    fa=up.copy(); fa[~FRONT_ARM]=0; up[FRONT_ARM]=0
    ba=up.copy(); ba[~BACK_ARM]=0
    if back_arm!=(0,0): up[BACK_ARM]=0
    udy=upper_dy+sink
    waist=up.copy(); waist[:45]=0
    chest=up.copy(); chest[:26]=0; chest[45:]=0
    head=up.copy(); head[26:]=0
    body=np.zeros_like(up)
    body=over(body,shift(waist,0,udy)); body=over(body,shift(chest,chest_dx,udy)); body=over(body,shift(head,head_dx,udy))
    L=shift(legs,0,upper_dy)
    fig=np.zeros_like(up)
    capel=None
    if cape is not None:
        capel=shift(cape,chest_dx,udy)
        fig=over(fig,capel)
    fig=over(fig,L)
    if back_arm!=(0,0): fig=over(fig,shift(ba,chest_dx+back_arm[0],udy+back_arm[1]))
    fig=over(fig,body)
    fig=over(fig,shift(fa,chest_dx+arm[0],udy+arm[1]))
    # seams: close 1-3px gaps (shoulder/cape root, hip, vacated arm strip)
    fig=fill_holes(fig,3,rows=range(28,70))
    fig=despeckle(fig,2)
    if gy is None:
        ref=planted if planted is not None else L
        lb=np.where(ref[:,:,3]>0)[0].max()+upper_dy
        gy=ground-lb-air
    return shift(fig,0,gy)

if __name__=='__main__':
    frames={}
    air=[0,0,0,2, 0,0,0,2]
    arm=[(2,0),(1,0),(-1,0),(-2,-1),(-2,0),(-1,0),(1,0),(2,-1)]
    # run cycle from the clean idle legs: (thigh, shin) per frame for one leg; other leg is +4 frames
    CYC=[(30,10),(12,34),(-14,22),(-34,26),(-28,72),(2,96),(34,82),(44,32)]
    def low(img): return np.where(img[:,:,3]>0)[0].max()
    TARGET={0:86,1:84,2:86}          # planted-foot low per phase -> hip height (bob)
    def tuned(side,th,sh,target):
        best=None
        for d in range(-24,25,2):
            L=leg_pose(side,th,sh+d); e=abs(low(L)-target)+abs(d)*0.05
            if best is None or e<best[0]: best=(e,L)
        return best[1]
    def lifted(side,th,sh,limit):
        for d in range(0,60,4):
            L=leg_pose(side,th,sh+d)
            if low(L)<=limit: return L
        return L
    run=[]
    for k in range(8):
        pf=k in (0,1,2); pb=k in (4,5,6)
        ph=k%4
        if pf:
            f=tuned('front',*CYC[k],TARGET[ph]); b=lifted('back',*CYC[(k+4)%8],low(f)-2); planted=f
        elif pb:
            b=tuned('back',*CYC[(k+4)%8],TARGET[ph]); f=lifted('front',*CYC[k],low(b)-2); planted=b
        else:
            f=leg_pose('front',*CYC[k]); b=leg_pose('back',*CYC[(k+4)%8]); planted=None
        b=shift(b,7,0)
        run.append((over(b,f),planted))
    gys={}
    for k,(legs,pl) in enumerate(run):
        if pl is not None: gys[k]=GROUND-np.where(pl[:,:,3]>0)[0].max()
    for k in (3,7): gys[k]=min(gys[k-1],gys[(k+1)%8])-2
    for k,(legs,pl) in enumerate(run):
        ph=2*math.pi*k/4
        cp=cape_bend(34+9*math.sin(ph-1.3), wave=9, phase=ph, scale=0.92)
        frames[f'run_{k}']=pose(legs,head_dx=1,chest_dx=1,arm=arm[k],back_arm=(-arm[k][0]//2 if arm[k][0] else 0,0),
                               cape=cp,gy=gys[k])
    # jump
    frames['jump_0']=pose(legs_rig(back=(40,72),front=(44,80)),head_dx=1,chest_dx=1,arm=(1,1),back_arm=(-1,1),
                          cape=cape_bend(-6,wave=2))
    frames['jump_1']=pose(legs_rig(back=(-32,6),front=(48,62),back_dx=4),head_dx=1,chest_dx=1,arm=(1,-3),back_arm=(-1,0),
                          cape=cape_bend(-14,wave=3,phase=1,scale=1.0),air=1)
    frames['jump_2']=pose(legs_rig(back=(-12,40),front=(42,58)),head_dx=1,arm=(1,-4),cape=cape_bend(12,wave=6,phase=2,scale=0.95),air=3)
    frames['jump_3']=pose(legs_rig(back=(28,75),front=(62,90)),arm=(2,-4),back_arm=(0,-2),
                          cape=cape_bend(80,wave=8,phase=3,expo=0.8,scale=0.75),air=4)
    for k in range(4):
        fl=2*math.sin(k*math.pi/2)
        cp=cape_bend(150+10*math.sin(k*math.pi/2), wave=14, phase=k*math.pi/2, expo=0.6, scale=0.56)
        frames[f'fall_{k}']=pose(legs_rig(back=(-14+fl,34),front=(24-fl,20),back_dx=3),head_dx=-1,arm=(1,-3+(k%2)),back_arm=(0,-2),
                                 cape=cp,air=3)
    os.makedirs(OD,exist_ok=True)
    for n,f in frames.items(): Image.fromarray(f).save(f'{OD}/{n}.png')
    print('ok',len(frames))
