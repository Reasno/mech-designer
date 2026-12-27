import {createRequire}from'node:module';import fs from'node:fs/promises';import path from'node:path';import assert from'node:assert/strict';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT||'playwright');const out=process.env.MECH_SHOTS||'/tmp/mech-designer-build/screens';await fs.mkdir(out,{recursive:true});
const b=await chromium.launch({headless:true,executablePath:process.env.MECH_BROWSER||undefined,args:['--enable-unsafe-swiftshader','--autoplay-policy=no-user-gesture-required']});
try{const page=await b.newPage({viewport:{width:640,height:480}});await page.addInitScript(()=>{window.testPad={held:[],axes:[0,0,0,0]};Object.defineProperty(navigator,'getGamepads',{value:()=>[{id:'Mech QA',connected:true,index:0,mapping:'standard',timestamp:performance.now(),axes:testPad.axes,buttons:Array.from({length:17},(_,i)=>({value:+testPad.held.includes(i),pressed:testPad.held.includes(i),touched:testPad.held.includes(i)}))}]})});
await page.goto((process.env.MECH_PLAY_URL||'http://127.0.0.1:4189/')+'?playtest=1');await page.bringToFront();await page.waitForFunction(()=>globalThis.mechState?.frame>6);const tap=async n=>{await page.evaluate(x=>testPad.held=[x],n);await page.waitForTimeout(100);await page.evaluate(()=>testPad.held=[]);await page.waitForTimeout(100)};const wait=async p=>page.waitForFunction(p,null,{timeout:8000});const backing=await page.evaluate(()=>{const blank={schema:1,next:3,seen:Array(972).fill(0),entries:[{id:1,design:{name:'青鸟星轨青鸟月光雪松影翼',parts:[4,4,1,2,5]}},{id:2,design:{name:'方堡',parts:[5,4,3,5,4]}}]};gizletInput.storage.setItem('mech.designer.bak',JSON.stringify(blank));gizletInput.storage.setItem('mech.designer','{');return blank.entries[0].design.name.length});assert.equal(backing,12);await page.reload();await wait(()=>globalThis.mechState?.entries===2);
await tap(12);await tap(12);await tap(1);await wait(()=>mechState.page==='Library');await page.screenshot({path:path.join(out,'long-name.png')});await tap(1);await wait(()=>mechState.page==='Desk');await tap(9);await wait(()=>mechState.page==='Fight'&&mechState.tick>3);const state=()=>page.evaluate(()=>mechState);
// Both fighters spawn along +Z. In this lock-on view, increasing world X is screen-left.
const travel=async axis=>{
    const before=await state();await page.evaluate(x=>testPad.axes=[x,0,0,0],axis);
    await page.waitForFunction(t=>mechState.tick>=t+22,before.tick,{timeout:4000});
    const after=await state();await page.evaluate(()=>testPad.axes=[0,0,0,0]);
    await page.waitForFunction(t=>mechState.tick>=t+16,after.tick,{timeout:4000});
    return before.x-after.x; // signed distance to the right of the initial camera
};
const left=await travel(-.5),right=await travel(.5);
console.log('half-stick signed screen-right displacement:',{left,right});
assert.ok(left<-.15 && right>.15,'left/right gamepad input must move in the corresponding screen direction');
const rightStick=(x,y=0)=>page.evaluate(([x,y])=>{testPad.axes=[0,0,x,y]},[x,y]);
await rightStick(.75,-.6);
await wait(()=>mechState.camera[0]<-.25 && mechState.camera[1]>.12);
const cameraTarget=(await state()).target;
await rightStick(0);
await wait(()=>mechState.camera[0]>-.18 && mechState.camera[0]<-.02);
await wait(()=>mechState.camera.every(angle=>angle===0));
assert.equal((await state()).target,cameraTarget);
await rightStick(-.75);
await wait(()=>mechState.camera[0]>.25);
await rightStick(0);
await wait(()=>mechState.camera.every(angle=>angle===0));
console.log('PASS: right stick yaw reverses left/right, pitch keeps its direction, and release eases back to lock-on.');
await page.evaluate(()=>dispatchEvent(new Event('blur')));await wait(()=>mechState.page==='Pause');const t=(await state()).tick;await page.waitForTimeout(220);assert.equal((await state()).tick,t);await tap(9);await wait(()=>mechState.page==='Fight');await tap(9);await tap(13);await tap(1);await wait(()=>mechState.page==='Desk');
await page.evaluate(()=>{gizletInput.storage.setItem('mech.designer','{');gizletInput.storage.setItem('mech.designer.bak','{')});await page.reload();await wait(()=>globalThis.mechState?.page==='Desk'&&mechState.entries===0);
// 对战准备：十字键四向只移动光标；L1/R1 固定切换赛制；A 与右摇杆改高亮项
await tap(8);await wait(()=>mechState.page==='Brief');
assert.equal((await state()).row,0);assert.equal((await state()).mode,'Duel');
await page.evaluate(()=>{testPad.axes=[0,0,.75,0]});
await wait(()=>mechState.mode==='Duo');
await page.evaluate(()=>{testPad.axes=[0,0,0,0]});
await page.waitForTimeout(120);assert.equal((await state()).mode,'Duo');
await page.evaluate(()=>{testPad.axes=[0,0,-.75,0]});
await wait(()=>mechState.mode==='Duel');
await page.evaluate(()=>{testPad.axes=[0,0,0,0]});
await tap(15);assert.equal((await state()).row,1);assert.equal((await state()).mode,'Duel');assert.equal((await state()).map,0);
await tap(5);assert.equal((await state()).mode,'Duo');assert.equal((await state()).row,1);assert.equal((await state()).map,0);
await tap(14);assert.equal((await state()).row,0);
await tap(13);assert.equal((await state()).row,1);
await tap(4);assert.equal((await state()).mode,'Duel');assert.equal((await state()).map,0);
await page.evaluate(()=>{testPad.axes=[0,0,.75,0]});
await wait(()=>mechState.map===1);
await page.evaluate(()=>{testPad.axes=[0,0,0,0]});
await page.waitForTimeout(120);
await page.evaluate(()=>{testPad.axes=[0,0,-.75,0]});
await wait(()=>mechState.map===0);
await page.evaluate(()=>{testPad.axes=[0,0,0,0]});
await tap(1);assert.equal((await state()).map,1);
await tap(1);assert.equal((await state()).map,2);
await tap(0);await wait(()=>mechState.page==='Desk');
console.log('PASS: standard gamepad A / D-pad / Start; half-stick movement; bumpers cycle mode, A/right-stick change focus; 12-character name; safe backup recovery; blur pause; double-corrupt recovery.')}finally{await b.close()}
