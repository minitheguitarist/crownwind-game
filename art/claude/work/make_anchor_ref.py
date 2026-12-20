# Kirpilmis oyun-ici figuru 64x96 hucreye, blok-modu (bulaniklastirmadan) orneklemeyle indirger.
# Ayak cizgisi y=88 (pivot 32,88), figur yuksekligi ~85 px.
import numpy as np
from PIL import Image
from collections import Counter
TARGET_H=85
for n in ['prince','princess']:
    im=Image.open(f'work/pixellab/{n}_ingame_crop_full.png').convert('RGBA')
    a=np.asarray(im)
    H,W=a.shape[:2]; s=H/TARGET_H
    ow=int(round(W/s))
    out=np.zeros((TARGET_H,ow,4),np.uint8)
    for y in range(TARGET_H):
        for x in range(ow):
            # merkez agirlikli blok: blogun orta %60'i
            y0=int((y+0.2)*s); y1=max(y0+1,int((y+0.8)*s)); x0=int((x+0.2)*s); x1=max(x0+1,int((x+0.8)*s))
            blk=a[y0:y1,x0:x1].reshape(-1,4)
            op=blk[blk[:,3]>128]
            if len(op)<len(blk)*0.5: continue
            q=(op[:,:3]//12)*12
            c=Counter(map(tuple,q)).most_common(1)[0][0]
            m=op[np.all((op[:,:3]//12)*12==c,axis=1)][:,:3].mean(0)
            out[y,x,:3]=m.astype(np.uint8); out[y,x,3]=255
    fig=Image.fromarray(out)
    # renk sayisini sinirla (paleti stabilize et)
    rgb=fig.convert('RGB').quantize(colors=40,method=Image.Quantize.MEDIANCUT,dither=Image.Dither.NONE).convert('RGBA')
    alpha=fig.getchannel('A'); rgb.putalpha(alpha)
    canvas=Image.new('RGBA',(64,96),(0,0,0,0))
    bb=rgb.getbbox(); fig2=rgb.crop(bb)
    fw,fh=fig2.size
    # ayak merkezi: alt 6 satirdaki opak piksellerin ortasi
    al=np.asarray(fig2)[...,3]
    xs=np.where(al[-6:].any(0))[0]; fx=(xs.min()+xs.max())/2
    ox=int(round(32-fx)); oy=88-fh
    ox=max(0,min(64-fw,ox))
    canvas.paste(fig2,(ox,oy),fig2)
    canvas.save(f'work/pixellab/{n}_anchor_ref_64x96.png')
    print(n,'scale',round(s,2),'fig',fig2.size,'at',(ox,oy),'bbox',canvas.getbbox())
    canvas.resize((64*6,96*6),Image.NEAREST).save(f'previews/{n}_anchor_ref_x6.png')
