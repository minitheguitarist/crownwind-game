# 64x96 referanslarda arka plan halesini ve zemin golgesini temizler.
import numpy as np
from PIL import Image
BG=np.array([252,232,211])
for n in ['prince','princess']:
    a=np.asarray(Image.open(f'work/pixellab/{n}_anchor_ref_64x96.png').convert('RGBA')).copy()
    for it in range(3):
        op=a[...,3]>0
        # kenar pikseli: 4-komsulardan biri seffaf
        pad=np.pad(op,1)
        edge=op&~(pad[:-2,1:-1]&pad[2:,1:-1]&pad[1:-1,:-2]&pad[1:-1,2:])
        d=np.abs(a[...,:3].astype(int)-BG).sum(-1)
        lum=a[...,:3].astype(int).sum(-1)
        kill=edge&((d<110)|(lum>600))
        a[kill]=0
    # zemin golgesi: 86-88 satirlarinda acik/soluk pikseller (bot rengi koyu kahve)
    for y in range(84,96):
        for x in range(64):
            if a[y,x,3] and a[y,x,:3].astype(int).sum()>330 and y>=86: a[y,x]=0
    Image.fromarray(a).save(f'work/pixellab/{n}_anchor_ref_64x96_clean.png')
    im=Image.fromarray(a); print(n,im.getbbox())
    im.resize((384,576),Image.NEAREST).save(f'previews/{n}_anchor_ref_clean_x6.png')
