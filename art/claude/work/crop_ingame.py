# Oyun-ici (sol) figuru karakter sayfasindan kirp, arka plani seffaf yap.
import sys
from PIL import Image
from collections import deque
boxes={'prince':(50,165,320,570),'princess':(60,180,320,630)}
for n,b in boxes.items():
    im=Image.open(f'input/approved/{n}_sheet_approved.webp').convert('RGBA').crop(b)
    w,h=im.size; px=im.load()
    bg=px[2,2][:3]
    def near(c,t=26): return all(abs(c[i]-bg[i])<=t for i in range(3))
    seen=set(); q=deque([(x,y) for x in range(w) for y in (0,h-1)]+[(x,y) for y in range(h) for x in (0,w-1)])
    while q:
        x,y=q.popleft()
        if (x,y) in seen or not(0<=x<w and 0<=y<h): continue
        seen.add((x,y))
        if not near(px[x,y]): continue
        px[x,y]=(0,0,0,0)
        q.extend([(x+1,y),(x-1,y),(x,y+1),(x,y-1)])
    # zemin golgesini kaldir: alt bantta soluk pikseller
    bb=im.getbbox(); im=im.crop(bb)
    im.save(f'work/pixellab/{n}_ingame_crop_full.png'); print(n,bb,im.size,'bg',bg)
