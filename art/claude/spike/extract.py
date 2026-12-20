"""Pull the prince master out of the design study at a chosen in-game height.
python3 spike/extract.py <height> <out.png> [colors]"""
import sys, numpy as np
from PIL import Image
from collections import Counter
Hgt=int(sys.argv[1]); out=sys.argv[2]; ncol=int(sys.argv[3]) if len(sys.argv)>3 else 24
MODE=sys.argv[4] if len(sys.argv)>4 else 'mode'
im=np.array(Image.open('input/refs/design_study.webp').convert('RGB')).astype(int)
x0,x1,y0,y1=40,252,138,440            # master 2x crop (figure + floor line excluded later)
reg=im[y0:y1,x0:x1]
bg=np.array([248,228,210])
fig_bot=None
# figure height measured on the reference: top of hair .. boot soles
from collections import deque
near=np.abs(reg-bg).sum(2)<=60
BGM=np.zeros(near.shape,bool); q=deque()
for y in range(near.shape[0]):
    for x in (0,near.shape[1]-1):
        if near[y,x] and not BGM[y,x]: BGM[y,x]=True; q.append((y,x))
for x in range(near.shape[1]):
    for y in (0,near.shape[0]-1):
        if near[y,x] and not BGM[y,x]: BGM[y,x]=True; q.append((y,x))
while q:
    y,x=q.popleft()
    for dy,dx in ((1,0),(-1,0),(0,1),(0,-1)):
        ny,nx=y+dy,x+dx
        if 0<=ny<near.shape[0] and 0<=nx<near.shape[1] and near[ny,nx] and not BGM[ny,nx]: BGM[ny,nx]=True; q.append((ny,nx))
m=~BGM
rows=np.where(m.sum(1)>3)[0]
top,bot=rows.min(),rows.max()
# the thin floor line sits under the boots: drop rows that are a long thin horizontal stroke
for r in range(bot,bot-8,-1):
    if m[r].sum()>0.6*m.shape[1]: bot=r-1
scale=(bot-top+1)/Hgt
W=int(np.ceil(reg.shape[1]/scale))
outimg=np.zeros((Hgt,W,4),np.uint8)
for j in range(Hgt):
    for i in range(W):
        ya,yb=int(top+j*scale),int(top+(j+1)*scale); xa,xb=int(i*scale),int((i+1)*scale)
        blk=reg[ya:max(yb,ya+1),xa:max(xb,xa+1)].reshape(-1,3)
        # central sampling: ignore the outer ring of the block (AI blur between blocks)
        c=reg[(ya+yb)//2, (xa+xb)//2]
        fg=(~BGM[ya:max(yb,ya+1),xa:max(xb,xa+1)]).reshape(-1)
        if fg.mean()<0.5: continue
        # dominant colour among foreground samples, quantised to 8 levels to vote
        if MODE=='center':
            cy,cx=(ya+yb)//2,(xa+xb)//2
            win=reg[max(0,cy-1):cy+1,max(0,cx-1):cx+1].reshape(-1,3)   # 2x2 core of the block
            outimg[j,i,:3]=np.median(win,axis=0)
        else:
            q=Counter(tuple((p//12)*12) for p in blk[fg])
            key=q.most_common(1)[0][0]
            sel=blk[fg][np.all((blk[fg]//12)*12==key,axis=1)]
            outimg[j,i,:3]=sel.mean(0)
        outimg[j,i,3]=255
img=Image.fromarray(outimg)
# palette reduction on opaque pixels
rgb=img.convert('RGB'); a=np.array(img)[:,:,3]
pal=rgb.quantize(colors=ncol,method=Image.Quantize.MAXCOVERAGE,dither=Image.Dither.NONE).convert('RGB') if ncol<256 else rgb
o=np.array(pal); o=np.dstack([o,a])
# keep only the largest connected blob (drops the floor-line remnant)
from collections import deque
lab=np.zeros(a.shape,int); best=(0,0); n=0
for y in range(a.shape[0]):
    for x in range(a.shape[1]):
        if a[y,x] and not lab[y,x]:
            n+=1; q=deque([(y,x)]); lab[y,x]=n; c=0
            while q:
                cy,cx=q.popleft(); c+=1
                for dy,dx in ((1,0),(-1,0),(0,1),(0,-1)):
                    ny,nx=cy+dy,cx+dx
                    if 0<=ny<a.shape[0] and 0<=nx<a.shape[1] and a[ny,nx] and not lab[ny,nx]: lab[ny,nx]=n; q.append((ny,nx))
            if c>best[0]: best=(c,n)
a=np.where(lab==best[1],a,0); o[:,:,3]=a
# trim
ys,xs=np.where(a>0); o=o[ys.min():ys.max()+1, xs.min():xs.max()+1]
Image.fromarray(o).save(out); print(out,o.shape[1],'x',o.shape[0],'scale',round(scale,2))
