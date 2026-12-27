import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT || 'playwright');
const url = new URL(process.env.MECH_PLAY_URL || 'http://127.0.0.1:4189/');
url.searchParams.set('playtest', '1');
const out = process.env.MECH_SHOTS || '/tmp/mech-last-standing';
await fs.mkdir(out, { recursive: true });
const browser = await chromium.launch({
    headless: true, executablePath: process.env.MECH_BROWSER || undefined,
    args: ['--enable-unsafe-swiftshader'],
});
try {
    const page = await browser.newPage({ viewport: { width: 640, height: 480 }, deviceScaleFactor: 1 });
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    const at = name => page.waitForFunction(n => window.mechState?.page === n, name);
    const state = () => page.evaluate(() => mechState);
    const tap = async key => {
        await page.keyboard.down(key);
        await page.waitForTimeout(115);
        await page.keyboard.up(key);
        await page.waitForTimeout(100);
    };
    const shot = label => page.screenshot({ path: path.join(out, label + '.png') });
    const setup = async () => {
        await page.goto(url.href);
        await at('Desk');
        await tap('KeyO');
        await at('Brief');
        for (let i = 0; i < 3; i++) await tap('ArrowRight');
        assert.equal((await state()).mode, 'LastStanding');
    };
    const start = async watch => {
        await tap('KeyP');
        await at('Fight');
        const match = await state();
        assert.equal(match.lastStanding, true);
        assert.equal(match.spectate, watch);
        assert.deepEqual(match.slots.map(slot => slot.team), [0, 1, 2, 3]);
        assert.ok(match.slots.every(slot => slot.alive));
    };

    await setup();
    await shot('setup');
    await start(false);
    const target = (await state()).target;
    await tap('KeyU');
    assert.notEqual((await state()).target, target, 'Y must cycle among the three opponents');
    await shot('fight');

    await setup();
    await tap('ArrowDown');
    await tap('ArrowDown');
    await tap('ArrowRight');
    await start(true);
    await tap('KeyE');
    assert.equal((await state()).focus, 1);
    await page.waitForFunction(() => mechState.slots?.filter(bot => !bot.alive).length > 0,
        null, { timeout: 270000 });
    const eliminated = (await state()).slots.map(bot => !bot.alive);
    await shot('elimination');
    await page.waitForFunction(() => mechState.finish?.[0] === mechState.finishDuration && mechState.page === 'Finish',
        null, { timeout: 270000 });
    const end = await state();
    const alive = end.slots.flatMap((bot, index) => bot.alive ? [index] : []);
    assert.ok(alive.length <= 1);
    assert.equal(end.outcome, alive.length ? 'Winner(' + alive[0] + ')' : 'Draw');
    assert.ok(end.slots.every((bot, index) => !eliminated[index] || !bot.alive));
    await tap('KeyP');
    await at('Results');
    assert.equal((await state()).reward, null);
    await shot('results');
    await tap('ArrowUp');
    await tap('ArrowUp');
    await tap('Space');
    await at('Fight');
    assert.ok((await state()).slots.every(bot => bot.alive));
    assert.deepEqual(errors, []);
    console.log('PASS: four independent mechs, target cycling, spectator camera, elimination, survivor result and rematch.');
} finally {
    await browser.close();
}
