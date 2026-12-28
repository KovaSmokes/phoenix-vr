// The picture of a Puffco while it heats up: only the parts with real lights glow, in the colors of the light that is on.
// It moves only during a session, or after somebody presses Play. Nothing runs the rest of the time.
const HEATS = [['rise', 'Fill up', 'The color climbs as it gets hotter'], ['lamps', 'Real lights', 'The lights get brighter, nothing else'], ['embers', 'Embers', 'Small sparks float up around it'], ['pulse', 'Pulse', 'The lights breathe, faster when hotter'], ['comet', 'Comet', 'A bright spot runs through the lights'], ['flame', 'Flame', 'Flames flicker and rise with the heat'], ['none', 'None', 'The picture stays still']];
PX.css(`.pkheat{display:flex;flex-wrap:wrap;align-items:center;gap:20px 40px;margin-top:10px;padding:24px 28px 18px;border:1px solid var(--line);border-radius:16px;background:var(--panel)}.pkheat>.grow{flex:1 1 300px}`);
const HeatRig = (() => {
// Where each shape lights up, in the dots of its picture. glass: see-through part. spots: the real lamps.
const SHAPES={
 // A Peak Pro only lights up inside the glass and on the strip at the bottom. dark is the coil with its cap: it stays unlit, and the glow of the glass passes behind it.
 peak:{only:true,span:[10,111],glass:'M0 0H82V185.300L75 186.700 69 188.100 63 189.500 57 191.500 51 193.700 45 196 39 198.500 33 201.200 27 204.300 21 207.300 15 210.700 11 213 8.500 215L0 215.500Z',from:215,lines:[],spots:['M10.900 324.600L12.500 325.300 14.500 326.100 16.500 326.800 20.500 327.600 30.500 329Q45 330.900 60.500 330.900T90.500 329.100L100.500 327.700 104.500 326.800 106.500 326.100 108.500 325.400 110.700 324.500Q110 326.800 108.500 328.300L106.500 329.500 104.500 330.400 100.500 331.600 90.500 333.600Q75 335.400 60.500 335.400T30.500 333.400L20.500 331.400 16.500 330.300 14.500 329.400 12.500 328.100Q11.400 326.800 10.900 324.600Z'],dark:'M79 143H84V129H113V143L128 147V166L121 173V198L100 201 80 198 78 194V186L78.200 185.800 77.400 182 77.700 178 77.200 174 75.900 171.500 75.800 168 75.200 162 74.900 156 76 152 78 149 78.200 146 78.600 143Z',mouth:[39,5],drift:0},
 // A New Proxy has one light: the ring. Its pipe, body and charging port have none.
 core:{ring:[35,172],lines:[],spots:['M37 135.6C37.5 135.77 38.0 135.93 38.5 136.1C39.8 136.56 41.2 137.26 42.5 137.5C48.5 138.56 54.5 139.53 60.5 140C73.8 141.03 87.2 141.83 100.5 142C113.8 142.17 127.2 141.86 140.5 141C147.8 140.53 155.2 139.13 162.5 138C163.8 137.79 165.2 137.41 166.5 137C167.7 136.64 168.8 136.13 170 135.7L171.7 140.8C170.0 141.40 168.2 142.09 166.5 142.6C165.2 142.99 163.8 143.33 162.5 143.5C155.2 144.46 147.8 145.57 140.5 146C127.2 146.77 113.8 147.23 100.5 147.1C87.2 146.97 73.8 146.14 60.5 145.2C54.5 144.78 48.5 143.87 42.5 143C41.2 142.81 39.8 142.40 38.5 142C37.4 141.66 36.2 141.20 35.1 140.8Z'],mouth:[12,17],drift:-.5},
 pipe:{ring:[228.500,336.500],lines:[],spots:['M230 154.6C233.5 155.97 237.0 157.74 240.5 158.7C247.2 160.54 253.8 161.77 260.5 163C268.8 164.54 277.2 165.98 285.5 167C293.8 168.02 302.2 168.73 310.5 169.1C317.2 169.40 323.8 169.24 330.5 169C332.2 168.94 333.8 168.47 335.5 168.2L336.2 172.4C334.3 172.60 332.4 172.94 330.5 173C323.8 173.21 317.2 173.48 310.5 173.2C302.2 172.85 293.8 172.12 285.5 171.1C277.2 170.08 268.8 168.58 260.5 167.1C253.8 165.91 247.2 164.77 240.5 163.1C237.2 162.27 233.8 160.83 230.5 159.6C229.9 159.37 229.2 159.00 228.6 158.7Z'],mouth:[12,12],drift:-.5}};
// How far right of the usual place the coil is drawn, in picture dots.
const COIL={Opal:.9,Indiglow:1,Daybreak:.7,Desert:.5,Plasma:.3,Flourish:.2,Storm:.2,Pearl:.2,Glacier:.2};
// The size a picture has to have for these places to fit. Any other picture, like a person's own photo, only gets a glow around it.
const SIZES={peak:[130,340],core:[194,406],pipe:[351,416]};
const shapeOf=(n)=>!n?'':RIGPX[n]?(/Core$|^ProxyPine$/.test(n)?'core':'pipe'):'peak';
const fits=(n,im)=>{const s=SIZES[shapeOf(n)];return !!s&&Math.abs(im.width-s[0])<2&&Math.abs(im.height-s[1])<2;};
const PAD=64;const mk=(w,h)=>{const c=document.createElement('canvas');c.width=w;c.height=h;return c;};
// The 20 lamps right now, the same sum the light preview uses. Each is a color and how bright it is.
const lamps=(g,s,t)=>{const N=s.length;const p=PART.includes(g.style);const n=20;return Array.from({length:n},(_,i)=>{let a=1,at;
 if(g.style==='Steady')at=0;else if(p){const q=Math.sin(i*1.7+t*.23)+Math.sin(i*.6-t*.17+2);at=((q+2)/4)*N*.999;a=g.style==='Confetti'?(Math.sin(i*7.3+t*.9)>.1?1:g.glow/100):.55+.45*Math.sin(i*.8+t*.13)*(1-g.glow/200);}
 else{at=(g.back?N*1e4-t:t)+(g.each[i]/100)*N;if(g.anim===7||g.anim===21)at+=(i/n)*N;if(g.anim===6)at+=(i/n)*N*.5;if(g.anim===5)a=.12+.88*(.5-.5*Math.cos((t/5)*Math.PI));if(g.anim===21)at-=t*.6;}
 const c=RG(s[((Math.floor(at)%N)+N)%N]);const m=Math.max(...c);a*=(.12+.88*(g.bright/255))*(m/255);return m?[c.map((v)=>v/m*255),a]:[[0,0,0],0];});};
// Colors ease from one step to the next, so a quick light never flickers the whole picture.
const ease=(old,now,k)=>!old?now:now.map(([c,a],i)=>{const [d,b]=old[i];const f=b+(a-b)*k;return [f<.004?c:c.map((v,j)=>(d[j]*b*(1-k)+v*a*k)/((b*(1-k)+a*k)||1)),f];});
// A light that is dark most of the time still shows how hot it is, with a steady glow in its color.
const steady=(L,s)=>{let m=[0,0,0],n=0;s.map(RG).forEach((c)=>{const q=Math.max(...c)/255;if(q>.06){m=m.map((v,i)=>v+c[i]);n+=q;}});m=n?m.map((v)=>v/n):[255,255,255];return L.map(([c,a])=>a>=.5?[c,a]:[c.map((v,i)=>v*a*2+m[i]*(1-a*2)),.5]);};
const css=([c,a],m=1)=>`rgba(${c.map(Math.round).join()},${(a*m).toFixed(3)})`;
// pace: how fast it runs at each heat. rest: how fast when ready. at: brightness while heating. full: brightness when ready. Never more than three flashes a second.
const near=(d)=>d<0?Math.exp(-((d/.05)**2)):Math.exp(-d/.24);
const MORE={
 pulse:{pace:(h)=>6.283*(.3+h*1.1),rest:2.5,at:(p,t,h)=>{const w=(.5-.5*Math.cos(t))**1.4;return .1+h*.15+w*(.45+h*.3);},full:(p,t)=>.9+.1*Math.sin(t)},
 comet:{pace:(h)=>.3+h*.8,rest:.45,at:(p,t,h)=>{const d=(t%1)*1.4-p;return Math.min(1,.06+h*.34+Math.max(near(d),near(d+1.4)));},full:(p,t)=>{const d=(t%1)*1.4-p;return .8+.2*Math.max(near(d),near(d+1.4));}},
 flame:{pace:(h)=>.8+h*.7,rest:1.1,at:(p,t,h)=>(.3+h*.55)*(.78+.16*Math.sin(p*17+t*4.1)+.14*Math.sin(p*31-t*6.3)),full:(p,t)=>.88+.07*Math.sin(p*17+t*4.1)+.05*Math.sin(p*31-t*6.3)}};
class Pic{
 // k: how many screen dots one dot of the picture takes.
 constructor(im,name,k){const own=!fits(name,im);if(own){const f=340/Math.max(im.width,im.height);const c=mk(Math.round(im.width*f),Math.round(im.height*f));const q=c.getContext('2d');q.imageSmoothingQuality='high';q.drawImage(im,0,0,c.width,c.height);k/=f;im=c;}
  const w0=im.width,h0=im.height;const sh=this.sh=own?{photo:true,from:h0,spots:[],mouth:[w0/2,4],drift:0}:SHAPES[shapeOf(name)];this.k=k;this.w=Math.round((w0+PAD*2)*k);this.h=Math.round((h0+PAD*1.9)*k);this.ox=PAD;this.oy=PAD*1.35;
  this.c=mk(this.w,this.h);this.x=this.c.getContext('2d');this.t1=mk(this.w,this.h);this.y=this.t1.getContext('2d');
  const layer=(fn,blur)=>{const a=mk(this.w,this.h),q=a.getContext('2d');q.setTransform(k,0,0,k,this.ox*k,this.oy*k);fn(q);if(!blur)return a;const b=mk(this.w,this.h),z=b.getContext('2d');z.filter=`blur(${blur*k}px)`;z.drawImage(a,0,0);return b;};
  const pic=(q)=>{q.imageSmoothingQuality='high';q.drawImage(im,0,0);};this.pic=layer(pic);
  if(own){this.halo=layer(pic,13);this.rim=layer(pic,5);}else{const lit=(q)=>sh.spots.forEach((d)=>{q.fillStyle='#fff';q.fill(new Path2D(d));});this.lit=layer(lit);this.litglow=layer(lit,7);}
  if(sh.glass){this.glass=layer((q)=>{pic(q);q.globalCompositeOperation='destination-in';q.fill(new Path2D(sh.glass));});const all=(q)=>q.drawImage(this.glass,-this.ox,-this.oy,this.w/k,this.h/k);this.halo=layer(all,13);this.rim=layer(all,5);
   const cut=layer((q)=>{q.translate(COIL[name]||0,0);q.fill(new Path2D(sh.dark));});for(const m of [this.glass,this.lit]){const q=m.getContext('2d');q.setTransform(1,0,0,1,0,0);q.globalCompositeOperation='destination-out';q.drawImage(cut,0,0);q.globalCompositeOperation='source-over';}}
  this.bits=Array.from({length:22},(_,i)=>({s:(i*.618)%1,v:.55+((i*.37)%1)*.6,r:1.3+((i*.71)%1)*2.2,l:i%20}));}
 // Colors a mask. up: colors run from bottom to top, otherwise from side to side. level: how far the light has risen.
 tint(mask,L,up,a,level){const y=this.y;y.globalCompositeOperation='source-over';y.globalAlpha=1;y.clearRect(0,0,this.w,this.h);const b=this.sh.from?(this.oy+this.sh.from)*this.k:this.h-PAD*.5*this.k,t=this.oy*this.k;const R=this.sh.ring,l=(this.ox+(R?R[0]:0))*this.k,e2=R?(this.ox+R[1])*this.k:this.w-this.ox*this.k;const g=up?y.createLinearGradient(0,b,0,t):y.createLinearGradient(l,0,e2,0);const n=up?9:19;for(let i=0;i<=n;i++)g.addColorStop(i/n,css(L[Math.round(i/n*19)]));y.fillStyle=g;y.fillRect(0,0,this.w,this.h);y.globalCompositeOperation='destination-in';
  if(level!==undefined){const m=up?y.createLinearGradient(0,b,0,t):y.createLinearGradient(l,0,e2,0);const e=level*1.18;m.addColorStop(0,'#000');m.addColorStop(Math.min(1,Math.max(0,e-.18)),'#000');m.addColorStop(Math.min(1,Math.max(.001,e)),e>=1.17?'#000':'transparent');if(e<=0)return null;y.fillStyle=m;y.fillRect(0,0,this.w,this.h);}
  y.drawImage(mask,0,0);y.globalAlpha=1;this.alpha=a;return this.t1;}
 put(op,a){const x=this.x;x.globalCompositeOperation=op;x.globalAlpha=Math.min(1,a);x.drawImage(this.t1,0,0);x.globalCompositeOperation='source-over';x.globalAlpha=1;}
 // Q: the lamps as they are. L: the same with a steady glow. heat and ready: 0 to 1. how: one of HEATS.
 draw(Q,heat,ready,how,now,L){const {x,k}=this;x.clearRect(0,0,this.w,this.h);const on=Math.min(1,heat*5);const beat=ready*(.5+.5*Math.sin(now*2.6));
  if(MORE[how]){this.more(heat,ready,how,now,L,on);return;}
  if(this.sh.ring){this.ring(how==='lamps'?Q:L,heat,ready,how,now,L,on,beat);return;}
  if(on>0){if(how!=='lamps'){this.tint(this.halo,L,true,1,how==='rise'?heat:undefined);this.put('source-over',(how==='rise'?.62:.25+heat*.5)*on+beat*.3);}else{this.tint(this.rim,L,true,1);this.put('source-over',.1+heat*.12+beat*.14);}}
  if(how==='embers'&&on>0)this.sparks(L,heat,ready,now);
  if(on>0&&this.lit){this.tint(this.litglow,Q,false,1);this.put('lighter',on*(.6+heat*.4)+beat*.2);}
  x.drawImage(this.pic,0,0);
  if(on>0){if(how==='rise'){if(this.glass&&this.tint(this.glass,L,true,1,heat)){this.put('multiply',.7);this.put('source-over',.5);this.put('lighter',beat*.14);}}
   else if(this.glass){this.tint(this.glass,L,true,1);{const q=(how==='lamps'?.5:.7)*heat;this.put('multiply',q*.8);this.put('source-over',q*.45+beat*.08);}}
   if(this.lit){this.tint(this.lit,Q,false,1);this.put('source-over',on);this.put('lighter',on*.25+beat*.3);}}
  if(ready>0)this.vapor(L,ready,now);}
 // Pulse, comet and flame: how bright each spot of a light is, p 0 to 1 along it.
 more(heat,ready,how,now,L,on){const x=this.x;const dt=Math.min(.12,Math.max(0,now-(this.was??now)));this.was=now;const m=MORE[how];this.ph=(this.ph||0)+dt*(m.pace(heat)*(1-ready)+m.rest*ready);const ph=this.ph;
  const f=(p)=>Math.min(1,Math.max(0,m.at(p,ph,heat)*(1-ready)+m.full(p,ph)*ready));const tip=how==='flame'?(p)=>Math.min(1,Math.max(0,(heat*1.1-p)*4))*(.8+.2*Math.sin(ph*5)):f;
  if(on>0){if(this.halo){this.tint(this.halo,L,true,1);this.shape(true,tip);this.put('source-over',.6*on);}if(this.lit){this.tint(this.litglow,L,false,1);this.shape(false,f);this.put('lighter',on);}}
  x.drawImage(this.pic,0,0);
  if(on>0){if(this.glass){this.tint(this.glass,L,true,1);if(how==='flame')this.flames(heat,ready,ph);else this.shape(true,f);this.put('multiply',.7*on);this.put('source-over',.5*on);}
   if(this.lit){this.tint(this.lit,L,false,1);this.shape(false,f);this.put('source-over',on);this.put('lighter',on*.25);}}
  if(ready>0)this.vapor(L,ready,now);}
 // Keeps only as much of the colored mask as f says, along the glass (up) or along the strip or ring.
 shape(up,f){const {y,k,sh}=this;const R=sh.ring||sh.span;const g=up?y.createLinearGradient(0,(this.oy+sh.from)*k,0,this.oy*k):y.createLinearGradient((this.ox+R[0])*k,0,(this.ox+R[1])*k,0);for(let i=0;i<=28;i++)g.addColorStop(i/28,`rgba(0,0,0,${f(i/28).toFixed(3)})`);y.globalCompositeOperation='destination-in';y.fillStyle=g;y.fillRect(0,0,this.w,this.h);}
 // Flames inside the glass: tongues that lean, stretch and shrink, higher with the heat.
 flames(heat,ready,ph){const {k,sh}=this;if(!this.t2){this.t2=mk(this.w,this.h);this.z=this.t2.getContext('2d');}const z=this.z;z.setTransform(1,0,0,1,0,0);z.clearRect(0,0,this.w,this.h);z.setTransform(k,0,0,k,this.ox*k,this.oy*k);const B=sh.from+3;
  if(ready>0){z.fillStyle=`rgba(0,0,0,${.55*ready})`;z.fillRect(0,-4,90,B+8);}
  const lick=(i,n,big)=>{const s=i*2.4+big*1.7;const w=big?17:11;const X=6+(i+.5)/n*72;const H=(big?1.12:.72)*(26+heat*(B-26))*(.8+.13*Math.sin(ph*3.1+s)+.09*Math.sin(ph*5.3+s*1.7))*(1-Math.abs((i+.5)/n-.5)*.7);const q=H/B;const tx=X+(40-X)*q*.95+Math.sin(ph*2.7+s)*5*(1-q*.6),ty=B-H;const bend=Math.sin(ph*2.2+s*1.3)*6;
   const g=z.createLinearGradient(0,B,0,ty);g.addColorStop(0,'rgba(0,0,0,.95)');g.addColorStop(.55,`rgba(0,0,0,${big?.75:.6})`);g.addColorStop(1,'rgba(0,0,0,.12)');z.fillStyle=g;z.beginPath();z.moveTo(X-w,B+2);z.bezierCurveTo(X-w*1.15,B-H*.35,tx-w*.55+bend,B-H*.6,tx,ty);z.bezierCurveTo(tx+w*.55+bend,B-H*.6,X+w*1.15,B-H*.35,X+w,B+2);z.fill();};
  for(let i=0;i<4;i++)lick(i,4,1);for(let i=0;i<5;i++)lick(i,5,0);
  const y=this.y;y.globalCompositeOperation='destination-in';y.drawImage(this.t2,0,0);}
 // The ring alone: it fills from one end to the other, or gets brighter as it heats. Its glow passes behind the device.
 ring(Q,heat,ready,how,now,L,on,beat){const level=how==='rise'?heat:undefined,a=how==='rise'?on:on*(.35+.65*heat);
  if(how==='embers'&&on>0)this.sparks(L,heat,ready,now);
  if(on>0){this.tint(this.litglow,Q,false,1,level);this.put('lighter',a+beat*.2);}
  this.x.drawImage(this.pic,0,0);
  if(on>0){this.tint(this.lit,Q,false,1,level);this.put('source-over',a);this.put('lighter',a*.25+beat*.3);}
  if(ready>0)this.vapor(L,ready,now);}
 sparks(L,heat,ready,now){const {x,k}=this;const H=this.h/k;const W=this.w/k;x.save();x.scale(k,k);x.globalCompositeOperation='lighter';for(const b of this.bits){const p=(now*b.v*.3+b.s)%1;const side=b.l%2?1:-1;const X=W/2+side*(W/2-PAD*.72)*(1-.45*p)+Math.sin(now*1.3+b.l)*7;const Y=H-PAD*.6-p*(H-PAD*.7);const a=Math.sin(p*Math.PI)*heat*(.75+.25*ready);const [c,q]=L[b.l];const r=b.r*(1.2-p*.5);x.fillStyle=css([c,q],a*.25);x.beginPath();x.arc(X,Y,r*2.8,0,7);x.fill();x.fillStyle=css([c,q],a);x.beginPath();x.arc(X,Y,r,0,7);x.fill();}x.restore();}
 vapor(L,ready,now){if(this.quiet)return;const {x,k,sh}=this;const s=L.reduce((a,[c,q])=>a.map((v,i)=>v+c[i]*q/20),[0,0,0]);const c=s.map((v)=>Math.round(205+v*.2));x.save();x.scale(k,k);for(let i=0;i<7;i++){const p=(now*.24+i/7)%1;const X=this.ox+sh.mouth[0]+sh.drift*p*46+Math.sin(p*5+i*2)*7*p;const Y=this.oy+sh.mouth[1]-p*72;const r=5+p*17;const a=Math.sin(Math.min(1,p*1.25)*Math.PI)*.45*ready;const g=x.createRadialGradient(X,Y,0,X,Y,r);g.addColorStop(0,`rgba(${c},${a})`);g.addColorStop(1,`rgba(${c},0)`);x.fillStyle=g;x.fillRect(X-r,Y-r,r*2,r*2);}x.restore();}
}
const calm=matchMedia('(prefers-reduced-motion: reduce)');
// name, photo, h: like Rig. g: the light that is on. now: what the Puffco says, or nothing. play: a number that changes to show it once.
return class extends Component{
 constructor(p){super(p);this.heat=this.mid=0;this.ready=0;this.t=0;this.at=null;}
 componentDidMount(){this.wake();}
 componentDidUpdate(o){if(this.props.play!==o.play&&this.props.play){this.at=0;this.heat=this.mid=this.ready=0;}if(this.art!==this.src()||this.props.how==='none')this.rest();this.wake();}
 componentWillUnmount(){this.gone=true;this.rest();}
 src(){return this.props.photo||this.props.name||'?';}
 box(){const{h,name,photo}=this.props;const s=photo&&!/\?/.test(photo)&&SIZES[shapeOf(name)];return[Math.max(Math.round((h*112)/202),s?Math.round((h*s[0])/s[1]):0),h];}
 // How hot it is, 0 to 1, and whether it is ready.
 goal(){if(this.at!==null){const q=this.at;return q<5?[1-(1-q/5)**1.6,0]:q<8?[1,1]:[0,0];}const n=this.props.now;if(!n||!n.hot)return[0,0];const to=n.goal||this.props.goal||500;const f=n.f===null||n.f===undefined?null:Math.min(1,Math.max(.03,(n.f-75)/Math.max(50,to-75)));return n.is==='Heating up'?[Math.min(.97,f===null?.5:f),0]:n.is==='Cooling down'?[f===null?.3:f,0]:[1,1];}
 on(){return this.props.how!=='none'&&!!this.props.g&&(this.at!==null||!!(this.props.now&&this.props.now.hot));}
 wake(){if(this.run||!this.on())return;this.run=true;this.last=0;this.art=this.src();const mine=this.turn=(this.turn||0)+1;const{name,photo}=this.props;
  rigLoad(photo||'data:image/svg+xml,'+encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 120 120">${rigSvg(name,null,'heat')}</svg>`)).then((im)=>{if(this.gone||mine!==this.turn)return;const[w,h]=this.box();const s=photo?Math.min(w/im.width,h/im.height):Math.min(h,140)/im.width;const z=Math.min(2,Math.max(1,devicePixelRatio||1))*(QUEST?1:1.15);
   const p=this.pic=new Pic(im,photo&&!/\?/.test(photo)?name:'',s*z);const W=photo?w:Math.min(h,140),H=photo?h:Math.min(h,140);const dots=p.k/z;Object.assign(p.c.style,{position:'absolute',pointerEvents:'none',width:p.w/z+'px',height:p.h/z+'px',maxWidth:'none',left:(W-im.width*s)/2-p.ox*dots+'px',top:(H-im.height*s)/2-p.oy*dots+'px'});p.c.setAttribute('aria-hidden','true');this.go();}).catch(()=>{if(mine===this.turn)this.rest();});}
 rest(){this.turn=(this.turn||0)+1;cancelAnimationFrame(this.f);clearTimeout(this.w);if(this.pic)this.pic.c.remove();const i=this.base&&this.base.firstElementChild;if(i)i.style.visibility='';this.pic=null;this.run=false;this.L=null;this.heat=this.mid=this.ready=0;}
 // Still on the PC while somebody is in VR. Otherwise about 60 pictures a second, always after the same number of screen refreshes, and about 28 on a Quest.
 // Someone who turned animations off in Windows and picked none here only sees the color rise, just as smoothly. Picking one, or playing a sample, shows all of it.
 still(){return calm.matches&&!this.props.picked&&this.at===null;}
 go(){const step=(ms)=>{if(!this.pic)return;if(window.INVR&&!QUEST||document.hidden){this.last=0;this.w=setTimeout(()=>step(performance.now()),500);return;}const d=this.last?Math.min(.25,(ms-this.last)/1000):.016;if(this.last&&ms-this.last<(QUEST?30:13)){this.f=requestAnimationFrame(step);return;}this.last=ms;if(this.draw(d,ms/1000)===false){this.rest();return;}
   if(QUEST)this.w=setTimeout(()=>{this.f=requestAnimationFrame(step);},24);else this.f=requestAnimationFrame(step);};step(performance.now());}
 draw(d,now){const still=this.still();const g=this.props.g;if(this.at!==null&&(this.at+=d)>9.5)this.at=null;const[a,b]=this.on()?this.goal():[0,0];/* The temperature comes in steps, so the color follows it in two soft stages and climbs evenly. */const soft=(s)=>1-Math.exp(-d/s);if(this.at!==null||!a){this.heat+=(a-this.heat)*soft(.45);this.mid=this.heat;}else{this.mid+=(a-this.mid)*soft(.8);this.heat+=(this.mid-this.heat)*soft(b?.3:.8);}this.ready+=(b-this.ready)*soft(.45);if(!a&&this.heat<.01||!g)return false;if(b&&this.heat>.99)this.heat=1;
  const key=JSON.stringify(g);if(this.gk!==key){this.gk=key;this.s=table(g);this.L=null;}const s=this.s;if(!still)this.t+=d*(PART.includes(g.style)?(g.pace/100)*24:g.speed)/4;this.L=ease(this.L,lamps(g,s,this.t),still?1:1-Math.exp(-d*9));
  this.pic.quiet=still;this.pic.draw(this.L,this.heat,this.ready,still?'rise':this.props.how,still?0:now,steady(this.L,s));const el=this.base;if(el&&this.pic.c.parentNode!==el){el.append(this.pic.c);el.firstElementChild.style.visibility='hidden';}}
 render({name,glow,photo,h,label}){const[w]=this.box();return html`<span style=${`position:relative;display:block;flex:none;isolation:isolate;${photo?`width:${w}px;height:${h}px`:''}`}>${photo?html`<img class="rig" draggable=${false} src=${photo} alt=${label||''} style=${`width:${w}px;height:${h}px`} />`:html`<${Rig} name=${name} glow=${glow} h=${h} />`}</span>`;}
};
})();
