# Prenses v2 renk duzeltmesi (onayli sayfaya gore). Piksel konumu degismez, yalniz renkler.
# 1) Ton korunarak doygunluk artirilir: sac (sari-turuncu ton) x1.45, digerleri x1.15.
# 2) Tek gri-yesil ton (#69726d) kurdele, goz ve etek ucunda ortak kullaniliyor:
#    figurun ust %30'unda (kurdele/goz) -> onayli turkuaz #58979b,
#    alt bolgede (etek ucu / golge kalintisi) -> koyu gul #8f4a45.
# 3) Koyu mavimsi golge #2e252a ust bolgede -> koyu turkuaz #356d73 (kurdele golgesi);
#    goz bebegi gibi tek pikseller de bu tona gecer; alt bolgede (etek ucu) koyu gul kontura #46201f.
import numpy as np, glob, os, json
from PIL import Image
W=np.array([0.95047,1.0,1.08883]); M=np.array([[0.4124,0.3576,0.1805],[0.2126,0.7152,0.0722],[0.0193,0.1192,0.9505]])
def rgb2lab(x):
    x=np.asarray(x,float).reshape(-1,3)/255; x=np.where(x>0.04045,((x+0.055)/1.055)**2.4,x/12.92)
    xyz=x@M.T/W; f=np.where(xyz>0.008856,np.cbrt(xyz),7.787*xyz+16/116)
    return np.stack([116*f[:,1]-16,500*(f[:,0]-f[:,1]),200*(f[:,1]-f[:,2])],1)
def lab2rgb(l):
    fy=(l[:,0]+16)/116; f=np.stack([fy+l[:,1]/500,fy,fy-l[:,2]/200],1)
    xyz=np.where(f**3>0.008856,f**3,(f-16/116)/7.787)*W; x=np.clip(xyz@np.linalg.inv(M).T,0,1)
    return np.clip(np.round(np.where(x>0.0031308,1.055*x**(1/2.4)-0.055,12.92*x)*255),0,255).astype(int)
GRAYTEAL=(105,114,109); DARKBLUE=(46,37,42)
TEAL=(88,151,155); TEAL_D=(53,109,115); ROSE_D=(143,74,69)
def build_lut(cols):
    L=rgb2lab(cols); h=np.degrees(np.arctan2(L[:,2],L[:,1]))%360; c=np.hypot(L[:,1],L[:,2])
    k=np.where((h>55)&(h<95)&(L[:,0]>45),1.45,1.15); k=np.where(c<6,1.0,k)
    L2=L.copy(); L2[:,1]*=k; L2[:,2]*=k
    hair=(h>55)&(h<95)&(L[:,0]>45)
    L2[:,0]=np.where(hair,L[:,0]-2,L[:,0])
    # sac tonunu sariya dogru +7 derece dondur (onayli sayfadaki altin sari)
    r=np.radians(np.where(hair,7.0,0.0)); a2,b2=L2[:,1].copy(),L2[:,2].copy()
    L2[:,1]=a2*np.cos(r)-b2*np.sin(r); L2[:,2]=a2*np.sin(r)+b2*np.cos(r)
    return {tuple(int(v) for v in a):tuple(int(v) for v in b) for a,b in zip(cols,lab2rgb(L2))}
files=sorted(glob.glob('work/frames/princess/*.png'))
anchor='exports/princess/CROWN_PRINCESS_ANCHOR_V1.png'
cols=set()
for f in files+[anchor]:
    a=np.asarray(Image.open(f).convert('RGBA')); cols|=set(map(tuple,a[a[...,3]>0][:,:3]))
LUT=build_lut(np.array(sorted(cols)))
json.dump({'%d,%d,%d'%k:list(v) for k,v in LUT.items()},open('work/princess_v2_lut.json','w'),indent=0)
def apply(path,out):
    a=np.asarray(Image.open(path).convert('RGBA')).copy()
    top,bot=(lambda b:(b[1],b[3]))(Image.fromarray(a).getbbox()); H=bot-top
    for y in range(a.shape[0]):
        for x in range(a.shape[1]):
            if not a[y,x,3]: continue
            c=tuple(int(v) for v in a[y,x,:3]); upper=y<top+0.30*H
            if c==GRAYTEAL: n=TEAL if upper else ROSE_D
            elif c==DARKBLUE: n=TEAL_D if upper else (70,32,31)
            else: n=LUT[c]
            a[y,x,:3]=n
    Image.fromarray(a).save(out)
os.makedirs('work/frames/princess_v2',exist_ok=True)
for f in files: apply(f,'work/frames/princess_v2/'+os.path.basename(f))
apply(anchor,'exports/princess/CROWN_PRINCESS_ANCHOR_V2.png')
print('renk',len(cols),'kare',len(files))
