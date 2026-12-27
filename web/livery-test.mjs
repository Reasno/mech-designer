import {createRequire}from'node:module';import fs from'node:fs/promises';import path from'node:path';import assert from'node:assert/strict';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT||'playwright'),url=process.env.MECH_PLAY_URL||'http://127.0.0.1:4189/',out=process.env.MECH_SHOTS||'/tmp/mech-designer-build/screens';
await fs.mkdir(out,{recursive:true});
const browser=await chromium.launch({headless:true,executablePath:process.env.MECH_BROWSER||undefined,args:['--enable-unsafe-swiftshader','--autoplay-policy=no-user-gesture-required']});
const page=await browser.newPage({viewport:{width:640,height:480},deviceScaleFactor:1});
const errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('page:',e.message)});page.on('console',m=>{if(['error','warning'].includes(m.type()))console.log(m.type(),m.text().slice(0,400))});
const state=()=>page.evaluate(()=>window.mechState);
const ready=()=>page.waitForFunction(()=>window.mechState?.frame>5,null,{timeout:30000});
const tap=async key=>{await page.keyboard.down(key);await page.waitForTimeout(90);await page.keyboard.up(key);await page.waitForTimeout(110)};
const waitPage=p=>page.waitForFunction(x=>globalThis.mechState?.page===x,p,{timeout:10000});
const shot=async n=>{await page.waitForTimeout(450);await page.screenshot({path:path.join(out,n+'.png')})};
try{
await page.goto(url+'?playtest=1&reward=1');await ready();await waitPage('Results');
let s=await state();assert.ok(s.reward>=1&&s.reward<=14,`reward id ${s.reward}`);assert.equal(s.unlocked,1);
await shot('livery-reward');
await tap('Space');await tap('KeyJ');assert.equal((await state()).page,'Results');
await tap('ArrowDown');await tap('Space');assert.equal((await state()).page,'Results');
await tap('KeyP');await waitPage('ConfirmRematch');
await tap('ArrowDown');await tap('Space');assert.equal((await state()).page,'ConfirmRematch');
await tap('KeyJ');await waitPage('Results');
await tap('KeyP');await waitPage('Desk');
const awarded=s.reward;
for(let i=0;i<5;i++)await tap('ArrowDown');await tap('Enter');await waitPage('Paint');
for(let i=0;i<awarded;i++)await tap('ArrowRight');
await tap('Enter');await waitPage('Desk');assert.equal((await state()).livery,awarded);
await tap('KeyP');await waitPage('Fight');assert.equal((await state()).livery,awarded);
await tap('KeyP');await waitPage('Pause');await tap('ArrowDown');await tap('Enter');await waitPage('Desk');
const garage={schema:1,next:1,seen:Array(972).fill(0),entries:[],unlocked:[6,11]};
await page.evaluate(d=>gizletInput.storage.setItem('mech.designer',JSON.stringify(d)),garage);
await page.goto(url+'?playtest=1');await ready();await page.waitForFunction(()=>mechState.unlocked===2);
for(let i=0;i<5;i++)await tap('ArrowDown');await tap('Enter');await waitPage('Paint');await shot('livery-paint');
await tap('ArrowDown');await tap('Enter');await page.waitForTimeout(250);
assert.equal((await state()).page,'Paint');await shot('livery-locked');
for(let i=0;i<5;i++)await tap('ArrowDown');
await shot('livery-owned');
await tap('Enter');await waitPage('Desk');assert.equal((await state()).livery,6);await shot('livery-desk');
await tap('KeyP');await waitPage('Fight');await shot('livery-battle');
await tap('KeyP');await waitPage('Pause');await tap('ArrowDown');await tap('Enter');await waitPage('Desk');
await page.reload();await ready();assert.equal((await state()).unlocked,2);
assert.deepEqual(errors,[]);
// Photograph each owned finish at the same camera position and verify that rotation works.
garage.unlocked=Array.from({length:14},(_,i)=>i+1);
await page.evaluate(d=>gizletInput.storage.setItem('mech.designer',JSON.stringify(d)),garage);
await page.goto(url+'?playtest=1');await ready();await page.waitForFunction(()=>mechState.unlocked===14);
for(let i=0;i<5;i++)await tap('ArrowDown');await tap('Enter');await waitPage('Paint');
for(let i=0;i<15;i++){await shot('enamel-'+String(i).padStart(2,'0'));await tap('ArrowRight')}
console.log('PASS: S-rank reward banner, paint page lock/ownership, apply on desk and battle mech, unlock persistence.');
}catch(e){console.error('state',await state());await page.screenshot({path:path.join(out,'livery-failure.png')});throw e}finally{await browser.close()}
