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
    const at=name=>page.waitForFunction(name=>window.mechState?.page===name,name);
    const tap=async key=>{await page.keyboard.down(key);await page.waitForTimeout(85);await page.keyboard.up(key);await page.waitForTimeout(85)};
    await page.goto(url+'?playtest=1');await at('Desk');
    const initial=await page.evaluate(()=>mechState.visual);
    for(let slot=0;slot<4;slot++){
        if(slot)await tap('ArrowDown');
        await tap('Enter');await at('Parts');
        const seen=new Set();
        for(let n=0;n<6;n++){
            const id=await page.evaluate(slot=>mechState.visual[slot],slot);
            assert(!seen.has(id));seen.add(id);
            await page.screenshot({path:out+'/slot-'+slot+'-'+id+'.png'});
            await tap('KeyU');await at('Fight');
            const start=await page.evaluate(()=>mechState.pos);
            await page.keyboard.down('ArrowRight');await page.waitForTimeout(300);await page.keyboard.up('ArrowRight');
            assert(Math.hypot(...(await page.evaluate(()=>mechState.pos)).map((v,k)=>v-start[k]))>0.15);
            await tap('KeyP');await at('Parts');
            assert.equal(await page.evaluate(slot=>mechState.visual[slot],slot),id);
            await tap('ArrowDown');
        }
        await tap('KeyJ');await at('Desk');
        assert.deepEqual(await page.evaluate(()=>mechState.visual),initial);
        console.log('PASS slot',slot,'six trials, return and cancel');
    }
    assert.deepEqual(errors,[]);
} finally {await browser.close();}
