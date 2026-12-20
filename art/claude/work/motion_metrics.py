"""Measures motion from frame images (no rig knowledge) so originals and reviews are comparable.
Usage: python3 work/motion_metrics.py <scratch_frames_dir>  -> work/motion_metrics.json"""
import sys, json, numpy as np
from PIL import Image
FR=sys.argv[1]
W,H=64,96
def ld(p): return np.array(Image.open(p).convert('RGBA')).astype(int)
def src(name,i): return ld(f'{FR}/{name}_{i:02d}.png')
SETS={
 'prince':{'idle':lambda: src('prince_v3',0),
   'anims':{'run':(list(range(4,12)),'run',8,True,[83]*8,[83]*8),
            'jump':(list(range(12,16)),'jump',4,False,[100]*4,[90,60,100,140]),
            'fall':(list(range(16,20)),'fall',4,True,[125]*4,[100]*4)},
   'orig':lambda i: src('prince_v3',i),'rev':lambda n,k: ld(f'work/review_frames/{n}_{k}.png'),
   'facebox':(0,34,28,60),'bodybox':(26,64,28,56),'facesrc':(10,24,40,50),'bodysrc':(32,56,36,46)},
 'princess':{'idle':lambda: src('princess_v4',0),
   'anims':{'walk':(list(range(10,16)),'walk',6,True,[111]*6,[111]*6),
            'wind_idle':(list(range(4,10)),'wind',6,True,[143]*6,[143]*6),
            'reaction':(list(range(16,20)),'reaction',4,False,[143]*4,[143]*4)},
   'orig':lambda i: src('princess_v4',i),'rev':lambda n,k: ld(f'work/princess_review_frames/{n}_{k}.png'),
   'facebox':(0,34,30,60),'bodybox':(30,64,30,56),'facesrc':(10,24,44,52),'bodysrc':(36,58,40,50)},
}
def match(img, tmpl, mask, box, rng=8):
    """best (dx,dy) placing the template region onto img (mean colour distance over the mask)."""
    y0,y1,x0,x1=box; best=None
    T=tmpl[y0:y1,x0:x1]; M=mask[y0:y1,x0:x1]
    for dy in range(-rng,rng+1):
        for dx in range(-rng,rng+1):
            ys,xs=y0+dy,x0+dx
            if ys<0 or xs<0 or ys+(y1-y0)>H or xs+(x1-x0)>W: continue
            P=img[ys:ys+(y1-y0),xs:xs+(x1-x0)]
            d=np.abs(P[:,:,:3]-T[:,:,:3]).sum(2)+ (P[:,:,3]==0)*300
            sc=d[M].mean()
            if best is None or sc<best[0]: best=(sc,dx,dy)
    return best[1],best[2],round(float(best[0]),1)
def colorset(img, box):
    y0,y1,x0,x1=box; return {tuple(img[y,x,:3]) for y in range(y0,y1) for x in range(x0,x1) if img[y,x,3]}
def centroid(img, cols, box):
    y0,y1,x0,x1=box; pts=[(x,y) for y in range(max(0,y0),min(H,y1)) for x in range(max(0,x0),min(W,x1)) if img[y,x,3] and tuple(img[y,x,:3]) in cols]
    if not pts: return (float('nan'),float('nan')),0
    a=np.array(pts,float); return (round(a[:,0].mean(),2),round(a[:,1].mean(),2)),len(pts)
def shape_change(a,b,box,shift):
    """% of pixels in box that differ after undoing the region's own translation (deformation, not drift)."""
    y0,y1,x0,x1=box; dx,dy=int(round(shift[0])),int(round(shift[1]))
    A=a[y0:y1,x0:x1]; yy0,xx0=y0+dy,x0+dx
    if yy0<0 or xx0<0 or yy0+(y1-y0)>H or xx0+(x1-x0)>W: return None
    B=b[yy0:yy0+(y1-y0),xx0:xx0+(x1-x0)]
    occ=((A[:,:,3]>0)|(B[:,:,3]>0)).sum(); ch=((A!=B).any(2)&((A[:,:,3]>0)|(B[:,:,3]>0))).sum()
    return round(100*ch/max(1,occ),1)
def feet(img):
    a=img[:,:,3]>0; ys=np.where(a.any(1))[0]; low=int(ys.max())
    xs=np.where(a[low])[0]
    return low,int(xs.min()),int(xs.max())
def hand_reach(img):
    a=img[:,:,3]>0
    return int(max((np.where(a[y])[0].max() for y in range(30,70) if a[y].any()),default=0))
BANDS={'baş':(0,28),'gövde+kollar':(28,62),'bacak/etek':(62,96)}
def activity(a,b):
    out={}
    for n,(y0,y1) in BANDS.items():
        A=a[y0:y1]; B=b[y0:y1]
        occ=((A[:,:,3]>0)|(B[:,:,3]>0)).sum()
        ch=((A!=B).any(2)&((A[:,:,3]>0)|(B[:,:,3]>0))).sum()
        out[n]=round(100*ch/max(1,occ),1)
    # back side (cape / hair) vs front
    A=a[:, :30]; B=b[:, :30]; occ=((A[:,:,3]>0)|(B[:,:,3]>0)).sum()
    out['arka (pelerin/saç)']=round(100*((A!=B).any(2)&((A[:,:,3]>0)|(B[:,:,3]>0))).sum()/max(1,occ),1)
    return out
def lag(head, chest, loop):
    """frames the head trails the chest vertically (cross-correlation over the loop)."""
    h=np.array(head,float); c=np.array(chest,float)
    if h.std()<0.3 or c.std()<0.3: return None
    best=None
    for L in range(0,3):
        hh=np.roll(h,-L) if loop else h[L:]; cc=c if loop else c[:len(c)-L]
        if len(hh)<3: continue
        r=np.corrcoef(hh,cc)[0,1]
        if best is None or r>best[1]: best=(L,r)
    return {'kare':best[0],'r':round(float(best[1]),2)}
res={}
for ch,cfg in SETS.items():
    idle=cfg['idle'](); mask=idle[:,:,3]>0
    cfg['facecols']=colorset(idle,cfg['facesrc'])
    # body colours = chest colours minus anything that also appears in the face sample (skin/hair)
    cfg['bodycols']=colorset(idle,cfg['bodysrc'])-cfg['facecols']
    res[ch]={}
    for an,(oidx,rname,n,loop,odur,rdur) in cfg['anims'].items():
        res[ch][an]={}
        for ver in ('önce','sonra'):
            frames=[cfg['orig'](i) for i in oidx] if ver=='önce' else [cfg['rev'](rname,k) for k in range(n)]
            FACE=cfg['facecols']; BODY=cfg['bodycols']
            face=[centroid(f,FACE,cfg['facebox'])[0] for f in frames]
            body=[centroid(f,BODY,cfg['bodybox'])[0] for f in frames]
            ft=[feet(f) for f in frames]
            hand=[hand_reach(f) for f in frames]
            K=range(n if loop else n-1)
            deform={'yüz':[],'gövde':[]}
            for k in K:
                k2=(k+1)%n
                deform['yüz'].append(shape_change(frames[k],frames[k2],(0,30,20,60),(face[k2][0]-face[k][0],face[k2][1]-face[k][1])))
                deform['gövde'].append(shape_change(frames[k],frames[k2],(28,62,20,60),(body[k2][0]-body[k][0],body[k2][1]-body[k][1])))
            jumps=[]
            for k in K:
                k2=(k+1)%n
                for part,arr in (('yüz',face),('gövde',body)):
                    d=float(np.hypot(arr[k2][0]-arr[k][0],arr[k2][1]-arr[k][1]))
                    if d>=3.5: jumps.append({'parça':part,'kare':f'{k+1}→{k2+1}','px':round(d,1),'ms':(odur if ver=='önce' else rdur)[k]})
            diffs=[((frames[k]!=frames[(k+1)%n]).any(2)).sum() for k in range(n)]
            seam=round(diffs[-1]/max(1,float(np.median(diffs[:-1]))),2) if loop else None
            fy=[p[1] for p in face]; by=[p[1] for p in body]; rel=[p[0]-q[0] for p,q in zip(face,body)]
            res[ch][an][ver]={'dur':odur if ver=='önce' else rdur,'face':face,'body':body,'face_y':fy,'body_y':by,'face_rel_x':rel,
              'feet':ft,'hand_x':hand,'deform':deform,'jumps':jumps,'loop_seam_ratio':seam,'lag':lag(fy,by,loop),
              'range':{'yüz_y':round(max(fy)-min(fy),1),'yüz_x':round(max(p[0] for p in face)-min(p[0] for p in face),1),
                       'gövde_y':round(max(by)-min(by),1),'gövde_x':round(max(p[0] for p in body)-min(p[0] for p in body),1),
                       'yüz−gövde_x':round(max(rel)-min(rel),1),'el_x':int(max(hand)-min(hand))}}
json.dump(res,open('work/motion_metrics.json','w'),ensure_ascii=False,indent=1)
for ch in res:
    for an in res[ch]:
        for v in ('önce','sonra'):
            r=res[ch][an][v]
            md={k:(round(float(np.mean([x for x in vals if x is not None])),1) if any(x is not None for x in vals) else None) for k,vals in r['deform'].items()}
            print(f"{ch:8s} {an:9s} {v:5s} aralık={r['range']} şekil%={md} gecikme={r['lag']} seam={r['loop_seam_ratio']} sıçrama={[(j['parça'],j['kare'],j['px'],j['ms']) for j in r['jumps']]}")
            print('      yüz y:',[p[1] for p in r['face']],' gövde y:',[p[1] for p in r['body']])
