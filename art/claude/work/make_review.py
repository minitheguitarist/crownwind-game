# Karsilastirma panosu: solda onayli referans + anchor, sagda her animasyon satiri. Zemin cizgisi y=88.
import json
from PIL import Image, ImageDraw
S=3
import sys
SUF=sys.argv[2] if len(sys.argv)>2 else ''
for ch in sys.argv[1:2] or ['prince','princess']:
    meta=json.load(open(f'exports/{ch}/{ch}_animations{SUF}.json'))
    names=list(meta['animations'])
    ref=Image.open(f'work/pixellab/{ch}_ingame_crop_full.png').convert('RGBA')
    ref=ref.resize((int(ref.width*(85*S)/ref.height),85*S),Image.LANCZOS)
    anc=Image.open(meta['anchor']).resize((64*S,96*S),Image.NEAREST)
    left=ref.width+anc.width+40
    W=left+8*96*S+20; H=len(names)*(96*S+24)+20
    c=Image.new('RGBA',(W,H),(52,54,66,255)); d=ImageDraw.Draw(c)
    c.alpha_composite(ref,(10,10+3*S)); c.alpha_composite(anc,(ref.width+20,10))
    d.text((10,H-18),f'{ch}: onayli referans | anchor | animasyonlar (96x96, pivot 48,88)',fill=(220,220,230))
    for r,n in enumerate(names):
        sh=Image.open(meta['animations'][n]['sheet']); y=10+r*(96*S+24)
        d.text((left,y),f"{n}  {meta['animations'][n]['frame_count']}f @ {meta['animations'][n]['fps']}fps",fill=(230,230,240))
        for k in range(sh.width//96):
            fx=left+k*96*S; d.line([(fx,y+12+88*S),(fx+96*S-4,y+12+88*S)],fill=(110,115,135))
            c.alpha_composite(sh.crop((k*96,0,k*96+96,96)).resize((96*S,96*S),Image.NEAREST),(fx,y+12))
    c.convert('RGB').save(f'previews/{ch}_review_board{SUF}.png'); print(ch,c.size)
