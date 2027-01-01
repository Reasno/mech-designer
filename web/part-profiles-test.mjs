// Exercise public candidate trials for all four physical equipment slots without equipping.
import assert from 'node:assert/strict';
import {mkdir} from 'node:fs/promises';
import {createRequire} from 'node:module';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT || 'playwright');
const url=process.env.MECH_PLAY_URL || 'http://127.0.0.1:4190/';
const out=process.env.MECH_SHOTS || '/tmp/mech-part-trials';
await mkdir(out,{recursive:true});
const browser=await chromium.launch({headless:true,executablePath:process.env.MECH_BROWSER || undefined,args:['--enable-unsafe-swiftshader']});
try {
    const page=await browser.newPage({viewport:{width:640,height:480}});
    const errors=[];page.on('pageerror',e=>errors.push(e.message));
    await page.addInitScript(()=>{
        let state;
        Object.defineProperty(window,'mechState',{
            get:()=>state,
            set:value=>{
                state=value;
                if(value.diving) window.sawDive=true;
            },
        });
    });
    const at=name=>page.waitForFunction(name=>window.mechState?.page===name,name);
    const tap=async key=>{await page.keyboard.down(key);await page.waitForTimeout(85);await page.keyboard.up(key);await page.waitForTimeout(85)};
    const dive=async shot=>{
        await page.waitForFunction(()=>mechState.action==='Idle' && mechState.height<0.01 && mechState.fuel>=65);
        await page.keyboard.down('KeyJ');
        await page.waitForFunction(()=>mechState.action==='Takeoff');
        const takeoffTick=await page.evaluate(()=>mechState.tick);
        await page.waitForFunction(t=>mechState.tick>=t+21 && mechState.height>2.1,takeoffTick);
        await page.keyboard.up('KeyJ');
        const frame=await page.evaluate(()=>mechState.frame);
        await page.waitForFunction(f=>mechState.frame>=f+3,frame);
        await page.evaluate(()=>{window.sawDive=false});
        await page.keyboard.down('KeyJ');
        await page.waitForFunction(()=>window.sawDive);
        await page.keyboard.up('KeyJ');
        await page.screenshot({path:out+'/'+shot+'.png'});
        await page.waitForFunction(()=>mechState.action==='Idle' && mechState.height<0.01);
    };
    await page.goto(url+'?playtest=1');await at('Desk');
    const initial=await page.evaluate(()=>mechState.visual);
    await tap('KeyO');await at('Brief');
    await tap('ArrowDown');await tap('ArrowRight');
    await page.waitForFunction(()=>mechState.map===1);
    await tap('KeyJ');await at('Desk');
    for(let slot=0;slot<4;slot++){
        if(slot)await tap('ArrowDown');
        await tap('Enter');await at('Parts');
        const seen=new Set();
        const count=slot===3?7:6;
        for(let n=0;n<count;n++){
            const id=await page.evaluate(slot=>mechState.visual[slot],slot);
            assert(!seen.has(id));seen.add(id);
            await page.screenshot({path:out+'/slot-'+slot+'-'+id+'.png'});
            await tap('KeyU');await at('Fight');
            const fight=await page.evaluate(()=>mechState);
            assert.equal(fight.partPreview,true);
            assert.equal(fight.battleMap,0);
            assert.equal(fight.map,1);
            assert.equal(fight.spectate,false);
            assert.equal(fight.bots,2);
            assert.equal(fight.botNames[1],'训练靶机');
            if(slot===0 && (id===0 || id===3)){
                await page.keyboard.down('KeyJ');
                await page.waitForFunction(()=>mechState.action==='Takeoff');
                await page.keyboard.up('KeyJ');
                const frame=await page.evaluate(()=>mechState.frame);
                await page.waitForFunction(f=>mechState.frame>=f+2,frame);
                await page.keyboard.down('KeyJ');
                await page.waitForFunction(()=>mechState.action==='Leap');
                await page.keyboard.up('KeyJ');
                await page.waitForFunction(()=>mechState.height>2.3 && mechState.action==='Leap');
                if(id===0) await page.screenshot({path:out+'/approach-leap.png'});
                await page.waitForFunction(()=>mechState.action==='Idle' && mechState.height<0.01);
                const landed=await page.evaluate(()=>mechState);
                assert(landed.distance>=1.1 && landed.distance<1.7);
                assert.equal(landed.targetHp,fight.targetHp);
            }
            if(slot===0 && id===3){
                await page.waitForFunction(()=>mechState.fuel>=65);
                await page.keyboard.down('KeyZ');
                await page.waitForFunction(()=>mechState.targetAction==='Down' && mechState.targetHp<560);
                await page.keyboard.up('KeyZ');
                await page.screenshot({path:out+'/shoulder-impact.png'});
                await dive('shoulder-dive');
                await tap('KeyP');await at('Parts');
                await tap('KeyU');await at('Fight');
                await page.keyboard.down('ArrowUp');
                await page.waitForFunction(()=>mechState.distance<1.35);
                await page.keyboard.up('ArrowUp');
                await page.keyboard.down('KeyI');
                await page.waitForFunction(()=>mechState.meleeStep===4 && mechState.targetHp<560);
                await page.screenshot({path:out+'/shoulder-combo.png'});
                await page.waitForFunction(()=>mechState.targetAction==='Down');
                await page.keyboard.up('KeyI');
                await page.waitForFunction(()=>mechState.action==='Idle');
            }
            if(slot===0 && id===0){
                await tap('KeyP');await at('Parts');
                await tap('KeyU');await at('Fight');
                await page.waitForFunction(()=>mechState.fuel>=65);
                await page.keyboard.down('KeyJ');
                await page.waitForFunction(()=>mechState.firepower>=1.24);
                await page.screenshot({path:out+'/high-ground.png'});
                await page.keyboard.up('KeyJ');
                await page.waitForFunction(()=>mechState.action==='Idle' && mechState.firepower===1);
                await dive('shared-dive');
                assert.equal(await page.evaluate(()=>mechState.targetHp),fight.targetHp);
            }
            const start=await page.evaluate(()=>mechState.pos);
            await page.keyboard.down('ArrowRight');
            try{
                await page.waitForFunction(p=>Math.hypot(...mechState.pos.map((v,k)=>v-p[k]))>0.15,start,{timeout:4000});
            }finally{await page.keyboard.up('ArrowRight');}
            await tap('KeyP');await at('Parts');
            assert.equal(await page.evaluate(slot=>mechState.visual[slot],slot),id);
            await tap('ArrowDown');
        }
        await tap('KeyJ');await at('Desk');
        assert.deepEqual(await page.evaluate(()=>mechState.visual),initial);
        console.log('PASS slot',slot,count,'trials, return and cancel');
    }
    // The target respawns in the same preview; Start is the only return action.
    await tap('Enter');await at('Parts');
    for(let i=0;i<7 && await page.evaluate(()=>mechState.visual[3]!==0);i++) await tap('ArrowDown');
    const candidate=await page.evaluate(()=>mechState.visual);
    assert.equal(candidate[3],0);
    await tap('KeyU');await at('Fight');
    assert.equal(await page.evaluate(()=>mechState.weapon),0);
    await page.screenshot({path:out+'/battle-preview.png'});
    await page.keyboard.down('Space');
    try {
        await page.waitForFunction(()=>mechState.page==='Fight' && !mechState.slots[1].alive,null,{timeout:30000});
    } finally {
        await page.keyboard.up('Space');
    }
    await page.waitForFunction(()=>mechState.page==='Fight' && mechState.slots[1].alive);
    assert.equal(await page.evaluate(()=>mechState.outcome),null);
    await tap('KeyP');await at('Parts');
    assert.deepEqual(await page.evaluate(()=>mechState.visual),candidate);
    await tap('KeyJ');await at('Desk');
    assert.deepEqual(await page.evaluate(()=>mechState.visual),initial);
    console.log('PASS fixed arena and target, respawn without results, Start return, unchanged workbench');
    assert.deepEqual(errors,[]);
} finally {await browser.close();}
