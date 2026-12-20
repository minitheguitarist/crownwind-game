# PixelLab ham karelerinden oyun-ici sprite sheet, GIF, JSON ve Aseprite dosyalari uretir.
# Hucre 96x96, pivot (48,88). Zemine basan karelerde ayak tabani y=88'e hizalanir.
import json, os, subprocess
from PIL import Image
RAW='work/pixellab/raw'; CELL=96; PIVOT=(48,88)
ASE='/home/smurat/Tools/aseprite/build/bin/aseprite'
# (kaynak klasor, kare indeksi, dikey kaydirma)
SPEC={
 'prince':{
  'idle':   dict(fps=6, loop=True,  src=[('prince_idle_v2_pmm',i,0) for i in range(4)], job='aac8db7f-9ccc-4e2b-9cba-d93bc566517f', tool='animate_image_pixminimax'),
  'run':    dict(fps=12,loop=True,  src=[('prince_run_v4_loop',i,(-2 if i in (5,6,7) else 0)) for i in range(8)], job='adc4e8f5-f5d9-4f29-bcf4-467c9dd694c4', tool='animate_image_pixminimax'),
  'jump':   dict(fps=12,loop=False, src=[('prince_jump_v1',i,(0 if i<3 else -2)) for i in (1,2,3,4,5)], job='97baf941-0ad6-486a-be42-7bfeefc4dc63', tool='animate_image_pixminimax'),
  'air':    dict(fps=6, loop=True,  src=[('prince_jump_v1',i,-2) for i in (6,7)], job='97baf941-0ad6-486a-be42-7bfeefc4dc63', tool='animate_image_pixminimax'),
  'fall':   dict(fps=10,loop=True,  src=[('prince_fall_v2_loop',i,-3) for i in range(4)], job='a9287831-4cd4-4554-a4f8-87aeee432611', tool='animate_image_pixminimax'),
  'landing':dict(fps=12,loop=False, src=[('prince_land_v1',1,-1),('prince_land_v1',2,-1),('prince_land_v1',3,-1),('prince_land_v1',4,0)], job='262516f7-8cf9-4f08-8ea5-d8de1d08f014', tool='animate_image_pixminimax'),
 },
 'princess':{
  'idle':   dict(fps=6, loop=True,  src=[('princess_idle_v1_pmm',i,0) for i in range(4)], job='66827fb0-c599-4081-8e80-c728594f626c', tool='animate_image_pixminimax'),
  'run':    dict(fps=12,loop=True,  src=[('princess_run_v2_loop',i,(-2 if i in (5,6) else 0)) for i in range(8)], job='8a294bec-6d61-4ad4-9b8c-4b12448747cd', tool='animate_image_pixminimax'),
  'jump':   dict(fps=12,loop=False, src=[('princess_jump_v1',1,0),('princess_jump_v1',2,0),('princess_jump_v1',3,-3),('princess_jump_v1',4,-3),('princess_jump_v1',5,-3)], job='15ecfb74-d3fa-44fc-9454-1567db2b2407', tool='animate_image_pixminimax'),
  'air':    dict(fps=6, loop=True,  src=[('princess_jump_v1',i,-3) for i in (6,7)], job='15ecfb74-d3fa-44fc-9454-1567db2b2407', tool='animate_image_pixminimax'),
  'fall':   dict(fps=8, loop=True,  src=[('princess_fall_v1',i,-5) for i in (2,3,4)], job='188d33f4-a8c2-45c5-95dc-ac718a5a5c28', tool='animate_image_pixminimax'),
  'landing':dict(fps=12,loop=False, src=[('princess_land_v1',1,-5),('princess_land_v1',2,-5),('princess_land_v1',3,-4),('princess_land_v1',4,0)], job='43084762-ccc1-4d32-82b2-82fd93cdf241', tool='animate_image_pixminimax'),
 }}
def shifted(im,dy):
    c=Image.new('RGBA',im.size,(0,0,0,0)); c.paste(im,(0,dy),im); return c
summary={}
for ch,anims in SPEC.items():
    od=f'exports/{ch}'; fd=f'work/frames/{ch}'; os.makedirs(fd,exist_ok=True)
    meta={'schema_version':1,'character_id':f'{ch}_pixellab_v1','anchor':f'exports/{ch}/CROWN_{ch.upper()}_ANCHOR_V1.png',
          'frame_width':CELL,'frame_height':CELL,'pivot':{'x':PIVOT[0],'y':PIVOT[1]},'facing':'right','animations':{}}
    for name,s in anims.items():
        frames=[]
        for (d,i,dy) in s['src']:
            im=Image.open(f'{RAW}/{d}/f{i:02d}.png').convert('RGBA'); frames.append(shifted(im,dy))
        sheet=Image.new('RGBA',(CELL*len(frames),CELL),(0,0,0,0))
        paths=[]
        for k,f in enumerate(frames):
            sheet.paste(f,(k*CELL,0)); p=f'{fd}/{ch}_{name}_{k:02d}.png'; f.save(p); paths.append(p)
        sheet.save(f'{od}/{ch}_{name}.png')
        dur=int(round(1000/s['fps']))
        # GIF onizleme: koyu zemin, 3x, gercek hiz
        gf=[]
        for f in frames:
            b=Image.new('RGBA',f.size,(58,60,72,255)); b.alpha_composite(f)
            for x in range(0,CELL): b.putpixel((x,PIVOT[1]),(90,94,110,255)) if b.getpixel((x,PIVOT[1]))==(58,60,72,255) else None
            gf.append(b.convert('RGB').resize((CELL*3,CELL*3),Image.NEAREST))
        gf[0].save(f'previews/{ch}_{name}.gif',save_all=True,append_images=gf[1:],duration=dur,loop=0)
        # Aseprite kaynak
        ase=f'work/aseprite/{ch}_{name}.aseprite'; os.makedirs('work/aseprite',exist_ok=True)
        r=subprocess.run([ASE,'-b',*paths,'--save-as',ase],capture_output=True,text=True)
        bottoms=[f.getbbox()[3]-1 for f in frames]
        meta['animations'][name]={'sheet':f'exports/{ch}/{ch}_{name}.png','frame_count':len(frames),'fps':s['fps'],
            'frame_duration_ms':dur,'loop':s['loop'],'foot_bottom_y':bottoms,
            'source':{'tool':s['tool'],'pixellab_job_id':s['job'],'raw_frames':[f'{d}/f{i:02d}' for d,i,_ in s['src']],'y_offsets':[dy for *_,dy in s['src']]},
            'aseprite':ase if os.path.exists(ase) else None}
        summary[f'{ch}_{name}']=(len(frames),bottoms,r.returncode)
    meta['animations']['fall']['note']='Havada dongu. Ayak tabani kesilmeyi onlemek icin pivotun 0-3 px altinda olabilir; motor havadaki karede pivotu fizik konumuna baglar.'
    json.dump(meta,open(f'{od}/{ch}_animations.json','w'),indent=2,ensure_ascii=False)
for k,v in summary.items(): print(k,v)
