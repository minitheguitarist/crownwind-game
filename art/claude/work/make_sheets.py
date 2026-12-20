from PIL import Image, ImageDraw, ImageFont
import numpy as np
rev=Image.open('work/sheet_review.png').convert('RGBA'); org=Image.open('work/sheet_original.png').convert('RGBA')
dur=[83]*8+[90,60,100,140]+[100]*4
odur=[83]*8+[100]*4+[125]*4
groups={'run':range(0,8),'jump':range(8,12),'fall':range(12,16)}
names={'run':['temas','çökme','geçiş','uçuş']*2,'jump':['hazırlık','kalkış','yükseliş','tepe'],'fall':['düşüş A','düşüş B','düşüş C','düşüş D']}
SC=4; PAD=12; LBL=150; HDR=44; CAP=34
D='/usr/share/fonts/dejavu-sans-fonts/'
F=ImageFont.truetype(D+'DejaVuSans.ttf',18); FS=ImageFont.truetype(D+'DejaVuSans.ttf',13); FB=ImageFont.truetype(D+'DejaVuSans-Bold.ttf',22)
BG=(38,42,52,255); CELL=(78,88,100,255); GROUND=(230,90,90,255)
def head_top(im):
    a=np.array(im)[:,:,3]>0; return np.where(a.any(1))[0].min()
def sheet(g, idx, out):
    n=len(idx); w=LBL+n*(64*SC+PAD)+PAD; h=HDR+2*(96*SC+CAP+PAD)+PAD
    S=Image.new('RGBA',(w,h),BG); d=ImageDraw.Draw(S)
    d.text((PAD,10),f'PRINCE V3 — {g.upper()}  önce / sonra  (4x · kırmızı çizgi = zemin / pivot y88)',fill=(240,240,240,255),font=FB)
    for r,(src,lab,dd) in enumerate([(org,'ÖNCE\n(atlas)',odur),(rev,'SONRA\n(review)',dur)]):
        y0=HDR+r*(96*SC+CAP+PAD)
        d.multiline_text((PAD,y0+150),lab,fill=(240,220,160,255) if r else (200,200,200,255),font=F)
        for k,i in enumerate(idx):
            x0=LBL+k*(64*SC+PAD)
            d.rectangle([x0,y0,x0+64*SC-1,y0+96*SC-1],fill=CELL)
            fr=src.crop((i*64,0,i*64+64,96))
            S.alpha_composite(fr.resize((64*SC,96*SC),Image.NEAREST),(x0,y0))
            d.line([(x0,y0+88*SC),(x0+64*SC-1,y0+88*SC)],fill=GROUND,width=1)
            capt=(f'atlas #{i+4} · {dd[i]}ms · baş y{head_top(fr)}' if r==0 else f'{names[g][k]} · {dd[i]}ms · baş y{head_top(fr)}')
            d.text((x0+4,y0+96*SC+6),capt,fill=(220,220,220,255),font=FS)
    S.save(out); return S
ims={g:sheet(g,list(idx),f'exports/prince_{g}_before_after.png') for g,idx in groups.items()}
W=max(i.width for i in ims.values()); H=sum(i.height for i in ims.values())
T=Image.new('RGBA',(W,H),BG); y=0
for g in ['run','jump','fall']: T.alpha_composite(ims[g],(0,y)); y+=ims[g].height
T.save('exports/prince_motion_review_summary.png')
print('ok')
