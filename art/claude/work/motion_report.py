"""Motion analysis: rigid face tracking (exact block match), face shimmer, foot slide, loop seam.
Writes work/motion_analysis.json and exports/motion_analysis_<char>.png. Usage: python3 work/motion_report.py <scratch_frames_dir>"""
import sys, json, numpy as np
from PIL import Image, ImageDraw, ImageFont
FR=sys.argv[1]; W,H=64,96
def ld(p): return np.array(Image.open(p).convert('RGBA')).astype(int)
SETS={
 'prince':dict(idle=f'{FR}/prince_v3_00.png', face=(8,26,36,52), torso=(30,46,36,46),
   anims={'run':(range(4,12),'work/review_frames/run_{}.png',8,True,[83]*8,[83]*8),
          'jump':(range(12,16),'work/review_frames/jump_{}.png',4,False,[100]*4,[90,60,100,140]),
          'fall':(range(16,20),'work/review_frames/fall_{}.png',4,True,[125]*4,[100]*4)}, orig=f'{FR}/prince_v3_{{:02d}}.png'),
 'princess':dict(idle=f'{FR}/princess_v4_00.png', face=(8,26,38,54), torso=(34,50,40,50),
   anims={'walk':(range(10,16),'work/princess_review_frames/walk_{}.png',6,True,[111]*6,[111]*6),
          'wind_idle':(range(4,10),'work/princess_review_frames/wind_{}.png',6,True,[143]*6,[143]*6),
          'reaction':(range(16,20),'work/princess_review_frames/reaction_{}.png',4,False,[143]*4,[143]*4)}, orig=f'{FR}/princess_v4_{{:02d}}.png'),
}
def track(ref, img, box, r=8):
    """exact block match of `box` from ref inside img: offset with fewest differing pixels; residual = pixels that still differ."""
    y0,y1,x0,x1=box; A=ref[y0:y1,x0:x1]; best=None
    for dy in range(-r,r+1):
        for dx in range(-r,r+1):
            if y0+dy<0 or x0+dx<0 or y1+dy>H or x1+dx>W: continue
            B=img[y0+dy:y1+dy,x0+dx:x1+dx]
            d=int(((A!=B).any(2)&((A[:,:,3]>0)|(B[:,:,3]>0))).sum())
            if best is None or d<best[0]: best=(d,dx,dy)
    occ=int((A[:,:,3]>0).sum())
    return best[1],best[2],round(100*best[0]/max(1,occ),1)
def contact(img):
    a=img[:,:,3]>0; low=int(np.where(a.any(1))[0].max()); xs=np.where(a[low])[0]
    return low,int(xs.min()),int(xs.max())
out={}
for ch,cfg in SETS.items():
    out[ch]={}
    for an,(oi,rp,n,loop,od,rd) in cfg['anims'].items():
        out[ch][an]={}
        for ver in ('önce','sonra'):
            F=[ld(cfg['orig'].format(i)) for i in oi] if ver=='önce' else [ld(rp.format(k)) for k in range(n)]
            ref=F[0]
            face=[track(ref,f,cfg['face']) for f in F]
            torso=[track(ref,f,cfg['torso']) for f in F]
            # face shimmer: residual after best shift between consecutive frames
            fb=(cfg['face'][0],cfg['face'][0]+12,cfg['face'][2]+2,cfg['face'][3]-2)   # eyes/hair only, no chin/collar
            shimmer=[track(F[k],F[(k+1)%n],fb,r=10)[2] for k in range(n if loop else n-1)]
            feet=[contact(f) for f in F]
            dur=od if ver=='önce' else rd
            pops=[]
            for k in range(n if loop else n-1):
                k2=(k+1)%n
                for part,arr in (('yüz',face),('gövde',torso)):
                    d=float(np.hypot(arr[k2][0]-arr[k][0],arr[k2][1]-arr[k][1]))
                    if d>=4: pops.append(dict(parça=part,kare=f'{k+1}→{k2+1}',px=round(d,1),ms=dur[k]))
            diffs=[int(((F[k]!=F[(k+1)%n]).any(2)).sum()) for k in range(n)]
            seam=round(diffs[-1]/max(1,float(np.median(diffs[:-1]))),2) if loop else None
            fy=[-f[1] for f in face]; ty=[-t[1] for t in torso]     # up = positive
            # head trailing the torso vertically (frames)
            lagv=None
            if np.std(fy)>0.3 and np.std(ty)>0.3:
                cs=[(L,float(np.corrcoef(np.roll(fy,-L) if loop else fy[L:], ty if loop else ty[:n-L])[0,1])) for L in range(0,2) if n-L>=3]
                lagv=max(cs,key=lambda c:c[1]); lagv={'kare':lagv[0],'r':round(lagv[1],2)}
            out[ch][an][ver]=dict(dur=dur,face=face,torso=torso,face_up=fy,torso_up=ty,
                face_minus_torso_x=[f[0]-t[0] for f,t in zip(face,torso)],shimmer=shimmer,feet=feet,pops=pops,seam=seam,lag=lagv,
                range=dict(yüz_dikey=int(max(fy)-min(fy)),yüz_yatay=int(max(f[0] for f in face)-min(f[0] for f in face)),
                           gövde_dikey=int(max(ty)-min(ty)),gövde_yatay=int(max(t[0] for t in torso)-min(t[0] for t in torso))))
json.dump(out,open('work/motion_analysis.json','w'),ensure_ascii=False,indent=1)

# ---------------- charts (PIL; palette slot1 blue = sonra, slot2 orange = önce) ----------------
D='/usr/share/fonts/dejavu-sans-fonts/'
F=lambda s,b=False: ImageFont.truetype(D+('DejaVuSans-Bold.ttf' if b else 'DejaVuSans.ttf'),s)
SURF=(252,252,251); INK=(11,11,11); INK2=(82,81,78); MUTED=(137,135,129); GRID=(225,224,217); AXIS=(195,194,183)
COL={'önce':(235,104,52),'sonra':(42,120,214)}
def panel(d, x0,y0,w,h, series, title, ylabel, ymin, ymax, nfr, signed=True):
    d.text((x0,y0),title,fill=INK,font=F(15,True)); 
    px0,py0,pw,ph=x0+44,y0+28,w-60,h-62
    for v in range(ymin,ymax+1):
        yy=py0+ph-(v-ymin)/(ymax-ymin)*ph
        if (v-ymin)%max(1,(ymax-ymin)//4)==0 or v==0:
            d.line([(px0,yy),(px0+pw,yy)],fill=AXIS if v==0 else GRID,width=1)
            d.text((px0-8,yy),(f'{v:+d}' if signed else str(v)) if v else '0',fill=MUTED,font=F(11),anchor='rm')
    for k in range(nfr):
        xx=px0+k/(max(1,nfr-1))*pw; d.text((xx,py0+ph+8),str(k+1),fill=MUTED,font=F(11),anchor='mt')
    d.text((px0+pw/2,py0+ph+24),'kare',fill=MUTED,font=F(11),anchor='mt')
    d.text((x0,py0-14),ylabel,fill=INK2,font=F(11))
    ends=[]
    for name,vals in series:
        pts=[(px0+k/(max(1,nfr-1))*pw, py0+ph-(v-ymin)/(ymax-ymin)*ph) for k,v in enumerate(vals)]
        d.line(pts,fill=COL[name],width=3,joint='curve')
        for p in pts: d.ellipse([p[0]-5,p[1]-5,p[0]+5,p[1]+5],fill=COL[name],outline=SURF,width=2)
        ends.append([name,pts[-1][0],pts[-1][1]])
    if len(ends)==2 and abs(ends[0][2]-ends[1][2])<15:      # keep end labels apart
        up,dn=sorted(ends,key=lambda e:e[2]); m=(up[2]+dn[2])/2; up[2]=m-8; dn[2]=m+8
    for name,lx,ly in ends: d.text((lx+8,ly),name,fill=INK2,font=F(12),anchor='lm')
for ch in out:
    an_list=list(out[ch].keys())
    W_,H_=1500,190+len(an_list)*300
    img=Image.new('RGB',(W_,H_),SURF); d=ImageDraw.Draw(img)
    d.text((24,18),f'{"Prens V3" if ch=="prince" else "Prenses V4"} — hareket ölçümü (önce: atlas · sonra: güncel review)',fill=INK,font=F(22,True))
    d.text((24,52),'Yüz ve gövde, ilk kareye göre piksel kayması (yukarı = +). Düz çizgi = o parça hiç hareket etmiyor.',fill=INK2,font=F(14))
    # legend
    for i,(nm,c) in enumerate(COL.items()):
        lx=24+i*120; d.rounded_rectangle([lx,84,lx+14,98],3,fill=c); d.text((lx+20,91),nm,fill=INK2,font=F(13),anchor='lm')
    for r,an in enumerate(an_list):
        y0=120+r*300; R=out[ch][an]; n=len(R['önce']['face_up'])
        d.text((24,y0),an,fill=INK,font=F(18,True))
        allv=[v for v_ in ('önce','sonra') for key in ('face_up','torso_up') for v in R[v_][key]]
        lo=min(-2,min(allv)-1); hi=max(2,max(allv)+1)
        panel(d,24,y0+30,470,260,[(v,R[v]['face_up']) for v in ('önce','sonra')],'Yüz — dikey','px',lo,hi,n)
        panel(d,514,y0+30,470,260,[(v,R[v]['torso_up']) for v in ('önce','sonra')],'Gövde — dikey','px',lo,hi,n)
        sv=[v for v_ in ('önce','sonra') for v in R[v_]['shimmer']]
        panel(d,1004,y0+30,470,260,[(v,[int(x) for x in R[v]['shimmer']]+([] if len(R[v]['shimmer'])==n else [int(R[v]['shimmer'][-1])])) for v in ('önce','sonra')],
              'Yüz pikseli değişimi (kayma hariç)','%',0,max(10,int(max(sv))+5),n,signed=False)
    img.save(f'exports/motion_analysis_{ch}.png')
for ch in out:
    for an in out[ch]:
        for v in ('önce','sonra'):
            R=out[ch][an][v]
            print(f"{ch:8s} {an:9s} {v:5s} {R['range']} titreme%={R['shimmer']} sıçrama={[(p['parça'],p['kare'],p['px'],p['ms']) for p in R['pops']]} seam={R['seam']} gecikme={R['lag']}")
            print('       ayak (alt satır, xmin-xmax):',R['feet'])
