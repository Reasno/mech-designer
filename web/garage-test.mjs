import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT || 'playwright');
const url = process.env.MECH_PLAY_URL || 'http://127.0.0.1:4189/';
const out = process.env.MECH_SHOTS || '/tmp/mech-garage';
await fs.mkdir(out, { recursive: true });
const browser = await chromium.launch({
    headless: true, executablePath: process.env.MECH_BROWSER || undefined,
    args: ['--enable-unsafe-swiftshader'],
});
try {
    const page = await browser.newPage({ viewport: { width: 640, height: 480 }, deviceScaleFactor: 1 });
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    const at = name => page.waitForFunction(p => window.mechState?.page === p, name);
    const tap = async key => {
        await page.keyboard.down(key);
        await page.waitForTimeout(100);
        await page.keyboard.up(key);
        await page.waitForTimeout(100);
    };
    const choose = async (...keys) => {
        for (const key of keys) await tap(key);
        await tap('Enter');
    };
    const saved = () => page.evaluate(async () => JSON.parse(await gizletInput.storage.getItem('mech.designer')));
    const shot = name => page.screenshot({ path: path.join(out, name + '.png') });

    await page.goto(url + '?playtest=1');
    await at('Desk');
    await shot('workshop');
    await choose('ArrowRight');
    await at('Name');
    await tap('KeyU');
    await shot('callsign');
    await tap('KeyP');
    await at('Desk');
    const original = (await saved()).entries[0];
    const callsign = /^(风暴|黑潮|深渊|赤礁|铁幕|断浪|寒锋|霜海|雷云|残阳|熔炉|北岬|深锚|逆潮|沉雷|苍穹)(先锋|守望|猎手|行者|壁垒|巡卫|卫士|追猎)$/;
    assert.match(original.design.name, callsign);

    await tap('Enter');
    await at('Parts');
    await choose('ArrowDown');
    await at('Desk');
    await choose('ArrowRight');
    await at('Desk');
    const updated = (await saved()).entries;
    assert.equal(updated.length, 1);
    assert.equal(updated[0].id, original.id);
    assert.notDeepEqual(updated[0].design.parts, original.design.parts);

    await choose('ArrowRight', 'ArrowDown');
    await at('Name');
    await tap('KeyU');
    await tap('KeyJ');
    await at('Desk');
    assert.deepEqual((await saved()).entries, updated);
    await choose();
    await at('Name');
    await tap('KeyU');
    await tap('KeyP');
    await at('Desk');
    const copies = (await saved()).entries;
    assert.equal(copies.length, 2);
    assert.deepEqual(copies[0], updated[0]);
    assert.notEqual(copies[0].id, copies[1].id);
    assert.match(copies[1].design.name, callsign);
    assert.notEqual(copies[0].design.name, copies[1].design.name);
    assert.deepEqual(copies[0].design.parts, copies[1].design.parts);

    await page.reload();
    await at('Desk');
    await choose('ArrowUp', 'ArrowUp');
    await at('Library');
    await shot('garage');
    assert.deepEqual((await saved()).entries, copies);
    await tap('KeyU');
    await at('Name');
    await tap('KeyP');
    await at('Desk');
    const libraryCopy = (await saved()).entries;
    assert.deepEqual(libraryCopy.slice(0, 2), copies);
    assert.equal(libraryCopy.length, 3);
    assert.notEqual(libraryCopy[2].id, copies[0].id);
    assert.deepEqual(libraryCopy[2].design, copies[0].design);
    await choose('ArrowUp');
    await at('Brief');
    assert.deepEqual(errors, []);
    console.log('PASS: themed names, Save, Save As, garage copy, reload and opening battle setup.');
} finally {
    await browser.close();
}
