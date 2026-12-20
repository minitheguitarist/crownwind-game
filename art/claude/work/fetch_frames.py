# PixelLab animate_image ciktisini indirir: index 0 = girdi kare, 1..N = uretilen.
import sys, json, urllib.request, time, os
from PIL import Image
job, n, name = sys.argv[1], int(sys.argv[2]), sys.argv[3]
d=f'work/pixellab/raw/{name}'; os.makedirs(d,exist_ok=True)
for i in range(n+1):
    for t in range(10):
        try:
            urllib.request.urlretrieve(f'https://api.pixellab.ai/mcp/images/{job}/download?index={i}', f'{d}/f{i:02d}.png'); break
        except Exception as e: time.sleep(3)
fr=[Image.open(f'{d}/f{i:02d}.png').convert('RGBA') for i in range(n+1)]
W,H=fr[0].size
sheet=Image.new('RGBA',(W*len(fr),H))
for i,f in enumerate(fr): sheet.paste(f,(i*W,0))
sheet.save(f'{d}/sheet_raw.png')
bg=Image.new('RGBA',sheet.size,(60,60,70,255)); bg.alpha_composite(sheet)
bg.resize((sheet.width*4,sheet.height*4),Image.NEAREST).save(f'previews/_raw_{name}_x4.png')
print(name, [f.size for f in fr][:2], [f.getbbox() for f in fr])
with open(f'{d}/job.json','w') as fh: json.dump({'job_id':job,'frames':n},fh)
