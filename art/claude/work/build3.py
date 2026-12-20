"""Prince V3 pass 3: articulated upper body (torso tilt, head follow + counter-tilt, shoulder-pivot arms).
Usage: python3 build3.py <scratch_with_frames> <outdir>"""
import sys, math, os
S=sys.argv[1]; OD=sys.argv[2]
_src=open(os.path.join(S,'build2.py')).read().split("if __name__=='__main__':")[0]
sys.argv=[sys.argv[0],S,OD]; exec(_src)

def fwd(px,py,ang,x,y):
    """forward rotation used by rot_inv: + angle tips an upright part forward (+x)."""
    a=math.radians(ang); c,s=math.cos(a),math.sin(a); dx,dy=x-px,y-py
    return px+c*dx-s*dy, py+s*dx+c*dy
# cape continues under the back gauntlet: extend each row's cape texture rightwards under it
def _inpaint_cape():
    c=CAPE.copy(); added=np.zeros((H,W),bool)
    for y in range(44,59):
        xs=np.where(c[y,:,3]>0)[0]
        if not len(xs): continue
        right=xs.max()
        under=np.where(BACK_ARM[y])[0]
        if not len(under): continue
        from collections import Counter
        cols=Counter(tuple(c[y,x]) for x in xs if c[y,x,:3].max()>80)
        if not cols: continue
        fillc=np.array(cols.most_common(1)[0][0],np.uint8)
        for x in range(right+1, under.max()+1): c[y,x]=fillc; added[y,x]=True
    # contour on the open edges of the patch
    a=c[:,:,3]>0; p_=np.pad(a,1)
    edge=added&~(p_[:-2,1:-1]&p_[2:,1:-1]&p_[1:-1,:-2]&p_[1:-1,2:])
    c[edge]=OUTLINE
    return c
CAPE=_inpaint_cape()
HIP=(39,60); NECK=(39,26); SH_F=(47,38); SH_B=(31,40)
HEADP=UPPER.copy(); HEADP[26:]=0
TORSO=UPPER.copy(); TORSO[:26]=0; TORSO[FRONT_ARM]=0; TORSO[BACK_ARM]=0
FARM=UPPER.copy(); FARM[~FRONT_ARM]=0
ELBOW=(48,48)
F_UP=FARM.copy(); F_UP[50:]=0          # upper arm (+ elbow overlap)
F_LO=FARM.copy(); F_LO[:46]=0          # forearm + gauntlet
BARM=UPPER.copy(); BARM[~BACK_ARM]=0
def rigid(img, piv, ang, tx=0, ty=0):
    if abs(ang)<0.01 and tx==0 and ty==0: return img.copy()
    if abs(ang)<0.01: return shift(img,int(round(tx)),int(round(ty)))
    return transform(img, rot_inv(piv[0],piv[1],lambda r:ang,tx=tx,ty=ty))
def upper_rig(torso=0.0, head=0.0, head_off=(0,0), farm=0.0, barm=0.0, cape=None, elbow=None):
    """returns (cape_layer, back_arm, torso, head, front_arm) already posed, hip fixed at HIP."""
    T=rigid(TORSO,HIP,torso)
    nx,ny=fwd(*HIP,torso,*NECK)
    H_=shift(HEADP,int(round(nx-NECK[0]))+head_off[0],int(round(ny-NECK[1]))+head_off[1])   # translation only: no face re-rasterising
    fx,fy=fwd(*HIP,torso,*SH_F); bx,by=fwd(*HIP,torso,*SH_B)
    if elbow is None:
        FA=rigid(FARM,SH_F,torso-farm,tx=round(fx-SH_F[0]),ty=round(fy-SH_F[1]))
    else:
        ua=torso-farm
        U=rigid(F_UP,SH_F,ua,tx=round(fx-SH_F[0]),ty=round(fy-SH_F[1]))
        ex,ey=fwd(*SH_F,ua,*ELBOW); ex+=fx-SH_F[0]; ey+=fy-SH_F[1]
        L=rigid(F_LO,ELBOW,ua-elbow,tx=round(ex-ELBOW[0]),ty=round(ey-ELBOW[1]))
        FA=over(U,L)
    BA=rigid(BARM,SH_B,torso-barm,tx=round(bx-SH_B[0]),ty=round(by-SH_B[1]))
    C=None
    if cape is not None:
        cx,cy=fwd(*HIP,torso,26,34)
        C=shift(cape,int(round(cx-26)),int(round(cy-34)))
    return C,BA,T,H_,FA
def fit_rig(legs, gy, farm, **kw):
    """lower the front-arm swing until nothing touches the frame edge (x=0 / x=63)."""
    f=farm
    while True:
        rig=upper_rig(farm=f,**kw); fig=pose3(legs,rig,gy)
        a=fig[:,:,3]>0
        if not a[:,63].any() or abs(f)<5: return fig     # only the arm can push past the right edge
        f=f-5 if f>0 else f+5
def pose3(legs, rig, gy, upper_dy=0):
    C,BA,T,H_,FA=rig
    fig=np.zeros_like(legs)
    if C is not None: fig=over(fig,shift(C,0,upper_dy))
    fig=over(fig,legs)
    WAIST=TORSO.copy(); WAIST[:50]=0          # unrotated waist band under the tilted torso closes hip gaps
    fig=over(fig,shift(WAIST,0,upper_dy))
    for part in (BA,T,H_,FA): fig=over(fig,shift(part,0,upper_dy))
    fig=fill_holes(fig,2,rows=range(20,70))
    fig=seal_torso(fig)
    fig=despeckle(fig,2)
    return shift(fig,0,gy)
def seal_torso(img, rows=range(30,64), x0=22, x1=54, maxw=9):
    """close transparent runs enclosed in the torso band (where an arm used to cover the body)
    using the nearest tunic-blue pixel of the same row, so no foreign colour is smeared."""
    o=img.copy(); src=img
    def is_blue(p): return p[3]>0 and int(p[2])>int(p[0])+18
    for y in rows:
        x=x0
        while x<x1:
            if o[y,x,3]==0 and o[y,x-1,3]>0:
                e=x
                while e<x1 and o[y,e,3]==0: e+=1
                if e<x1 and o[y,e,3]>0 and e-x<=maxw:
                    for k in range(x,e):
                        col=None
                        for d in range(1,10):
                            for xx in (k-d,k+d):
                                if 0<=xx<W and is_blue(src[y,xx]): col=src[y,xx]; break
                            if col is not None: break
                        o[y,k]=col if col is not None else OUTLINE
                x=e
            else: x+=1
    return o

if __name__=='__main__' and OD!='TEST':
    frames={}
    # ---------------- RUN ----------------
    CYC=[(30,10),(12,34),(-14,22),(-34,26),(-28,72),(2,96),(34,82),(44,32)]
    def low(img): return np.where(img[:,:,3]>0)[0].max()
    TARGET={0:86,1:84,2:86}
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
        if k in (0,1,2):
            f=tuned('front',*CYC[k],TARGET[k%4]); b=lifted('back',*CYC[(k+4)%8],low(f)-2); pl=f
        elif k in (4,5,6):
            b=tuned('back',*CYC[(k+4)%8],TARGET[k%4]); f=lifted('front',*CYC[k],low(b)-2); pl=b
        else:
            f=leg_pose('front',*CYC[k]); b=leg_pose('back',*CYC[(k+4)%8]); pl=None
        run.append([b,f,pl,k])
    def heel(img):
        a=img[:,:,3]>0; y=np.where(a.any(1))[0].max(); return int(np.where(a[y])[0].min())
    front_heel={k:heel(run[k][1]) for k in (0,1,2)}
    built=[]
    for b,f,pl,k in run:
        dxb=7
        if k in (4,5,6):                       # back foot plants where the front foot planted 4 frames earlier
            dxb=int(np.clip(7+front_heel[k-4]-heel(shift(b,7,0)),3,11))
        bb=shift(b,dxb,0)
        built.append((over(bb,f), bb if k in (4,5,6) else pl))
    run=built
    gys={k:GROUND-low(pl) for k,(l,pl) in enumerate(run) if pl is not None}
    for k in (3,7): gys[k]=min(gys[k-1],gys[(k+1)%8])-2
    # torso lean: least at contact, most at push-off; head counter-tilts and lags one frame
    LEAN=[6,8,9,11, 6,8,9,11]
    # head follows the body's height one frame late (body goes down -> head is still up, and vice versa)
    HEADLAG=[int(round(0.5*(gys[(k-1)%8]-gys[k]))) for k in range(8)]
    for k,(legs,pl) in enumerate(run):
        ph=2*math.pi*k/4
        thigh=CYC[k][0]
        farm=-0.75*thigh                  # front arm opposite the front leg
        barm=0.7*thigh
        cp=cape_bend(34+9*math.sin(ph-1.3), wave=9, phase=ph, scale=0.92)
        frames[f'run_{k}']=fit_rig(legs,gys[k],farm,torso=LEAN[k], head_off=(-1 if LEAN[k]>=9 else 0, HEADLAG[k]),
                      barm=barm, cape=cp)
    # ---------------- JUMP ----------------
    def grounded(legs,air=0): return GROUND-low(legs)-air
    J=[ # legs, torso, head, front arm, back arm, cape args, air
      (legs_rig(back=(48,88),front=(52,96)), 7, 0, -40, -35, dict(theta=-6,wave=2), 0),            # anticipation: fold forward, arms back
      (legs_rig(back=(-32,6),front=(48,62),back_dx=4), 0, 0, 30, 60, dict(theta=-14,wave=3,phase=1), 1),  # takeoff: extend, arms swing up
      (legs_rig(back=(-12,40),front=(42,58)), -1, 0, 35, 110, dict(theta=12,wave=6,phase=2,scale=0.95), 3),
      (legs_rig(back=(28,75),front=(62,90)), 5, 0, 30, 100, dict(theta=80,wave=8,phase=3,expo=0.8,scale=0.75), 4),  # apex: tuck, slight curl
    ]
    ELB=[0,55,70,60]
    for k,(legs,t,h,fa,ba,ca,air) in enumerate(J):
        frames[f'jump_{k}']=fit_rig(legs,grounded(legs,air),fa,torso=t,head_off=(0,[1,-1,0,0][k]),barm=ba,cape=cape_bend(**ca),elbow=(ELB[k] or None))
    # ---------------- FALL ----------------
    for k in range(4):
        fl=2*math.sin(k*math.pi/2)
        legs=legs_rig(back=(-14+fl,34),front=(24-fl,20),back_dx=3)
        cp=cape_bend(150+10*math.sin(k*math.pi/2), wave=14, phase=k*math.pi/2, expo=0.6, scale=0.56)
        sw=math.sin(k*math.pi/2); swp=math.sin((k-1)*math.pi/2)
        frames[f'fall_{k}']=fit_rig(legs,grounded(legs,3+int(round(sw))),40+5*sw,torso=-4+3*sw, head_off=(int(round(-swp)),int(round(swp))), barm=140+10*math.cos(k*math.pi/2), cape=cp, elbow=80+8*math.cos(k*math.pi/2))
    os.makedirs(OD,exist_ok=True)
    for n,f in frames.items(): Image.fromarray(f).save(f'{OD}/{n}.png')
    print('ok',len(frames))
