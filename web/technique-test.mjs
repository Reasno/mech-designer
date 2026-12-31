// Play the normal workshop and battle; record frames produced by the game.
import {createRequire} from 'node:module';
import fs from 'node:fs/promises';import path from 'node:path';import assert from 'node:assert/strict';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT||'playwright');
const out=process.env.MECH_SHOTS||'/tmp/duel-techniques',url=process.env.MECH_PLAY_URL||'http://127.0.0.1:4190/';
await fs.mkdir(out,{recursive:true});
const browser=await chromium.launch({executablePath:process.env.MECH_BROWSER||undefined,headless:true,args:['--enable-unsafe-swiftshader','--autoplay-policy=no-user-gesture-required']});
try{
 const page=await browser.newPage({viewport:{width:640,height:480}});
 const errors=[];page.on('pageerror',e=>errors.push(e.stack??e.message));
 await page.addInitScript(()=>{
    let state;window.recorded=[];Object.defineProperty(window,'mechState',{configurable:true,get(){return state},set(s){
        state=s;
        if(window.overdriveShots && s.page==='Fight' && s.overdrive>0){
            for(const [,alt,born] of s.releases){
                const ticks=window.overdriveShots[alt?'sub':'main'];
                if(born>=window.overdriveShots.start && !ticks.includes(born))ticks.push(born);
            }
        }
        if(!window.snapDuel || s.page!=='Fight')return;
        if(window.recorded.length>=54)return;
        window.recorded.push({tick:s.tick,cast:s.cast||null,src:document.querySelector('canvas').toDataURL('image/jpeg',.93)});
    }});
 });
 const tap=async k=>{await page.keyboard.down(k);await page.waitForTimeout(78);await page.keyboard.up(k);await page.waitForTimeout(80)};
 const wait=async fn=>page.waitForFunction(fn,null,{timeout:18000});
 await page.goto(url+'?playtest=1');await wait(()=>window.mechState?.page==='Desk');
 for(let i=0;i<4;i++)await tap('ArrowDown');await tap('Enter');await wait(()=>mechState.page==='Parts');
 const base=await page.evaluate(()=>mechState.visual);
 const equipped=await page.evaluate(()=>mechState.equippedSkill);
 for(let i=0;i<6;i++){
    let id=await page.evaluate(()=>mechState.skill);
    while(id!==i){await tap('ArrowDown');id=await page.evaluate(()=>mechState.skill);}
    const s=await page.evaluate(()=>mechState);assert.deepEqual(s.visual,base);assert(s.vertices>=25656);
    // Start the capture from a replay; the selection menu may render slowly enough
    // for the automatic preview's tell to pass while moving between items.
    await page.keyboard.down('KeyC');
    await wait(()=>mechState.page==='Parts' && mechState.techniquePreview?.tick<12);
    await wait(()=>mechState.page==='Parts' && mechState.techniquePreview?.beats===0);
    const clip={x:186,y:110,width:268,height:241};
    const windup=await page.screenshot({clip});await page.keyboard.up('KeyC');
    await page.waitForFunction(id=>mechState.techniquePreview?.beats===(id===1?3:2),i);
    const preview=await page.evaluate(()=>mechState);
    assert.equal(preview.page,'Parts');
    assert.equal(preview.equippedSkill,equipped);
    assert.equal(preview.entries,0);
    if(i===4)assert.equal(preview.techniquePreview.wall,160);
    const release=await page.screenshot({clip,path:path.join(out,'preview-'+i+'.png')});
    assert(!windup.equals(release),'preview should visibly change as the move plays');
    if(i===2){
        await page.screenshot({path:path.join(out,'selection.png')});
        await tap('KeyC');
        await wait(()=>mechState.page==='Parts' && mechState.techniquePreview?.tick<22);
        await wait(()=>mechState.techniquePreview?.beats===2);
    }
    await tap('KeyU');await wait(()=>mechState.page==='Fight' && mechState.ready);
    const targetHp=await page.evaluate(()=>mechState.targetHp);
    await page.evaluate(()=>{window.recorded=[];window.snapDuel=true});
    for(let attempt=0;attempt<4;attempt++){await tap('KeyC');if(await page.evaluate(()=>mechState.cooldown>0))break;}
    await wait(()=>mechState.cooldown>0);
    try{await wait(()=>window.recorded.some(s=>s.cast?.fired));}catch(e){
        console.error(await page.evaluate(()=>({state:mechState,observations:recorded.slice(0,24).map(f=>[f.tick,f.cast])})));await page.screenshot({path:path.join(out,'failed.png')});throw e;}
    if(i===1){
        await page.waitForFunction(hp=>mechState.targetHp<=hp-140,targetHp);
        const target=await page.evaluate(()=>({action:mechState.targetAction,hp:mechState.targetHp}));
        assert.notEqual(target.action,'Down');
        console.log('Falcon opening damage',targetHp-target.hp,'target action',target.action);
    }
    await page.waitForTimeout(850);
    const frames=await page.evaluate(()=>{window.snapDuel=false;return window.recorded});
    const active=frames.filter(f=>f.cast?.id===i);assert(active.some(f=>f.cast.fired));
    assert.deepEqual([...new Set(active.map(f=>f.cast.beats))],i===1?[0,1,2,3]:[0,1,2]);
    assert(active.every(f=>!f.cast.interrupted));
    if(i===4)assert(active.some(f=>f.cast.wall===160));
    if(i===5)assert(active.every(f=>f.cast.field===null),'overdrive deploys no field');
    const targetAge=[5,7,4,8,7,9][i];
    const best=active.filter(f=>f.cast.fired).sort((a,b)=>Math.abs(a.cast.age-a.cast.finalAge-targetAge)-Math.abs(b.cast.age-b.cast.finalAge-targetAge))[0];
    const write=async(file,f)=>fs.writeFile(file,Buffer.from(f.src.split(',')[1],'base64'));
    await write(path.join(out,'tech-'+i+'.jpg'),best);
    const dir=path.join(out,'motion-'+i);await fs.mkdir(dir,{recursive:true});
    for(let k=0;k<frames.length;k++)await write(path.join(dir,String(k).padStart(3,'0')+'.jpg'),frames[k]);
    await fs.writeFile(path.join(dir,'timing.json'),JSON.stringify(frames.map(({tick,cast})=>({tick,cast}))));
    console.log('R2',i,'frames',frames.length,'beats',best.cast.beats,'first',best.cast.delay,'last',best.cast.finalAge);
    if(i===5){
        await wait(()=>mechState.overdrive>0 && mechState.action==='Idle');
        await page.evaluate(()=>{window.overdriveShots={start:mechState.tick,main:[],sub:[]}});
        for(const [key,slot,expected] of [['Space','main',19],['KeyE','sub',45]]){
            await page.keyboard.down(key);
            try{
                await page.waitForFunction(s=>window.overdriveShots[s].length>=2,slot,{timeout:5000});
            }finally{await page.keyboard.up(key);}
            const [a,b]=await page.evaluate(s=>window.overdriveShots[s],slot);
            assert(Math.abs(b-a-expected)<=1,`${slot} overdrive cooldown: ${b-a} ticks`);
        }
        await page.evaluate(()=>{window.overdriveShots=null});
    }
    await tap('KeyP');await wait(()=>mechState.page==='Parts');
    if(i===1 || i===2){
        await tap('KeyU');await wait(()=>mechState.page==='Fight' && mechState.ready);
        const fuel=await page.evaluate(()=>mechState.fuel);
        await page.keyboard.down('KeyC');
        if(i===1){
            await page.waitForFunction(f=>mechState.cast?.channel && mechState.fuel<f-8,fuel);
            await page.screenshot({path:path.join(out,'channel.png')});
            await page.keyboard.up('KeyC');await wait(()=>mechState.cast && !mechState.cast.channel);
        }else{
            await wait(()=>mechState.cast?.charge>=18 && !mechState.cast.beats);
            await page.screenshot({path:path.join(out,'charge.png')});
            await page.keyboard.up('KeyC');await wait(()=>mechState.cast?.fired && mechState.targetAction==='Down');
        }
        await tap('KeyP');await wait(()=>mechState.page==='Parts');
    }
 }
 await tap('Enter');await wait(()=>mechState.page==='Desk' && mechState.skill===5);
 await tap('KeyO');await wait(()=>mechState.page==='Brief');await tap('KeyE');await tap('ArrowDown');await tap('Space');await tap('KeyP');await wait(()=>mechState.page==='Fight' && mechState.duo && mechState.map===1);
 await page.keyboard.down('ArrowUp');await page.waitForTimeout(580);await page.keyboard.up('ArrowUp');
 await wait(()=>mechState.ready);await page.evaluate(()=>{window.recorded=[];window.snapDuel=true});
 await tap('KeyC');await wait(()=>mechState.cooldown>0);await wait(()=>mechState.cast?.id===5 && mechState.cast.fired);
 await page.keyboard.down('Space');await page.waitForTimeout(850);await page.keyboard.down('ArrowRight');
 await page.screenshot({path:path.join(out,'match.png')});
 await page.waitForTimeout(1400);await page.keyboard.up('ArrowRight');await page.keyboard.up('Space');
 const match=await page.evaluate(()=>{window.snapDuel=false;return window.recorded});
 const dir=path.join(out,'motion-match');await fs.mkdir(dir,{recursive:true});
 for(let i=0;i<match.length;i++)await fs.writeFile(path.join(dir,String(i).padStart(3,'0')+'.jpg'),Buffer.from(match[i].src.split(',')[1],'base64'));
 await fs.writeFile(path.join(dir,'timing.json'),JSON.stringify(match.map(({tick,cast})=>({tick,cast}))));
 assert.deepEqual(errors,[]);console.log('PASS: six inline previews, replay and no equip before A; six manual trials; equipped flywheel in a scored match.');
}finally{await browser.close()}
