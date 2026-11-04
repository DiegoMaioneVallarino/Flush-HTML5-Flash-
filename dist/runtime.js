/* FlashStudio runtime. Zero dependencies. Local affine scene graph + cached WebGL textures. */
function sampleNode(node, frame) {
  const keys=(node.keys||[]).slice().sort((a,b)=>a.f-b.f);
  const base={x:0,y:0,w:100,h:100,rotation:0,opacity:1,...node};
  if(!keys.length)return base;
  let a=keys[0],b=keys[keys.length-1];
  if(frame<=a.f)return {...base,...a};
  if(frame>=b.f)return {...base,...b};
  for(let i=0;i<keys.length-1;i++)if(frame>=keys[i].f&&frame<=keys[i+1].f){a=keys[i];b=keys[i+1];break;}
  let t=(frame-a.f)/(b.f-a.f);if(node.ease==='smooth')t=t*t*(3-2*t);if(node.ease==='hold')t=0;
  const out={...base};for(const p of ['x','y','w','h','rotation','opacity'])out[p]=(a[p]??base[p])+((b[p]??base[p])-(a[p]??base[p]))*t;return out;
}
function mulMat(a,b){return [a[0]*b[0]+a[2]*b[1],a[1]*b[0]+a[3]*b[1],a[0]*b[2]+a[2]*b[3],a[1]*b[2]+a[3]*b[3],a[0]*b[4]+a[2]*b[5]+a[4],a[1]*b[4]+a[3]*b[5]+a[5]];}
function nodeMat(n){const r=n.rotation*Math.PI/180,c=Math.cos(r),s=Math.sin(r);return [c*n.w,s*n.w,-s*n.h,c*n.h,n.x+n.w/2-c*n.w/2+s*n.h/2,n.y+n.h/2-s*n.w/2-c*n.h/2];}
function assetCanvas(n){
 const c=document.createElement('canvas');c.width=n.type==='backdrop'?960:n.type==='text'?Math.max(256,Math.min(2048,n.w*2)):n.type==='path'?512:512;c.height=n.type==='backdrop'?540:n.type==='text'?Math.max(64,n.h*2):512;const x=c.getContext('2d');x.scale(c.width/512,c.height/512);const col=n.color||'#b38df7';
 const path=(pts,fill)=>{x.beginPath();pts.forEach((p,i)=>i?x.lineTo(...p):x.moveTo(...p));x.closePath();x.fillStyle=fill;x.fill();};
 const ellipse=(a,b,w,h,fill)=>{x.beginPath();x.ellipse(a,b,w,h,0,0,Math.PI*2);x.fillStyle=fill;x.fill();};
 const grad=(a,b,d,e,stops)=>{const g=x.createLinearGradient(a,b,d,e);stops.forEach((s,i)=>g.addColorStop(i/(stops.length-1),s));return g;};
 if(n.type==='rect'){x.fillStyle=col;x.beginPath();x.roundRect(0,0,512,512,Math.min(n.radius||0,100));x.fill();}
 if(n.type==='ellipse')ellipse(256,256,256,256,col);
 if(n.type==='text'){x.setTransform(1,0,0,1,0,0);x.fillStyle=col;x.textAlign='center';x.textBaseline='middle';let size=Math.min(c.height*.8,(n.fontSize||48)*2);x.font=`${n.bold?'600':'400'} ${size}px system-ui`;const content=n.text||'Tu idea aquí',width=x.measureText(content).width;if(width>c.width-12){size*=((c.width-12)/width);x.font=`${n.bold?'600':'400'} ${size}px system-ui`;}x.fillText(content,c.width/2,c.height/2);}
 if(n.type==='path'){x.strokeStyle=col;x.lineWidth=n.stroke||8;x.lineCap='round';x.lineJoin='round';x.beginPath();(n.points||[]).forEach((p,i)=>i?x.lineTo(p[0]*512,p[1]*512):x.moveTo(p[0]*512,p[1]*512));x.stroke();}
 if(n.type==='backdrop'){
 x.fillStyle=grad(0,0,512,512,['#171027','#241536','#423052']);x.fillRect(0,0,512,512);
 let seed=93;const rnd=()=>{seed=(seed*16807)%2147483647;return seed/2147483647;};
 for(let i=0;i<125;i++){const a=rnd()*512,b=rnd()*410,r=rnd()*1.1+.2;ellipse(a,b,r,r,'rgba(225,203,255,'+(rnd()*.6+.15)+')');}
 for(const [a,b,r]of [[72,90,4],[191,62,3],[356,204,3],[451,64,4],[53,241,3],[309,110,2]]){x.fillStyle='#e7cbff';path([[a-r,b],[a-1,b-1],[a,b-r*2],[a+1,b-1],[a+r,b],[a+1,b+1],[a,b+r*2],[a-1,b+1]],'#e7cbff');}
 path([[0,420],[38,368],[70,389],[100,334],[155,408],[218,372],[269,421],[310,365],[352,390],[391,326],[423,367],[469,320],[512,361],[512,512],[0,512]],'#3b284c');
 path([[0,465],[67,432],[118,464],[172,421],[243,467],[310,425],[363,456],[415,409],[471,435],[512,408],[512,512],[0,512]],'#4a335b');
 path([[0,495],[71,480],[126,498],[202,462],[260,495],[331,472],[405,488],[475,459],[512,477],[512,512],[0,512]],'#5b4069');
 }
 if(n.type==='planet'){
 x.save();x.translate(256,256);x.rotate(-.35);ellipse(0,0,248,75,'#9169be');ellipse(0,-4,228,54,'#2e1c44');x.restore();
 ellipse(260,240,153,153,grad(130,100,370,350,['#d4a8ee','#ab74d2','#68418e']));x.save();x.beginPath();x.arc(260,240,153,0,Math.PI*2);x.clip();x.translate(256,256);x.rotate(-.35);x.fillStyle='#e6b8ed44';x.fillRect(-190,-130,400,25);x.fillRect(-190,-70,400,17);x.fillStyle='#63348233';x.fillRect(-190,-20,400,35);x.fillRect(-190,60,400,20);x.restore();x.save();x.translate(256,256);x.rotate(-.35);x.beginPath();x.ellipse(0,0,248,75,0,0,Math.PI);x.ellipse(0,-4,228,54,0,Math.PI,0,true);x.closePath();x.fillStyle=grad(0,0,0,85,['#d0a1e7','#9b6cc5']);x.fill();x.restore();
 }
 if(n.type==='platform'){
 path([[20,110],[490,110],[422,270],[337,415],[260,478],[157,358],[95,248]],grad(0,100,200,480,['#5b3e77','#2b1c41']));
 path([[20,110],[182,130],[157,358],[95,248]],'#70528a');path([[182,130],[300,115],[260,478],[157,358]],'#48305f');path([[300,115],[490,110],[422,270],[337,415],[260,478]],'#38234e');path([[300,115],[389,123],[337,415],[260,478]],'#58396d');
 path([[10,100],[74,69],[415,69],[502,100],[469,136],[53,136]],'#a6c7b5');path([[10,100],[121,88],[204,105],[303,85],[408,103],[502,100],[469,136],[53,136]],'#739e91');
 path([[55,104],[28,52],[77,77],[83,26],[106,81],[144,59],[126,106]],'#a0c6a4');path([[405,100],[390,61],[422,84],[446,46],[446,95]],'#bdd4b0');
 }
 if(n.type==='crystal'){
 const g=x.createRadialGradient(256,256,30,256,256,250);g.addColorStop(0,'#a8edd155');g.addColorStop(1,'#9ee9dc00');x.fillStyle=g;x.fillRect(0,0,512,512);
 path([[256,66],[347,175],[322,336],[256,432],[186,331],[165,177]],'#b4e7d4');path([[256,66],[256,252],[165,177]],'#e2fff0');path([[256,66],[347,175],[256,252]],'#c6f4db');path([[165,177],[256,252],[256,432],[186,331]],'#75b5ad');path([[347,175],[322,336],[256,432],[256,252]],'#95d2bd');path([[210,175],[256,110],[256,220]],'#f4fff5');
 }
 if(n.type==='spark'){
 for(let i=0;i<4;i++){const a=i*Math.PI/2;x.save();x.translate(256,256);x.rotate(a);path([[0,-235],[27,-38],[0,0],[-27,-38]],col);x.restore();}ellipse(256,256,40,40,col);
 }
 if(n.type==='rocket'){
 x.save();x.translate(256,250);x.rotate(.45);x.translate(-256,-250);
 path([[216,343],[256,503],[297,343]],grad(0,343,0,503,['#fac6a4','#b983c900']));path([[234,344],[256,446],[278,344]],'#ffe5be');
 path([[199,240],[146,300],[143,384],[216,342]],'#9c6bc5');path([[307,240],[363,300],[368,384],[292,342]],'#76529d');
 x.beginPath();x.moveTo(256,28);x.bezierCurveTo(163,100,179,245,207,343);x.lineTo(302,343);x.bezierCurveTo(333,220,343,108,256,28);x.fillStyle=grad(174,0,331,0,['#e8d9f0','#f5eaf6','#ab91ba']);x.fill();
 x.beginPath();x.moveTo(256,28);x.bezierCurveTo(227,53,210,82,201,113);x.lineTo(309,113);x.bezierCurveTo(298,78,277,48,256,28);x.fillStyle='#b88adb';x.fill();
 ellipse(257,198,47,47,'#8b65a5');ellipse(257,198,35,35,grad(232,171,282,225,['#c4e9e4','#719fae','#4b607e']));ellipse(247,188,16,11,'#d7f7ed77');
 x.fillStyle='#9470a7';x.fillRect(208,324,94,20);path([[256,270],[240,356],[256,382],[271,356]],'#b585d1');x.restore();
 }
 return c;
}
class FlashRenderer {
 constructor(canvas,onload){this.canvas=canvas;this.cache=new Map();this.onload=onload;this.gl=canvas.getContext('webgl',{alpha:false,antialias:true,preserveDrawingBuffer:true});this.kind=this.gl?'WebGL':'Canvas 2D';if(!this.gl){this.ctx=canvas.getContext('2d');return;}const g=this.gl;
 const shader=(type,src)=>{const s=g.createShader(type);g.shaderSource(s,src);g.compileShader(s);if(!g.getShaderParameter(s,g.COMPILE_STATUS))throw Error(g.getShaderInfoLog(s));return s;};
 const p=g.createProgram();g.attachShader(p,shader(g.VERTEX_SHADER,'attribute vec2 a;attribute vec2 uv;varying vec2 v;void main(){gl_Position=vec4(a.x/480.0-1.0,1.0-a.y/270.0,0.,1.);v=uv;}'));g.attachShader(p,shader(g.FRAGMENT_SHADER,'precision mediump float;uniform sampler2D tex;uniform float opacity;varying vec2 v;void main(){gl_FragColor=texture2D(tex,v)*vec4(1.,1.,1.,opacity);}'));g.linkProgram(p);if(!g.getProgramParameter(p,g.LINK_STATUS))throw Error(g.getProgramInfoLog(p));g.useProgram(p);this.program=p;this.a=g.getAttribLocation(p,'a');this.uv=g.getAttribLocation(p,'uv');this.op=g.getUniformLocation(p,'opacity');this.buffer=g.createBuffer();g.bindBuffer(g.ARRAY_BUFFER,this.buffer);g.enableVertexAttribArray(this.a);g.enableVertexAttribArray(this.uv);g.vertexAttribPointer(this.a,2,g.FLOAT,false,16,0);g.vertexAttribPointer(this.uv,2,g.FLOAT,false,16,8);g.enable(g.BLEND);g.blendFunc(g.SRC_ALPHA,g.ONE_MINUS_SRC_ALPHA);g.clearColor(.08,.05,.13,1);
 }
 source(n){const key=JSON.stringify([n.type,n.color,n.text,n.fontSize,n.bold,n.points,n.stroke,n.radius,n.src]);if(this.cache.has(key))return this.cache.get(key);let src;if(n.type==='image'){src=new Image();src.onload=()=>{const e=this.cache.get(key);if(e&&this.gl)e.texture=this.texture(src);this.onload?.();};src.src=n.src;}else src=assetCanvas(n);const e={src,texture:this.gl&&n.type!=='image'?this.texture(src):null};this.cache.set(key,e);if(this.cache.size>160){const first=this.cache.keys().next().value,old=this.cache.get(first);if(old.texture)this.gl?.deleteTexture(old.texture);this.cache.delete(first);}return e;}
 texture(src){const g=this.gl,t=g.createTexture();g.bindTexture(g.TEXTURE_2D,t);g.texParameteri(g.TEXTURE_2D,g.TEXTURE_WRAP_S,g.CLAMP_TO_EDGE);g.texParameteri(g.TEXTURE_2D,g.TEXTURE_WRAP_T,g.CLAMP_TO_EDGE);g.texParameteri(g.TEXTURE_2D,g.TEXTURE_MIN_FILTER,g.LINEAR);g.texParameteri(g.TEXTURE_2D,g.TEXTURE_MAG_FILTER,g.LINEAR);g.texImage2D(g.TEXTURE_2D,0,g.RGBA,g.RGBA,g.UNSIGNED_BYTE,src);return t;}
 draw(doc,nodes,frame,effects={}){const g=this.gl;if(g){g.viewport(0,0,this.canvas.width,this.canvas.height);g.clear(g.COLOR_BUFFER_BIT);}else{this.ctx.fillStyle='#171025';this.ctx.fillRect(0,0,960,540);}this.drawNodes(doc,nodes,frame,[1,0,0,1,0,0],1,effects,0);}
 drawNodes(doc,nodes,frame,parent,opacity,effects,depth){if(depth>16)return;for(const node of nodes){if(node.hidden)continue;const n=sampleNode(node,frame);const effect=effects[node.id];if(effect){const t=(performance.now()-effect.start)/700;if(t<1){if(effect.action==='bounce')n.y-=Math.sin(t*Math.PI)*80;if(effect.action==='spin')n.rotation+=t*360;if(effect.action==='pulse'){const d=Math.sin(t*Math.PI)*.25;n.x-=n.w*d/2;n.y-=n.h*d/2;n.w*=1+d;n.h*=1+d;}}}
 const m=mulMat(parent,nodeMat(n)),alpha=opacity*n.opacity;
 if(n.type==='symbol'){const s=doc.symbols[n.symbol];if(s)this.drawNodes(doc,s.children,((frame-1)%(s.duration||doc.duration))+1,mulMat(m,[1/s.width,0,0,1/s.height,0,0]),alpha,effects,depth+1);continue;}
 const e=this.source(n);if(this.gl){if(!e.texture)continue;const g=this.gl,pts=[];for(const [u,v]of [[0,0],[1,0],[0,1],[0,1],[1,0],[1,1]])pts.push(m[0]*u+m[2]*v+m[4],m[1]*u+m[3]*v+m[5],u,v);g.bindTexture(g.TEXTURE_2D,e.texture);g.uniform1f(this.op,alpha);g.bufferData(g.ARRAY_BUFFER,new Float32Array(pts),g.DYNAMIC_DRAW);g.drawArrays(g.TRIANGLES,0,6);}else{if(n.type==='image'&&!e.src.complete)continue;const x=this.ctx;x.save();x.setTransform(m[0]/e.src.width,m[1]/e.src.width,m[2]/e.src.height,m[3]/e.src.height,m[4],m[5]);x.globalAlpha=alpha;x.drawImage(e.src,0,0);x.restore();}
 }}
 destroy(){if(this.gl){for(const e of this.cache.values())if(e.texture)this.gl.deleteTexture(e.texture);this.gl.deleteBuffer(this.buffer);this.gl.deleteProgram(this.program);}this.cache.clear();}
}
function hitNode(nodes,frame,x,y){for(let i=nodes.length-1;i>=0;i--){const n=nodes[i];if(n.hidden||n.locked)continue;const v=sampleNode(n,frame),m=nodeMat(v),det=m[0]*m[3]-m[1]*m[2];if(!det)continue;const dx=x-m[4],dy=y-m[5],u=(m[3]*dx-m[2]*dy)/det,w=(-m[1]*dx+m[0]*dy)/det;if(u>=0&&u<=1&&w>=0&&w<=1)return n;}return null;}
function runPlayer(doc){const canvas=document.querySelector('canvas');let frame=1,playing=true,last=performance.now(),effects={},dirty=true;const renderer=new FlashRenderer(canvas,()=>dirty=true);function tick(now){if(document.hidden){last=now;requestAnimationFrame(tick);return;}if(playing&&now-last>=1000/doc.fps){frame=1+((frame-1)+(now-last)*doc.fps/1000)%doc.duration;last=now;dirty=true;}let active=false;for(const id in effects){if(now-effects[id].start>700)delete effects[id];else active=true;}if(dirty||active){renderer.draw(doc,doc.nodes,frame,effects);dirty=false;}requestAnimationFrame(tick);}canvas.onclick=e=>{const r=canvas.getBoundingClientRect(),n=hitNode(doc.nodes,frame,(e.clientX-r.left)*960/r.width,(e.clientY-r.top)*540/r.height);if(!n?.action)return;if(n.action==='toggle'){playing=!playing;last=performance.now();}else if(n.action==='restart'){frame=1;playing=true;last=performance.now();}else effects[n.id]={action:n.action,start:performance.now()};dirty=true;};canvas.onpointermove=e=>{const r=canvas.getBoundingClientRect(),n=hitNode(doc.nodes,frame,(e.clientX-r.left)*960/r.width,(e.clientY-r.top)*540/r.height);canvas.style.cursor=n?.action?'pointer':'default';};requestAnimationFrame(tick);}
