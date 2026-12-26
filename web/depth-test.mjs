// On an unchanged model/pose compare FP16 clip-coordinate rounding with the
// full-precision reference at the same subpixel camera positions. This models
// the permitted mediump precision; it does not measure the physical LCD.
import {createRequire} from 'node:module';
import assert from 'node:assert/strict';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT||'playwright');
const [base,version]=process.argv.slice(2);
assert(base && ['baseline','current'].includes(version));
const browser=await chromium.launch({executablePath:process.env.MECH_BROWSER||undefined,headless:true,args:['--enable-unsafe-swiftshader','--autoplay-policy=no-user-gesture-required']});
try {
  const page=await browser.newPage({viewport:{width:640,height:480}});
  await page.addInitScript(()=>{
    const audit=globalThis.depthAudit={shift:0,mobile:0,draws:[0,0],ready:null};
    const instrument=P=>{
      const vs=new WeakMap(),programs=new WeakMap(),locations=new WeakMap();
      const source=P.shaderSource,attach=P.attachShader;
      P.shaderSource=function(s,text){
        if(this.getShaderParameter(s,this.SHADER_TYPE)===this.VERTEX_SHADER && /uniform\s+(?:(?:highp|mediump)\s+)?mat4\s+mvp\s*;/.test(text) && text.includes('vertexPosition')){
          const medium=/precision\s+mediump\s+float/.test(text);
          vs.set(s,medium);
          text=text.replace(/uniform\s+(?:(?:highp|mediump)\s+)?mat4\s+mvp\s*;/,'uniform highp mat4 mvp;')
            .replace(/(in|attribute)\s+vec3\s+vertexPosition\s*;/,'$1 highp vec3 vertexPosition;')
            .replace(/void\s+main\s*\(/,`uniform highp float auditShift;
              uniform highp float auditMobile;
              highp float halfStep(highp float x) {
                highp float step=exp2(floor(log2(max(abs(x),0.00001)))-10.0);
                return sign(x)*floor(abs(x)/step+0.5)*step;
              }
              void main(`)
            .replace(/gl_Position\s*=\s*mvp\s*\*\s*vec4\(\s*vertexPosition\s*,\s*1\.0\s*\)\s*;/,
              `highp vec4 q=mvp*vec4(vertexPosition,1.0);
               q.z+=auditShift;q.w+=auditShift;
               if(auditMobile>0.5 && ${medium?'true':'false'} && abs(q.w)>0.00001) {
                 highp float w=halfStep(q.w);
                 q.xy*=w/q.w; q.z=halfStep(q.z); q.w=w;
               } gl_Position=q;`);
        }
        return source.call(this,s,text);
      };
      P.attachShader=function(p,s){if(vs.has(s))programs.set(p,vs.get(s));return attach.call(this,p,s)};
      for(const name of ['drawArrays','drawElements']){
        const draw=P[name];
        P[name]=function(...args){
          audit.gl=this;
          const p=this.getParameter(this.CURRENT_PROGRAM);
          if(programs.has(p)){
            if(!locations.has(p))locations.set(p,['auditShift','auditMobile'].map(n=>this.getUniformLocation(p,n)));
            const [shift,mobile]=locations.get(p);const depth=this.isEnabled(this.DEPTH_TEST);
            this.uniform1f(shift,depth?audit.shift:0);this.uniform1f(mobile,depth?audit.mobile:0);
            if(depth)audit.draws[programs.get(p)?0:1]++;
          }
          return draw.apply(this,args);
        };
      }
    };
    for(const type of [window.WebGLRenderingContext,window.WebGL2RenderingContext])if(type)instrument(type.prototype);
    const raf=window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame=cb=>raf(t=>{
      const before=audit.draws[0]+audit.draws[1];cb(t);
      if(audit.ready && audit.draws[0]+audit.draws[1]>before){const next=audit.ready;audit.ready=null;next()}
    });
  });
  // Complete the collection in this isolated browser profile so the result
  // turntable always shows the same ivory Paper Swallow, without a random paint.
  await page.goto(base+'?playtest=1');
  await page.waitForFunction(()=>globalThis.mechState?.page==='Desk');
  await page.evaluate(()=>gizletInput.storage.setItem('mech.designer',JSON.stringify({
    schema:1,next:1,seen:Array(972).fill(0),entries:[],unlocked:Array.from({length:14},(_,i)=>i+1)
  })));
  const results=[];
  for(const [scene,query] of [['workshop','reward=1'],['harbor','bench=1'],['orbit','bench=2']]){
    await page.goto(base+'?playtest=1&'+query);
    await page.waitForFunction(s=>globalThis.mechState && (s==='workshop'?mechState.page==='Results':mechState.tick===360),scene);
    if(scene==='workshop')assert(await page.evaluate(()=>mechState.reward===null && mechState.unlocked===14));
    const result=await page.evaluate(async scene=>{
      const a=depthAudit,g=a.gl,w=g.drawingBufferWidth,h=g.drawingBufferHeight;
      const read=(shift,mobile)=>new Promise(resolve=>{a.shift=shift;a.mobile=mobile;a.ready=()=>{
        const bytes=new Uint8Array(w*h*4);
        g.readPixels(0,0,w,h,g.RGBA,g.UNSIGNED_BYTE,bytes);resolve(bytes);
      }});
      const diff=(a,b,i)=>Math.max(Math.abs(a[i]-b[i]),Math.abs(a[i+1]-b[i+1]),Math.abs(a[i+2]-b[i+2]));
      let wrong=0,flips=0,peakWrong=0,positions=25,oldRef,oldMobile;
      a.draws=[0,0];
      for(let t=0;t<positions;t++){
        const offset=(t-12)*.0005,ref=await read(offset,0),mobile=await read(offset,1);
        // The bottom HUD is outside the 3D pass. A missing/premature capture
        // would otherwise masquerade as a full-screen precision fault.
        const hud=((h-1-15)*w+12)*4;
        if(ref[hud+3]!==255 || mobile[hud+3]!==255 || diff(ref,mobile,hud)!==0)throw Error('Incomplete or nonmatching HUD');
        let n=0;
        for(let i=0;i<ref.length;i+=4){
          if(diff(ref,mobile,i)>24)n++;
          if(oldRef && diff(oldRef,ref,i)<=3 && diff(oldMobile,mobile,i)>24)flips++;
        }
        wrong+=n;peakWrong=Math.max(n,peakWrong);oldRef=ref;oldMobile=mobile;
      }
      return {scene,positions,meanWrongPixels:Math.round(wrong/positions),peakWrong,unstablePixelTransitions:flips,mediumDraws:a.draws[0],highDraws:a.draws[1]};
    },scene);
    console.log(JSON.stringify(result));results.push(result);
    if(version==='baseline')assert(result.mediumDraws>0 && result.highDraws===0);
    else assert(result.mediumDraws===0 && result.highDraws>0 && result.peakWrong===0);
  }
  if(version==='baseline')assert(results.some(r=>r.unstablePixelTransitions>0));
}finally{await browser.close()}
