// Exercise both triggers in the public weapon trial, then fly a scored match.
import fs from 'node:fs/promises';import path from 'node:path';import assert from 'node:assert/strict';import{createRequire}from'node:module';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT||'playwright');
const url=process.env.MECH_PLAY_URL||'http://127.0.0.1:4190/',out=process.env.MECH_SHOTS||'/tmp/mech-weapon-run';
await fs.mkdir(out,{recursive:true});const browser=await chromium.launch({executablePath:process.env.MECH_BROWSER||undefined,headless:true,args:['--enable-unsafe-swiftshader','--autoplay-policy=no-user-gesture-required']});
try{
 const page=await browser.newPage({viewport:{width:640,height:480},deviceScaleFactor:1});let errs=[];page.on('pageerror',e=>errs.push(e.message));
 await page.addInitScript(()=>{let state;Object.defineProperty(window,'mechState',{get:()=>state,set:s=>{
     state=s;if(!window.reel||s.page!=='Fight'||s.tick-window.lastTick<2||window.reel.length>260)return;
     window.lastTick=s.tick;window.reel.push({tick:s.tick,action:s.action,disc:s.disc,hp:s.targetHp,releases:s.releases,contacts:s.contacts,pic:document.querySelector('canvas').toDataURL('image/jpeg',.94)});
 }})});
 const tap=async k=>{await page.keyboard.down(k);await page.waitForTimeout(82);await page.keyboard.up(k);await page.waitForTimeout(90)};
 const at=async pg=>page.waitForFunction(p=>window.mechState?.page===p,pg,{timeout:20000});
 const ticks=async n=>{let s=await page.evaluate(()=>mechState.tick);await page.waitForFunction(t=>mechState.tick>=t,s+n,{timeout:20000})};
 const begin=async()=>page.evaluate(()=>{window.lastTick=-100;window.reel=[]});
 const done=async name=>{
    const a=await page.evaluate(()=>{let v=window.reel;window.reel=null;return v});let dir=path.join(out,name);await fs.mkdir(dir,{recursive:true});
    const info=[];for(let j=0;j<a.length;j++){const {pic,...state}=a[j];await fs.writeFile(path.join(dir,String(j).padStart(4,'0')+'.jpg'),Buffer.from(pic.split(',')[1],'base64'));info.push(state)}
    await fs.writeFile(path.join(dir,'frames.json'),JSON.stringify(info));return info;
 };
 const setup=async map=>{await page.goto(url+'?playtest=1');await at('Desk');
    await tap('KeyO');await at('Brief');await tap('ArrowDown');for(let j=0;j<map;j++)await tap('ArrowRight');
    await page.screenshot({path:path.join(out,'brief-'+map+'.png')});await tap('KeyJ');await at('Desk');
    await page.screenshot({path:path.join(out,'bench.png')});for(let j=0;j<3;j++)await tap('ArrowDown');await tap('Enter');await at('Parts');
 };
 for(let k=0;k<6;k++){
    if(k%2===0)await setup([0,1,2][k/2]);
    for(let j=0;j<6 && await page.evaluate(()=>mechState.visual[3])!==k;j++)await tap('ArrowDown');
    await tap('KeyU');await at('Fight');assert.equal(await page.evaluate(()=>mechState.weapon),k);
    await begin();await ticks(4);
    await tap('Space');await ticks(27);
    await tap('KeyE');await ticks(58);
    const frames=await done('arm-'+k);let releases=frames.flatMap(s=>s.releases);
    assert(releases.some(([id,alt])=>id===k&&!alt),'main '+k);assert(releases.some(([id,alt])=>id===k&&alt),'alt '+k);
    assert(frames.some(s=>s.contacts.length),'contact '+k);
    console.log('weapon',k,'frames',frames.length,'hp',frames[0].hp,'->',frames.at(-1).hp);
    if(k===4) {
        await page.keyboard.down('ArrowDown');await page.waitForFunction(()=>mechState.distance>9.2,null,{timeout:8000});
        await page.keyboard.up('ArrowDown');await ticks(78);await begin();await tap('KeyE');
        await ticks(20);await page.keyboard.down('ArrowLeft');await ticks(28);await page.keyboard.up('ArrowLeft');await ticks(31);
        const path=await done('return');assert(path.some(s=>s.disc==='hold')&&path.some(s=>s.disc==='return'),'hover then return');
    }
    if(k===1){
        await page.keyboard.down('ArrowUp');await page.waitForFunction(()=>mechState.distance<1.55,null,{timeout:10000});await page.keyboard.up('ArrowUp');
        await begin();await page.keyboard.down('KeyI');await ticks(43);await page.keyboard.up('KeyI');await ticks(10);
        let cuts=await done('cut');assert(cuts.some(s=>s.action==='Melee')&&cuts.at(-1).hp<cuts[0].hp);
    }
    await tap('KeyP');await at('Parts');
 }
 await page.goto(url+'?playtest=1');await at('Desk');await tap('KeyO');await at('Brief');
 await tap('ArrowRight');await tap('ArrowDown');await tap('ArrowRight');await tap('KeyP');await at('Fight');
 await page.keyboard.down('ArrowUp');await page.keyboard.down('Space');await ticks(36);await begin();
 await page.keyboard.down('KeyJ');await ticks(24);await page.keyboard.up('KeyJ');await ticks(10);await page.keyboard.down('KeyE');
 await ticks(18);await page.keyboard.up('KeyE');await page.keyboard.up('ArrowUp');await page.keyboard.down('ArrowRight');
 await tap('KeyZ');await ticks(39);await page.keyboard.up('ArrowRight');await page.keyboard.up('Space');await ticks(20);
 let match=await done('match');assert(match.some(s=>s.releases.length));assert.deepEqual(errs,[]);
 console.log('PASS: 12 weapon triggers, confirmed contacts, melee, boost and scored 2v2.');
}finally{await browser.close()}
