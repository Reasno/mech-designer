import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createRequire} from 'node:module';
const {chromium}=createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT||'playwright');
const out=process.env.MECH_SHOTS||'/tmp/mech-seawall';await fs.mkdir(out,{recursive:true});
const browser=await chromium.launch({headless:true,executablePath:process.env.MECH_BROWSER||undefined,args:['--enable-unsafe-swiftshader']});
try {
  const page=await browser.newPage({viewport:{width:640,height:480},deviceScaleFactor:1});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  const at=k=>page.waitForFunction(v=>window.mechState?.page===v,k);
  const tap=async k=>{await page.keyboard.down(k);await page.waitForTimeout(75);await page.keyboard.up(k);await page.waitForTimeout(70)};
  await page.goto((process.env.MECH_PLAY_URL||'http://127.0.0.1:4294/')+'?playtest=1');
  await at('Desk');const equipped=await page.evaluate(()=>mechState.visual);
  await tap('Enter');await at('Parts');
  for(let i=0;i<6 && await page.evaluate(()=>mechState.visual[0]!==4);i++)await tap('ArrowDown');
  assert.equal(await page.evaluate(()=>mechState.visual[0]),4);
  await page.screenshot({path:path.join(out,'seawall-workbench.png')});
  await tap('KeyU');await at('Fight');assert.equal(await page.evaluate(()=>mechState.bots),2);
  await page.keyboard.down('KeyQ');
  const before=await page.evaluate(()=>({hp:mechState.targetHp,z:mechState.slots[1].z}));
  await page.screenshot({path:path.join(out,'seawall-block.png')});
  // A close foe auto-fires the shove while guard is held; no melee key is needed.
  await page.waitForFunction(hp=>mechState.targetHp<hp,before.hp,{timeout:30000});
  await page.keyboard.up('KeyQ');
  await page.screenshot({path:path.join(out,'seawall-push.png')});
  await page.waitForFunction(()=>mechState.action==='Idle');
  const after=await page.evaluate(()=>({hp:mechState.targetHp,z:mechState.slots[1].z}));
  assert(after.z>before.z+0.5);assert(!await page.evaluate(()=>mechState.shieldCounter));
  await tap('KeyP');await at('Parts');await tap('KeyJ');await at('Desk');
  assert.deepEqual(await page.evaluate(()=>mechState.visual),equipped);assert.deepEqual(errors,[]);
  console.log(JSON.stringify({before,after,displacement:after.z-before.z}));
}finally {await browser.close()}
