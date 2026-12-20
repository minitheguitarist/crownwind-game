"""Spike playback page: idle + walk of the new layered prince, next to the reference master."""
import base64, json, io
from PIL import Image
names=[f'idle_{k}' for k in range(4)]+[f'run_{k}' for k in range(6)]+[f'jump_{k}' for k in range(3)]+[f'fall_{k}' for k in range(2)]
sheet=Image.new('RGBA',(64*len(names),96),(0,0,0,0))
for i,n in enumerate(names): sheet.paste(Image.open(f'work/sprites/out/prince/{n}.png'),(i*64,0))
sheet.save('work/sprites/out/prince_sheet.png')
def b64(im):
    buf=io.BytesIO(); im.save(buf,'PNG'); return 'data:image/png;base64,'+base64.b64encode(buf.getvalue()).decode()
ref=Image.open('input/refs/design_study.webp').convert('RGB').crop((40,130,252,445))
data={'sheet':b64(sheet),'ref':b64(ref),
      'anims':{'idle':{'frames':[0,1,2,3],'dur':[200,200,200,200]},
               'run':{'frames':[4,5,6,7,8,9],'dur':[83]*6},'jumpfall':{'frames':[0,10,11,12,12,13,14,13,14,0],'dur':[300,120,90,140,140,125,125,125,125,500],'air':[0,0,6,16,20,18,12,7,3,0]}}}
html=r'''<!doctype html><html lang="tr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Prens Hızlı Yürüme</title>
<style>
:root{--bg:#1e2129;--panel:#272b35;--ink:#e8e8ec;--mute:#9aa0ad;--acc:#e0b860}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:14px/1.45 system-ui,sans-serif}
header{padding:12px 16px;border-bottom:1px solid #333}h1{font-size:17px;margin:0}p.sub{margin:4px 0 0;color:var(--mute);font-size:13px}
.wrap{padding:12px 16px;display:flex;flex-direction:column;gap:12px}
.bar{display:flex;flex-wrap:wrap;gap:8px;align-items:center;background:var(--panel);padding:10px;border-radius:8px}
button{background:#353a47;color:var(--ink);border:1px solid #454b5a;border-radius:6px;padding:6px 10px;cursor:pointer;font:inherit}
button.on{background:var(--acc);color:#1b1b1b;border-color:var(--acc)}
label{color:var(--mute);display:flex;gap:6px;align-items:center}
.row{display:flex;flex-wrap:wrap;gap:12px}
.card{background:var(--panel);border-radius:8px;padding:8px}.card h2{font-size:13px;margin:0 0 6px;color:var(--mute);font-weight:600}
canvas,img{image-rendering:pixelated;display:block;border-radius:4px;max-width:100%}
</style></head><body>
<header><h1>Prens — bekleme + hızlı yürüme (run)</h1>
<p class="sub">Görev 3: zıplama (hazırlık, kalkış, tepe) ve düşüş (2 kare döngü). 'Zıplama + düşüş' sekmesi bekleme → zıplama → düşüş → inişi bir yay üzerinde oynatır.</p></header>
<div class="wrap">
 <div class="bar" id="anims"></div>
 <div class="bar">
  <label>Hız <input type="range" id="speed" min="0.25" max="2" step="0.25" value="1"><span id="sv">1×</span></label>
  <label>Ölçek <input type="range" id="scale" min="1" max="6" step="1" value="4"><span id="scv">4×</span></label>
  <label>Zemin hızı <select id="gs"><option value="260">Oyundaki hız: 260 px/s (kayar)</option><option value="60" selected>Kaymasız hız: 60 px/s</option><option value="0">Duran zemin</option></select></label>
  <button id="pause">Duraklat</button><button id="step">Kare ›</button>
 </div>
 <div class="row">
  <div class="card"><h2>Oyun içi (canlı)</h2><canvas id="cv"></canvas></div>
  <div class="card"><h2>1× gerçek boyut</h2><canvas id="cv1"></canvas></div>
  <div class="card"><h2>Referans tasarım</h2><img id="ref" alt="Prens referans tasarımı" style="width:212px"></div>
 </div>
</div>
<script>
const D=__DATA__;
const sheet=new Image(); sheet.src=D.sheet; document.getElementById('ref').src=D.ref;
let an='run',paused=false,speed=1,scale=4,acc=0,last=performance.now(),stepIdx=0;
const $=id=>document.getElementById(id);
function btns(){$('anims').innerHTML='';for(const a of Object.keys(D.anims)){const b=document.createElement('button');b.textContent={idle:'Bekleme (idle)',run:'Hızlı yürüme (run)',jumpfall:'Zıplama + düşüş (yay)'}[a];b.className=a===an?'on':'';b.onclick=()=>{an=a;acc=0;btns();};$('anims').appendChild(b);}}
function size(){const c=$('cv');c.width=150*scale;c.height=130*scale;const c1=$('cv1');c1.width=150;c1.height=130;}
function frameAt(t){const A=D.anims[an];const tot=A.dur.reduce((a,b)=>a+b,0);t%=tot;for(let i=0;i<A.dur.length;i++){if(t<A.dur[i])return i;t-=A.dur[i];}return 0;}
function paint(c,S,i){const x=c.getContext('2d');x.imageSmoothingEnabled=false;const W=c.width,H=c.height;
 x.fillStyle='#5b6b78';x.fillRect(0,0,W,H);const gy=H-12*S;
 const gsv=+$('gs').value; const off=an==='run'?((acc/1000)*gsv)%16:0;
 x.fillStyle='#5a4a36';x.fillRect(0,gy,W,H-gy);x.fillStyle='#6f5c42';
 for(let k=-16;k<W/S+16;k+=16)x.fillRect(Math.round((k-off)*S),gy,8*S,2*S);
 const f=D.anims[an].frames[i];const air=(D.anims[an].air||[])[i]||0;const dx=Math.round((W/S-64)/2)*S, dy=gy-88*S-air*S;
 if(sheet.complete)x.drawImage(sheet,f*64,0,64,96,dx,dy,64*S,96*S);
 if(S>1){x.fillStyle='#e8e8ec';x.font=(10+S)+'px system-ui';x.fillText('kare '+(i+1)+'/'+D.anims[an].frames.length+' · '+D.anims[an].dur[i]+'ms',6,14+S);}}
function draw(now){const dt=now-last;last=now;if(!paused)acc+=dt*speed;
 const i=paused?stepIdx%D.anims[an].frames.length:frameAt(acc);paint($('cv'),scale,i);paint($('cv1'),1,i);requestAnimationFrame(draw);}
$('speed').oninput=e=>{speed=+e.target.value;$('sv').textContent=speed+'×';};
$('scale').oninput=e=>{scale=+e.target.value;$('scv').textContent=scale+'×';size();};
$('pause').onclick=()=>{paused=!paused;$('pause').textContent=paused?'Oynat':'Duraklat';stepIdx=frameAt(acc);};
$('step').onclick=()=>{if(!paused){paused=true;$('pause').textContent='Oynat';stepIdx=frameAt(acc);}else stepIdx++;};
btns();size();requestAnimationFrame(draw);
</script></body></html>'''
open('exports/prince_player.html','w').write(html.replace('__DATA__',json.dumps(data)))
print('ok')
