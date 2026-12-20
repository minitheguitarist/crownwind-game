import base64, json
def b64(p): return 'data:image/png;base64,'+base64.b64encode(open(p,'rb').read()).decode()
data={
 'prince':{'after':b64('work/sheet_review.png'),'before':b64('work/sheet_original.png'),
   'anims':{'run':{'frames':list(range(0,8)),'dur':[83]*8,'bdur':[83]*8,'loop':True},
            'jump':{'frames':list(range(8,12)),'dur':[90,60,100,140],'bdur':[100]*4,'loop':False},
            'fall':{'frames':list(range(12,16)),'dur':[100]*4,'bdur':[125]*4,'loop':True}}},
 'princess':{'after':b64('work/princess_sheet_review.png'),'before':b64('work/princess_sheet_original.png'),
   'anims':{'walk':{'frames':list(range(0,6)),'dur':[111]*6,'bdur':[111]*6,'loop':True},
            'wind_idle':{'frames':list(range(6,12)),'dur':[143]*6,'bdur':[143]*6,'loop':True},
            'reaction':{'frames':list(range(12,16)),'dur':[143]*4,'bdur':[143]*4,'loop':False}}}}
html=r'''<!doctype html><html lang="tr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Crownwind Animasyon Testi</title>
<style>
:root{--bg:#1e2129;--panel:#272b35;--ink:#e8e8ec;--mute:#9aa0ad;--acc:#e0b860;--sky:#4b5563;--ground:#6b5a44;--line:#e05a5a}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:14px/1.4 system-ui,sans-serif}
header{padding:12px 16px;border-bottom:1px solid #333}h1{font-size:17px;margin:0}
.wrap{padding:12px 16px;display:flex;flex-direction:column;gap:12px}
.bar{display:flex;flex-wrap:wrap;gap:8px;align-items:center;background:var(--panel);padding:10px;border-radius:8px}
button{background:#353a47;color:var(--ink);border:1px solid #454b5a;border-radius:6px;padding:6px 10px;cursor:pointer;font:inherit}
button.on{background:var(--acc);color:#1b1b1b;border-color:var(--acc)}
label{color:var(--mute);display:flex;gap:6px;align-items:center}
.stages{display:flex;flex-wrap:wrap;gap:12px}
.stage{background:var(--panel);border-radius:8px;padding:8px}
.stage h2{font-size:13px;margin:0 0 6px;color:var(--mute);font-weight:600}
canvas{image-rendering:pixelated;display:block;border-radius:4px;max-width:100%}
.info{color:var(--mute);font-size:12px;font-variant-numeric:tabular-nums}
</style></head><body>
<header><h1>Crownwind — prens &amp; prenses animasyon testi</h1></header>
<div class="wrap">
 <div class="bar" id="chars"></div>
 <div class="bar" id="anims"></div>
 <div class="bar">
  <label>Hız <input type="range" id="speed" min="0.25" max="2" step="0.25" value="1"><span id="speedv">1×</span></label>
  <label>Ölçek <input type="range" id="scale" min="2" max="6" step="1" value="3"><span id="scalev">3×</span></label>
  <label><input type="checkbox" id="cmp" checked> Önce / sonra yan yana</label>
  <label><input type="checkbox" id="scroll"> Kayan zemin (ayak kayma testi)</label>
  <label><input type="checkbox" id="pivot" checked> Zemin çizgisi</label>
  <button id="pause">Duraklat</button><button id="step">Kare ›</button>
 </div>
 <div class="stages" id="stages"></div>
 <div class="info" id="info"></div>
</div>
<script>
const DATA=__DATA__;
const SEQ={prince:{label:'Zıplama testi (yay + iniş)'}};
let ch="prince", an="run", paused=false, speed=1, scale=3, t0=performance.now();
const imgs={};
for(const c in DATA){imgs[c]={};for(const k of ['before','after']){const im=new Image();im.src=DATA[c][k];imgs[c][k]=im;}}
const $=id=>document.getElementById(id);
function btns(){
 $('chars').innerHTML='';
 for(const c of ['prince','princess']){const b=document.createElement('button');b.textContent=c==='prince'?'Prens':'Prenses';b.className=c===ch?'on':'';b.onclick=()=>{ch=c;an=Object.keys(DATA[c].anims)[0];reset();};$('chars').appendChild(b);}
 $('anims').innerHTML='';
 const list=[...Object.keys(DATA[ch].anims)]; if(ch==='prince') list.push('jumptest');
 for(const a of list){const b=document.createElement('button');b.textContent=a==='jumptest'?SEQ.prince.label:a;b.className=a===an?'on':'';b.onclick=()=>{an=a;reset();};$('anims').appendChild(b);}
 build();
}
let stages=[];
function build(){
 $('stages').innerHTML=''; stages=[];
 const which=$('cmp').checked?['before','after']:['after'];
 for(const w of which){
  const d=document.createElement('div');d.className='stage';
  const h=document.createElement('h2');h.textContent=w==='before'?'ÖNCE (atlas)':'SONRA (onaylı review)';
  const cv=document.createElement('canvas');
  const H=an==='jumptest'?150:110; cv.width=150*scale; cv.height=H*scale;
  d.append(h,cv);$('stages').appendChild(d);stages.push({w,cv,ctx:cv.getContext('2d')});
 }
}
function reset(){t0=performance.now();acc=0;stepIdx=0;btns();}
// timeline helpers
function seqFor(w){
 const A=DATA[ch].anims;
 if(an!=='jumptest'){const a=A[an];return a.frames.map((f,i)=>({f,d:(w==='before'?a.bdur:a.dur)[i],y:0}));}
 // jump test: idle-ish run frame 0 hold, jump frames, airborne fall loop, landing on run contact
 const j=A.jump, fl=A.fall, r=A.run, D=w==='before'?'bdur':'dur';
 const s=[];
 s.push({f:r.frames[0],d:300,ph:'ground'});
 j.frames.forEach((f,i)=>s.push({f,d:j[D][i],ph:i<2?'ground':'air'}));
 for(let k=0;k<2;k++) fl.frames.forEach((f,i)=>s.push({f,d:fl[D][i],ph:'air'}));
 s.push({f:j.frames[0],d:120,ph:'ground'}); // landing squash re-uses anticipation
 s.push({f:r.frames[0],d:300,ph:'ground'});
 // arc: air segments follow a parabola peaking at apex
 const airIdx=s.map((e,i)=>e.ph==='air'?i:-1).filter(i=>i>=0);
 const tot=airIdx.reduce((a,i)=>a+s[i].d,0); let acc=0;
 for(const i of airIdx){const mid=acc+s[i].d/2;const u=mid/tot;s[i].y=Math.round(4*36*u*(1-u));acc+=s[i].d;}
 s.forEach(e=>{if(e.y===undefined)e.y=0;});
 return s;
}
let acc=0, stepIdx=0, last=performance.now();
function frameAt(seq,tms){
 const total=seq.reduce((a,e)=>a+e.d,0);
 const loop=an==='jumptest'||DATA[ch].anims[an]?.loop;
 let t=loop?tms%total:Math.min(tms,total-1);
 if(!loop&&tms>total+600){t0=performance.now();acc=0;}
 for(let i=0;i<seq.length;i++){if(t<seq[i].d)return [i,seq[i]];t-=seq[i].d;}
 return [seq.length-1,seq[seq.length-1]];
}
function draw(now){
 const dt=now-last;last=now; if(!paused) acc+=dt*speed;
 for(const st of stages){
  const seq=seqFor(st.w); const [i,e]=paused&&stepIdx!==null?[stepIdx%seq.length,seq[stepIdx%seq.length]]:frameAt(seq,acc);
  const c=st.ctx, S=scale, W=st.cv.width, Hh=st.cv.height; c.imageSmoothingEnabled=false;
  c.fillStyle='#4b5563';c.fillRect(0,0,W,Hh);
  const groundY=Hh-10*S;
  // ground tiles (scroll to test foot sliding: ~ prince run 6px/frame@12fps, princess 4px/frame@9fps)
  const pxPerSec=$('scroll').checked?(ch==='prince'?(an==='run'?72:0):(an==='walk'?36:0)):0;
  const off=((acc/1000)*pxPerSec)%16;
  c.fillStyle='#6b5a44';c.fillRect(0,groundY,W,Hh-groundY);
  c.fillStyle='#7d6a50';for(let x=-16;x<W/S+16;x+=16){c.fillRect(Math.round((x-off)*S),groundY,8*S,2*S);}
  if($('pivot').checked){c.fillStyle='#e05a5a';c.fillRect(0,groundY-1,W,1);}
  const im=imgs[ch][st.w]; const sx=e.f*64;
  const dx=Math.round((W/S-64)/2)*S, dy=groundY-88*S-(e.y||0)*S;
  if(im.complete) c.drawImage(im,sx,0,64,96,dx,dy,64*S,96*S);
  c.fillStyle='#e8e8ec';c.font=(10+S)+'px system-ui';c.fillText(`kare ${i+1}/${seq.length} · ${e.d}ms`,6,14+S);
 }
 $('info').textContent=`${ch==='prince'?'Prens':'Prenses'} · ${an} · hız ${speed}× · ${paused?'duraklatıldı':'oynuyor'} · kayan zemin hızı ≈ ${ch==='prince'?'72':'36'} px/s (1x, tahmini oyun hızı)`;
 requestAnimationFrame(draw);
}
$('speed').oninput=e=>{speed=+e.target.value;$('speedv').textContent=speed+'×';};
$('scale').oninput=e=>{scale=+e.target.value;$('scalev').textContent=scale+'×';build();};
$('cmp').onchange=build;
$('pause').onclick=()=>{paused=!paused;$('pause').textContent=paused?'Oynat':'Duraklat';if(paused){const seq=seqFor('after');stepIdx=frameAt(seq,acc)[0];}};
$('step').onclick=()=>{if(!paused){paused=true;$('pause').textContent='Oynat';stepIdx=0;}else stepIdx++;};
btns();requestAnimationFrame(draw);
</script></body></html>'''
open('exports/animation_player.html','w').write(html.replace('__DATA__',json.dumps(data)))
import os; print(os.path.getsize('exports/animation_player.html'),'bytes')
