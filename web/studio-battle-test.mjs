// Real projectiles remove the barricade before the target can be hit.
import assert from 'node:assert/strict';
import {mkdir} from 'node:fs/promises';
import {createRequire} from 'node:module';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT||'playwright');
const url=process.env.MECH_PLAY_URL||'http://127.0.0.1:4302/';
const out=process.env.MECH_SHOTS||'/tmp/mech-studio-shots';
await mkdir(out,{recursive:true});
const browser=await chromium.launch({headless:true,args:['--enable-unsafe-swiftshader','--autoplay-policy=no-user-gesture-required']});
try {
    const page=await browser.newPage({viewport:{width:640,height:480}});
    const errors=[];page.on('pageerror',e=>errors.push(e.message));
    const wait=fn=>page.waitForFunction(fn,null,{timeout:20000});
    await page.goto(url+'?playtest=1');
    await wait(()=>window.mechState?.page==='Desk' && mechState.frame>=8);
    assert((await page.evaluate(()=>mechState.vertices))>54000);
    await page.screenshot({path:out+'/studio.png'});
    await page.goto(url+'?playtest=1&cover=1');await wait(()=>window.mechState?.page==='Fight');
    const initial=await page.evaluate(()=>mechState.targetHp);
    await page.screenshot({path:out+'/cover-intact.png'});
    await page.keyboard.down('Space');
    await wait(()=>mechState.coverHp[0]>0 && mechState.coverHp[0]<=80);
    assert.equal(await page.evaluate(()=>mechState.targetHp),initial);
    await page.screenshot({path:out+'/cover-cracked.png'});
    await wait(()=>mechState.coverHp[0]===0);
    await page.screenshot({path:out+'/cover-broken.png'});
    await page.keyboard.up('Space');await page.keyboard.down('ArrowUp');
    await wait(()=>mechState.distance<1.85);await page.keyboard.up('ArrowUp');
    await page.keyboard.down('Space');
    await page.waitForFunction(h=>mechState.targetHp<h*0.32 && mechState.targetHp>0,initial);
    await page.keyboard.up('Space');await page.waitForTimeout(320);
    await page.screenshot({path:out+'/armor-wear.png'});
    assert.deepEqual(errors,[]);
    console.log('PASS: workshop detail, intact and cracked cover, open crossing, live armor damage.');
} finally {await browser.close();}
