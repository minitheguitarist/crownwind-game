"""Prince V3 (design study) layered rig: rigid pieces moved by whole pixels, limbs redrawn per frame.
Ported from spike/rig2.py (user-approved spike, 2026-11-22). No rotation, no warping."""
import math, colorsys, numpy as np
from .checks import fill_pinholes
from .common import W, H, OUTLINE as OUT, over, shift, take, thick_line, SOLE_ROW

FACE_BOX = (10, 24, 36, 52)
CLIP_FPS = {'idle': 5, 'run': 12, 'jump': 10, 'fall': 8}
CLIP_LOOP = {'idle': True, 'run': True, 'jump': False, 'fall': True}
STRIDE = 1.15        # run step length relative to the spike walk

def hsv(p):
    r, g, b = [v / 255 for v in p[:3]]; h, s, v = colorsys.rgb_to_hsv(r, g, b); return h * 360, s, v

class Rig:
    def __init__(self, M):
        M = M.copy(); yy, xx = np.mgrid[0:H, 0:W]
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
        def top_of(piece):
            ys,xs=np.where(piece[:,:,3]>0); y=ys.min(); return float(xs[ys==y].mean()), int(y)
        def leg(img, boot, hip, dx, lift, bend, knee=None):
            b=shift(boot,dx,-lift); tx,ty=top_of(b)
            hx,hy=hip
            kx=hx+(tx-hx)*0.5+bend; ky=hy+(ty-hy)*0.5
            if knee is not None: kx,ky=hx+knee[0],hy+knee[1]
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
        def compose(legF, legB, bob=0, armL=(0,0), armR=(0,0), cape_sway=0.0, idle=False, lean=0, cape_cut=0, cape_dy=0):
            fr=np.zeros((H,W,4),int)
            cape=np.zeros_like(CAPE)
            for y in range(H):
                d=int(round(cape_sway*max(0,(y-52))/32)) if y>=52 else 0
                cape[y]=np.roll(CAPE[y],d,axis=0)
                if d>0: cape[y,:d]=0
                if d<0: cape[y,d:]=0
            if cape_cut:
                ys=np.where(cape[:,:,3].any(1))[0]; hem=ys.max()-cape_cut
                cape[hem+1:]=0
                for x in range(W):
                    if cape[hem,x,3]: cape[hem,x]=OUT
            fr=over(fr,shift(cape,lean,bob+cape_dy))
            if idle:
                fr=leg(fr,BACK_BOOT,(38,61),0,0,0); fr=leg(fr,FRONT_BOOT,(50,61),0,0,0)
            else:
                (fdx,flift,fbend,*fk),(bdx,blift,bbend,*bk)=legF,legB
                fr=leg(fr,FAR_BOOT,(HIP_B[0],HIP_B[1]+bob),CENTER-FRONT_C+bdx,blift,bbend,bk[0] if bk else None)
                fr=leg(fr,FRONT_BOOT,(HIP_F[0],HIP_F[1]+bob),CENTER-FRONT_C+fdx,flift,fbend,fk[0] if fk else None)
            # far (right) arm sits behind the torso edge, near (left) arm in front
            fr=arm(fr,R_GAUNT,(SH_R[0]+lean,SH_R[1]+bob),armR[0]+lean,armR[1]+bob)
            fr=over(fr,shift(HEAD_TORSO,lean,bob))
            fr=arm(fr,L_GAUNT,(SH_L[0]+lean,SH_L[1]+bob),armL[0]+lean,armL[1]+bob)
            fr[88:]=0
            return fill_pinholes(fr)

        self.__dict__.update({k: v for k, v in locals().items() if k != 'self'})


IDLE = [(0, 0.0, (0, 0)), (1, 0.6, (0, 1)), (1, 1.0, (0, 1)), (0, 0.4, (0, 0))]
WALK_A = [(7, 0, 1), (3, 0, 1), (-1, 0, 1), (-6, 0, 0), (-2, 4, 4), (4, 2, 3)]   # (dx, lift, knee bend), near leg
BOB = [1, 0, -1, 1, 0, -1]
SWING = [-3, -1, 2, 3, 1, -2]

def parts(master):
    r = Rig(master)
    return {'near_boot': r.FRONT_BOOT, 'far_boot': r.FAR_BOOT, 'back_boot_idle': r.BACK_BOOT,
            'head_torso': r.HEAD_TORSO, 'cape': r.CAPE, 'near_gauntlet': r.L_GAUNT, 'far_gauntlet': r.R_GAUNT}

def build(master):
    r = Rig(master); clips = {'idle': [], 'run': []}
    for b, cs, ar in IDLE:
        clips['idle'].append(r.compose(None, None, bob=b, armL=ar, armR=ar, cape_sway=cs, idle=True))
    A = [(int(round(dx * STRIDE)), lift, bend) for dx, lift, bend in WALK_A]
    for k in range(6):
        sw = int(round(SWING[k] * 4 / 3))
        clips['run'].append(r.compose(A[k], A[(k + 3) % 6], bob=BOB[k], armL=(sw, -abs(sw) // 2),
                                      armR=(int(-sw * 0.67), 0), cape_sway=-2.0 * math.sin(2 * math.pi * k / 6 + 0.8), lean=1))
    clips['jump'] = [_air(r, p) for p in JUMP]
    clips['fall'] = [_air(r, p) for p in FALL]
    return clips

# jump/fall poses (reference: input/refs/prince_sheet.webp strip). legs: (dx, lift, knee bend)
JUMP = [  # anticipation crouch, take-off, apex tuck (knees forward, shins down, boots upright under the knees)
    dict(F=(3, 0, 7), B=(-3, 0, 7), bob=4, armL=(-3, 0), armR=(2, 0), sway=2.0, cut=0, dy=0),
    dict(F=(6, 6, 6), B=(-6, 0, 0), bob=-2, armL=(3, -3), armR=(-2, -1), sway=-4.0, cut=0, dy=0),
    dict(F=(10, 12, 0, (10, 3)), B=(5, 10, 0, (7, 4)), bob=-1, armL=(3, -2), armR=(-1, -1), sway=-6.0, cut=8, dy=-2),
]
FALL = [  # legs hang and reach for the ground, arms out for balance, cape blown up
    dict(F=(4, 2, 3), B=(-3, 5, 4), bob=0, armL=(3, -4), armR=(-2, -3), sway=-3.0, cut=14, dy=-6),
    dict(F=(3, 3, 4), B=(-4, 4, 3), bob=0, armL=(3, -5), armR=(-2, -4), sway=-4.0, cut=15, dy=-7),
]

def _air(r, p):
    return r.compose(p['F'], p['B'], bob=p['bob'], armL=p['armL'], armR=p['armR'], cape_sway=p['sway'],
                     cape_cut=p['cut'], cape_dy=p['dy'])

def report_run(clips, ground_speed_px_s, path):
    from .checks import slide_ratio
    ratio = slide_ratio(clips['run'], CLIP_FPS['run'], ground_speed_px_s, loop=True)
    step = ratio * ground_speed_px_s / CLIP_FPS['run']
    need = ground_speed_px_s / CLIP_FPS['run']
    with open(path, 'w') as f:
        f.write(f"""# Prens — hızlı yürüme (run) ayak kayması

- Oyun hızı: {ground_speed_px_s} piksel/s (130 birim/s × 2 piksel/birim)
- Kare hızı: {CLIP_FPS['run']} fps
- Basan ayağın kare başı geri hareketi: {step:.1f} px (kaymasız olması için gereken: {need:.1f} px)
- **kayma oranı: {ratio:.2f}** (1.00 = kaymasız; düşük değer = ayak zeminde ileri kayıyor)
""")
    return ratio
