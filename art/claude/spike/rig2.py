"""Spike v2: layered prince. Rigid pieces (head+torso block, boots, gauntlets) + parts redrawn every frame
(trousers with a knee, sleeves). No rotation, no warping. python3 spike/rig2.py <outdir>"""
import sys, os, math, numpy as np, colorsys
from PIL import Image
OD=sys.argv[1]; os.makedirs(OD,exist_ok=True)
M=np.array(Image.open('spike/prince_master.png')).astype(int)
H,W=96,64
OUT=np.array([43,29,36,255])
yy,xx=np.mgrid[0:H,0:W]
def over(b,t):
    o=b.copy(); m=t[:,:,3]>0; o[m]=t[m]; return o
def shift(a,dx,dy):
    dx,dy=int(dx),int(dy); o=np.zeros_like(a)
    ys=slice(max(0,dy),min(H,H+dy)); yd=slice(max(0,-dy),min(H,H-dy))
    xs=slice(max(0,dx),min(W,W+dx)); xd=slice(max(0,-dx),min(W,W-dx))
    o[ys,xs]=a[yd,xd]; return o
def take(img,mask):
    o=np.zeros_like(img); m=mask&(img[:,:,3]>0); o[m]=img[m]; return o
def hsv(p):
    r,g,b=[v/255 for v in p[:3]]; h,s,v=colorsys.rgb_to_hsv(r,g,b); return h*360,s,v
# ---------------- legs (as in spike v1) ----------------
back_boot_m =(yy>=70)&(((yy<79)&(xx>=33)&(xx<=40))|((yy>=79)&(xx>=30)&(xx<=40)))
front_boot_m=(yy>=69)&(xx>=41)
FRONT_BOOT=take(M,front_boot_m)
LIN0={tuple(M[y,x,:3]) for y in range(60,80) for x in range(20,29) if M[y,x,3]}
BB0={tuple(M[y,x,:3]) for y in range(79,88) for x in range(31,39) if M[y,x,3]}   # back boot core colours
for y,x in zip(*np.where(FRONT_BOOT[:,:,3]>0)):
    c=tuple(FRONT_BOOT[y,x,:3])
    if c in LIN0 and c not in BB0 and x<46: FRONT_BOOT[y,x]=0
FRONT_BOOT[xx<44]=0                     # cuff chip / stub on the left belongs to the cape lining, not the boot
LINING={tuple(M[y,x,:3]) for y in range(60,80) for x in range(20,29) if M[y,x,3]}
BOOTC={tuple(FRONT_BOOT[y,x,:3]) for y in range(H) for x in range(W) if FRONT_BOOT[y,x,3]}
bb=back_boot_m.copy()
for y,x in zip(*np.where(back_boot_m)):
    if tuple(M[y,x,:3]) in LINING and tuple(M[y,x,:3]) not in BOOTC: bb[y,x]=False
BACK_BOOT=take(M,bb)
legs_m=(yy>=63)&(xx>=33)
BODY=M.copy(); BODY[legs_m&~((yy<69)&(xx<35))]=0
th=M[(yy>=63)&(yy<=68)&(xx>=35)&(xx<=55)]; th=th[th[:,3]>0]
blues=sorted({tuple(p[:3]) for p in th if p[2]>p[0]+15},key=sum)
P_D=np.array(list(blues[0])+[255]); P_M=np.array(list(blues[len(blues)//2])+[255]); P_L=np.array(list(blues[-1])+[255])
# tunic palette for sleeves (sampled from the chest)
ch=M[(yy>=38)&(yy<=46)&(xx>=38)&(xx<=46)]; ch=ch[ch[:,3]>0]
tb=sorted({tuple(p[:3]) for p in ch if p[2]>p[0]+25},key=sum)
S_D=np.array(list(tb[0])+[255]); S_M=np.array(list(tb[len(tb)//2])+[255]); S_L=np.array(list(tb[-1])+[255])
# behind the legs there is nothing to paint: the cape ends at its own edge (x<=32)
# ---------------- arms ----------------
L_GAUNT_m=(yy>=45)&(yy<=62)&(xx>=28)&(xx<=38)
R_GAUNT_m=(yy>=46)&(yy<=62)&(xx>=52)
L_GAUNT=take(M,L_GAUNT_m); R_GAUNT=take(M,R_GAUNT_m)
# drop cape-red pixels from the left gauntlet piece
for y,x in zip(*np.where(L_GAUNT[:,:,3]>0)):
    h,s,v=hsv(L_GAUNT[y,x])
    if (h<=15 or h>=330) and s>0.35: L_GAUNT[y,x]=0
L_SLEEVE_m=(yy>=37)&(yy<=44)&(xx>=29)&(xx<=36)
R_SLEEVE_m=(yy>=36)&(yy<=46)&(xx>=50)&(xx<=54)
# hidden parts under the arms: cape (left of x33) and tunic (right of it)
for m in (L_GAUNT_m|L_SLEEVE_m,):
    for y,x in sorted(zip(*np.where(m&(BODY[:,:,3]>0))),key=lambda p:p[1]):
        if x<=32:
            # cape cloth: copy from the left, two pixels away, keeps folds
            BODY[y,x]=BODY[y,x-3] if BODY[y,x-3,3] else BODY[y,x]
        else:
            BODY[y,x]=0
    for y in range(37,63):
        xs=[x for x in range(33,39) if BODY[y,x,3]==0]
        right=[x for x in range(39,46) if BODY[y,x,3]]
        if xs and right:
            c=BODY[y,right[0]]
            for x in xs: BODY[y,x]=c
        if xs and BODY[y,32,3]: BODY[y,xs[0]-1 if xs[0]-1>=33 else 33]=OUT
for y,x in zip(*np.where(R_GAUNT_m&(BODY[:,:,3]>0))): BODY[y,x]=0
for y in range(46,63):                      # right flank of the torso where the far gauntlet used to cover it
    xs=np.where(BODY[y,:,3]>0)[0]; xs=xs[xs>40]
    if len(xs):
        e=xs.max()
        if e<52: BODY[y,e]=OUT
HEAD_TORSO=BODY.copy(); HEAD_TORSO[63:]=0
CAPE_m=(xx<33)
CAPE=take(BODY,CAPE_m&(yy>=30)); HEAD_TORSO[CAPE[:,:,3]>0]=0
for y in range(63,H):
    for x in range(28,33):
        if CAPE[y,x,3] and (tuple(CAPE[y,x,:3]) in BOOTC or tuple(CAPE[y,x,:3]) in {tuple(c[:3]) for c in (P_D,P_M,P_L)}) and tuple(CAPE[y,x,:3]) not in LINING:
            CAPE[y,x]=0
# re-outline the cape's right edge below the hem
CAPE[(yy>=80)&(xx>=30)]=0               # remnant of the original back boot under the cape hem
# nothing of the cape hangs below its own hem: drop thin 1-2 px columns under the lining
for y in range(63,H):
    xs=np.where(CAPE[y,:,3]>0)[0]
    if not len(xs): continue
    run=xs[xs>=26]
    if len(run) and len(run)<=2 and y>78: CAPE[y,run]=0
for y in range(63,H):
    xs=np.where(CAPE[y,:,3]>0)[0]
    if len(xs) and CAPE[y,xs.max(),:3].max()>70: CAPE[y,xs.max()]=OUT
def thick_line(img,p0,p1,width,cols):
    """filled segment with outline: cols=(dark,mid,lit)."""
    (x0,y0),(x1,y1)=p0,p1; n=int(max(abs(x1-x0),abs(y1-y0)))+1
    pts=[(x0+(x1-x0)*t/max(1,n-1), y0+(y1-y0)*t/max(1,n-1)) for t in range(n)]
    half=width/2
    for (cx,cy) in pts:
        for y in range(int(cy)-1,int(cy)+2):
            for x in range(int(round(cx-half)),int(round(cx+half))+1):
                if 0<=x<W and 0<=y<H:
                    dx=x-(cx-half)
                    img[y,x]=OUT if (dx<0.8 or dx>width-0.2) else (cols[0] if dx<2 else (cols[2] if dx>width-1.5 else cols[1]))
    return img
def top_of(piece):
    ys,xs=np.where(piece[:,:,3]>0); y=ys.min(); return float(xs[ys==y].mean()), int(y)
def leg(img, boot, hip, dx, lift, bend):
    b=shift(boot,dx,-lift); tx,ty=top_of(b)
    hx,hy=hip
    kx=hx+(tx-hx)*0.5+bend; ky=hy+(ty-hy)*0.5
    layer=np.zeros_like(img)
    thick_line(layer,(hx,hy),(kx,ky),8,(P_D,P_M,P_L))
    thick_line(layer,(kx,ky),(tx,ty+1),7,(P_D,P_M,P_L))
    layer=over(layer,b)
    return over(img,layer)
def arm(img, gaunt, shoulder, dx, dy):
    g=shift(gaunt,dx,dy); tx,ty=top_of(g)
    layer=np.zeros_like(img)
    thick_line(layer,shoulder,(tx,ty+1),4,(S_D,S_M,S_L))
    return over(img,over(layer,g))
BACK_C, FRONT_C=35.5, 48.0          # boot centres in the master
# far boot for walking: the master's back boot faces the viewer (3/4), so walking uses a profile boot
# derived from the near boot, one shade darker because it is the far leg
FAR_BOOT=FRONT_BOOT.copy()
for y,x in zip(*np.where(FAR_BOOT[:,:,3]>0)):
    if FAR_BOOT[y,x,:3].max()>70: FAR_BOOT[y,x,:3]=(FAR_BOOT[y,x,:3]*0.8).astype(int)
CENTER=42.0                          # both feet move around one line under the hips
HIP_B=(41,61); HIP_F=(46,61)
SH_L=(33,40); SH_R=(52,43)
def compose(legF, legB, bob=0, armL=(0,0), armR=(0,0), cape_sway=0.0, idle=False):
    fr=np.zeros((H,W,4),int)
    cape=np.zeros_like(CAPE)
    for y in range(H):
        d=int(round(cape_sway*max(0,(y-52))/32)) if y>=52 else 0
        cape[y]=np.roll(CAPE[y],d,axis=0)
        if d>0: cape[y,:d]=0
        if d<0: cape[y,d:]=0
    fr=over(fr,shift(cape,0,bob))
    if idle:
        fr=leg(fr,BACK_BOOT,(38,61),0,0,0); fr=leg(fr,FRONT_BOOT,(50,61),0,0,0)
    else:
        (fdx,flift,fbend),(bdx,blift,bbend)=legF,legB
        fr=leg(fr,FAR_BOOT,(HIP_B[0],HIP_B[1]+bob),CENTER-FRONT_C+bdx,blift,bbend)
        fr=leg(fr,FRONT_BOOT,(HIP_F[0],HIP_F[1]+bob),CENTER-FRONT_C+fdx,flift,fbend)
    # far (right) arm sits behind the torso edge, near (left) arm in front
    fr=arm(fr,R_GAUNT,(SH_R[0],SH_R[1]+bob),armR[0],armR[1]+bob)
    fr=over(fr,shift(HEAD_TORSO,0,bob))
    fr=arm(fr,L_GAUNT,(SH_L[0],SH_L[1]+bob),armL[0],armL[1]+bob)
    fr[88:]=0
    return fr
frames={}
IDLE=[(0,0.0,(0,0)),(1,0.6,(0,1)),(1,1.0,(0,1)),(0,0.4,(0,0))]
for k,(b,cs,ar) in enumerate(IDLE):
    frames[f'idle_{k}']=compose(None,None,bob=b,armL=ar,armR=ar,cape_sway=cs,idle=True)
# walk: (dx, lift, knee bend) per leg; planted foot travels back steadily
A=[(7,0,1),(3,0,1),(-1,0,1),(-6,0,0),(-2,4,4),(4,2,3)]
B=[A[(k+3)%6] for k in range(6)]
BOB=[1,0,-1,1,0,-1]
SW=[-3,-1,2,3,1,-2]                  # near arm swings against the front leg; far arm mirrors it
for k in range(6):
    sw=SW[k]
    frames[f'walk_{k}']=compose(A[k],B[k],bob=BOB[k],armL=(sw,-abs(sw)//2),armR=(int(-sw*0.67),0),
                               cape_sway=-1.5*math.sin(2*math.pi*k/6+0.8))
for n,f in frames.items(): Image.fromarray(f.astype(np.uint8)).save(f'{OD}/{n}.png')
print('ok',len(frames))
