// Exercise both triggers in the public weapon trial, then fly a scored match.
import fs from 'node:fs/promises';import path from 'node:path';import assert from 'node:assert/strict';import{createRequire}from'node:module';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT||'playwright');
const url=process.env.MECH_PLAY_URL||'http://127.0.0.1:4190/',out=process.env.MECH_SHOTS||'/tmp/mech-weapon-run';
await fs.mkdir(out,{recursive:true});const browser=await chromium.launch({executablePath:process.env.MECH_BROWSER||undefined,headless:true,args:['--enable-unsafe-swiftshader','--autoplay-policy=no-user-gesture-required']});
try{
 const page=await browser.newPage({viewport:{width:640,height:480},deviceScaleFactor:1});let errs=[];page.on('pageerror',e=>errs.push(e.message));
 await page.addInitScript(()=>{let state;Object.defineProperty(window,'mechState',{get:()=>state,set:s=>{
     state=s;if(!window.reel||s.page!=='Fight'||s.tick-window.lastTick<2||window.reel.length>260)return;
     window.lastTick=s.tick;window.reel.push({tick:s.tick,action:s.action,meleeStep:s.meleeStep,targetAction:s.targetAction,distance:s.distance,tether:s.tether,disc:s.disc,subReady:s.subReady,hp:s.targetHp,releases:s.releases,contacts:s.contacts,pic:document.querySelector('canvas').toDataURL('image/jpeg',.94)});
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
    await tap('KeyO');await at('Brief');await tap('ArrowDown');await tap('Space',map);
    await page.screenshot({path:path.join(out,'brief-'+map+'.png')});await tap('KeyJ');await at('Desk');
    await page.screenshot({path:path.join(out,'bench.png')});for(let j=0;j<3;j++)await tap('ArrowDown');await tap('Enter');await at('Parts');
 };
 for(let k=0;k<7;k++){
    if(k%2===0)await setup([0,1,2,0][k/2]);
    const selected=()=>page.evaluate(()=>mechState.visual[3]);
    for(let j=0;j<7 && await selected()!==k;j++){
        const before=await selected();
        await page.keyboard.down('ArrowDown');
        try{
            await page.waitForFunction(id=>mechState.page==='Parts'&&mechState.visual[3]!==id,before,{timeout:4000});
        }finally{await page.keyboard.up('ArrowDown');}
        const frame=await page.evaluate(()=>mechState.frame);
        await page.waitForFunction(t=>mechState.frame>=t+4,frame);
    }
    assert.equal(await selected(),k);
    await tap('KeyU');await at('Fight');assert.equal(await page.evaluate(()=>mechState.weapon),k);
    await begin();await ticks(4);
    await tap('Space');await ticks(27);
    const primaryControl=await page.evaluate(()=>[mechState.targetRoot,mechState.targetSlow,mechState.targetBreach]);
    assert.deepEqual(primaryControl,[0,0,0],'A leaves control to R1');
    await tap('KeyE');await ticks(58);
    const effects=await page.evaluate(()=>({rally:mechState.rally,breach:mechState.targetBreach,shield:mechState.shield,root:mechState.targetRoot,slow:mechState.targetSlow}));
    if(k===0)assert(effects.root>0,'R1 roots the target');
    if(k===1)assert(effects.rally>0,'R1 rally on caster');
    if(k===2)assert(effects.slow>0,'R1 slows the target');
    if(k===3)assert(effects.breach>0,'R1 paints the target');
    if(k===4)assert.equal(effects.shield,0,'R1 grants no overshield');
    const frames=await done('arm-'+k);let releases=frames.flatMap(s=>s.releases);
    assert(releases.some(([id,alt])=>id===k&&!alt),'main '+k);assert(releases.some(([id,alt])=>id===k&&alt),'alt '+k);
    if(k===5)assert.equal(new Set(releases.filter(([id,alt])=>id===5&&alt).map(([, ,born])=>born)).size,2,'R1 releases two waves');
    assert(frames.some(s=>s.contacts.some(([kind,born])=>kind==='Hit'&&s.tick-born<=3)&&s.targetAction==='Stagger'),'shot staggers target '+k);
    if(k===6){
        assert(frames.some(s=>s.tether),'hook connects the two mechs');
        assert(frames[0].distance-frames.at(-1).distance>4.1,'hook closes the gap');
        const active=frames.findIndex(s=>s.tether && s.distance>3);
        assert(active>=0,'visible cable during the pull');
        await fs.copyFile(path.join(out,'arm-6',String(active).padStart(4,'0')+'.jpg'),path.join(out,'hook-pull.jpg'));
    }
    assert.equal(frames.at(-1).targetAction,'Idle','target recovers after the volley '+k);
    console.log('weapon',k,'frames',frames.length,'hp',frames[0].hp,'->',frames.at(-1).hp);
    if(k===5) {
        await page.keyboard.down('KeyZ');
        const started=await (await page.waitForFunction(()=>mechState.action==='Step'
            && {tick:mechState.tick,fuel:mechState.fuel},null,{timeout:3000})).jsonValue();
        const sustained=await (await page.waitForFunction(t=>mechState.tick>=t
            && {action:mechState.action,fuel:mechState.fuel},started.tick+22,{timeout:3000})).jsonValue();
        assert.equal(sustained.action,'Step','held L2 extends the short step');
        assert(sustained.fuel<started.fuel,'holding L2 continues using fuel');
        await page.keyboard.up('KeyZ');
        await page.waitForFunction(()=>mechState.action!=='Step',null,{timeout:3000});
    }
    if(k===0){
        await page.keyboard.down('KeyQ');
        await page.waitForFunction(()=>mechState.guarding,null,{timeout:3000});
        await page.waitForFunction(()=>mechState.action==='GuardBreak',null,{timeout:8000});
        await page.screenshot({path:path.join(out,'guard-break.png')});
        await ticks(100);
        assert.equal(await page.evaluate(()=>mechState.guarding),false,'held guard must not restart after breaking');
        await page.keyboard.up('KeyQ');await ticks(5);
        await page.keyboard.down('KeyQ');
        await page.waitForFunction(()=>mechState.guarding,null,{timeout:3000});
        await page.keyboard.up('KeyQ');
    }
    if(k===4) {
        await page.keyboard.down('ArrowDown');await page.waitForFunction(()=>mechState.distance>9.2,null,{timeout:8000});
        await page.keyboard.up('ArrowDown');await page.waitForFunction(()=>mechState.subReady);await begin();await tap('KeyE');
        await ticks(20);await page.keyboard.down('ArrowLeft');await ticks(28);await page.keyboard.up('ArrowLeft');
        await page.waitForFunction(()=>mechState.disc==='return'&&!mechState.subReady);
        await page.waitForFunction(()=>mechState.subReady&&mechState.disc===null);
        await ticks(4);
        const path=await done('return');
        assert(path.some(s=>s.disc==='hold'&&!s.subReady),'hover keeps the cooldown active');
        assert(path.some(s=>s.disc==='return'&&!s.subReady),'returning blade has not reset R1 yet');
        assert(path.at(-1).subReady,'catching the returning blade resets R1');
    }
    if(k===1){
        await page.keyboard.down('ArrowUp');await page.waitForFunction(()=>mechState.distance<1.55,null,{timeout:10000});await page.keyboard.up('ArrowUp');
        await begin();await page.keyboard.down('KeyI');await ticks(150);await page.keyboard.up('KeyI');await ticks(3);
        const cuts=await done('cut');
        assert.deepEqual([...new Set(cuts.map(s=>s.meleeStep).filter(Boolean))],[1,2,3]);
        const hits=new Set(cuts.flatMap(s=>s.contacts.filter(([kind,born])=>kind==='Hit'&&born>=cuts[0].tick).map(([,born])=>born)));
        assert.equal(hits.size,3,'one contact per melee beat');
        assert(cuts.some(s=>s.meleeStep===3&&s.targetAction==='Down')&&cuts.at(-1).hp<cuts[0].hp);
        const launch=cuts.find(s=>s.targetAction==='Down'),escaped=cuts.find(s=>s.tick>launch.tick&&s.targetAction==='Idle');
        assert(escaped && escaped.hp===launch.hp && escaped.distance>4,'forced escape leaves melee range despite held attack');
    }
    await tap('KeyP');await at('Parts');
 }
 await page.goto(url+'?playtest=1');await at('Desk');await tap('KeyO');await at('Brief');
 await tap('KeyE');await tap('ArrowDown');await tap('Space');await tap('KeyP');await at('Fight');
 await page.keyboard.down('ArrowUp');await page.keyboard.down('Space');await ticks(36);await begin();
 await page.keyboard.down('KeyJ');await ticks(24);await page.keyboard.up('KeyJ');await ticks(10);await page.keyboard.down('KeyE');
 await ticks(18);await page.keyboard.up('KeyE');await page.keyboard.up('ArrowUp');await page.keyboard.down('ArrowRight');
 await tap('KeyZ');await ticks(39);await page.keyboard.up('ArrowRight');await page.keyboard.up('Space');await ticks(20);
 let match=await done('match');assert(match.some(s=>s.releases.length));assert.deepEqual(errs,[]);
 console.log('PASS: guard exhaustion and release, 14 weapon triggers, hook pull, melee, boost and scored 2v2.');
}finally{await browser.close()}
