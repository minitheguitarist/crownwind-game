# Prenses v2: renk duzeltilmis karelerden sheet/GIF/Aseprite/JSON. v1 dosyalarina dokunmaz.
import json, subprocess, os
from PIL import Image
ASE='/home/smurat/Tools/aseprite/build/bin/aseprite'; CELL=96
m=json.load(open('exports/princess/princess_animations.json'))
m['character_id']='princess_pixellab_v2'; m['anchor']='exports/princess/CROWN_PRINCESS_ANCHOR_V2.png'
m['color_correction']={'script':'work/princess_recolor.py','lut':'work/princess_v2_lut.json',
  'note':'v1 karelerine piksel konumu degistirmeden renk tablosu uygulandi (onayli sayfa: altin sac, turkuaz kurdele/goz, gul etek ucu).'}
for n,a in m['animations'].items():
    fr=[Image.open(f'work/frames/princess_v2/princess_{n}_{k:02d}.png') for k in range(a['frame_count'])]
    sh=Image.new('RGBA',(CELL*len(fr),CELL),(0,0,0,0))
    for k,f in enumerate(fr): sh.paste(f,(k*CELL,0))
    out=f'exports/princess/princess_{n}_v2.png'; sh.save(out); a['sheet']=out
    gf=[]
    for f in fr:
        b=Image.new('RGBA',f.size,(58,60,72,255)); b.alpha_composite(f); gf.append(b.convert('RGB').resize((CELL*3,CELL*3),Image.NEAREST))
    gf[0].save(f'previews/princess_{n}_v2.gif',save_all=True,append_images=gf[1:],duration=a['frame_duration_ms'],loop=0)
    ase=f'work/aseprite/princess_{n}_v2.aseprite'
    subprocess.run([ASE,'-b',*[f'work/frames/princess_v2/princess_{n}_{k:02d}.png' for k in range(len(fr))],'--save-as',ase],check=True,capture_output=True)
    a['aseprite']=ase
json.dump(m,open('exports/princess/princess_animations_v2.json','w'),indent=2,ensure_ascii=False)
print('ok',list(m['animations']))
