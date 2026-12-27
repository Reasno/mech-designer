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
    // Row 8 opens the library; the restored bench focus may already sit there.
    const gotoLibrary = async () => {
        const row = await page.evaluate(() => globalThis.mechState.row);
        for (let i = 0; i < (row - 8 + 10) % 10; i++) await tap('ArrowUp');
        await tap('Enter');
        await at('Library');
    };
    const saved = () => page.evaluate(async () => JSON.parse(await gizletInput.storage.getItem('mech.designer')));
    const shot = name => page.screenshot({ path: path.join(out, name + '.png') });
    const verifyBattleName = async (name, label) => {
        await tap('KeyO');
        await at('Brief');
        await shot(label + '-setup');
        await tap('KeyP');
        await at('Fight');
        assert.equal(await page.evaluate(() => mechState.botNames[0]), name);
        await shot(label + '-battle');
        await tap('KeyP');
        await at('Pause');
        await choose('ArrowDown');
        await at('Desk');
    };

    await page.goto(url + '?playtest=1');
    await at('Desk');
    await shot('workshop');
    await verifyBattleName('工作台机甲', 'bench-new');
    await choose('ArrowRight');
    await at('Name');
    await tap('KeyU');
    await shot('callsign');
    await tap('KeyP');
    await at('Desk');
    const original = (await saved()).entries[0];
    const callsign = /^(风暴|黑潮|深渊|赤礁|铁幕|断浪|寒锋|霜海|雷云|残阳|熔炉|北岬|深锚|逆潮|沉雷|苍穹)(先锋|守望|猎手|行者|壁垒|巡卫|卫士|追猎)$/;
    assert.match(original.design.name, callsign);
    await verifyBattleName(original.design.name, 'bench-saved');

    await tap('Enter');
    await at('Parts');
    await choose('ArrowDown');
    await at('Desk');
    await verifyBattleName('工作台机甲', 'bench-edited');
    await choose('ArrowRight');
    await at('Desk');
    const updated = (await saved()).entries;
    assert.equal(updated.length, 1);
    assert.equal(updated[0].id, original.id);
    assert.notDeepEqual(updated[0].design.parts, original.design.parts);
    await verifyBattleName(original.design.name, 'bench-resaved');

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
    await gotoLibrary();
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
    assert.deepEqual(libraryCopy[2].design, { ...copies[0].design, name: copies[0].design.name + 'V2' });

    // Returning to the desk after saving resets focus to the first row.
    await gotoLibrary();
    // Select renames the selected slot; the career record is untouched.
    const career = { kills: 9, deaths: 4, wins: 5, matches: 10 };
    await page.evaluate(d => {
        const g = JSON.parse(gizletInput.storage.getItem('mech.designer'));
        g.entries[0].stats = d;
        gizletInput.storage.setItem('mech.designer', JSON.stringify(g));
    }, career);
    await page.reload();
    await at('Desk');
    // The library row was focused when the bench snapshot was last written.
    await gotoLibrary();
    await tap('KeyO');
    await at('Name');
    await tap('KeyU');
    await tap('KeyP');
    await at('Library');
    const renamed = (await saved()).entries[0];
    assert.match(renamed.design.name, callsign);
    assert.deepEqual(renamed.stats, career);
    assert.equal((await saved()).entries.length, 3);
    await tap('KeyJ');
    await at('Desk');

    await choose('ArrowUp');
    await at('Brief');

    // Randomizing an existing slot rolls an owned livery and keeps the name.
    const painted = {
        schema: 1, next: 3, seen: Array(972).fill(0), unlocked: [3, 11],
        entries: [
            { id: 1, design: { name: '苍隼一号', parts: [4, 4, 1, 2, 5], livery: 11 } },
            { id: 2, design: { name: '朱漆试作', parts: [5, 4, 3, 5, 4], livery: 1 } },
        ],
    };
    await page.evaluate(d => gizletInput.storage.setItem('mech.designer', JSON.stringify(d)), painted);
    await page.reload();
    await at('Desk');
    for (let i = 0; i < 8; i++) await tap('ArrowDown');
    await tap('Enter');
    await at('Library');
    await shot('garage-livery');
    await tap('Enter');
    await at('Desk');
    assert.equal((await page.evaluate(() => globalThis.mechState)).livery, 11);
    const owned = new Set([0, 3, 11]);
    for (let i = 0; i < 12; i++) {
        await tap('KeyU');
        assert.ok(owned.has((await page.evaluate(() => globalThis.mechState)).livery));
    }
    await choose('ArrowRight');
    await at('Desk');
    const repainted = await saved();
    assert.equal(repainted.entries.length, 2);
    assert.equal(repainted.entries[0].id, 1);
    assert.equal(repainted.entries[0].design.name, '苍隼一号');
    assert.ok(owned.has(repainted.entries[0].design.livery));

    assert.deepEqual(errors, []);
    console.log('PASS: themed names, Save, Save As, garage copy, livery display, owned-only random livery, reload and opening battle setup.');
} finally {
    await browser.close();
}
