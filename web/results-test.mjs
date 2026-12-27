import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT || 'playwright');
const url = process.env.MECH_PLAY_URL || 'http://127.0.0.1:4189/';
const out = process.env.MECH_SHOTS || '/tmp/mech-results';
await fs.mkdir(out, { recursive: true });
const browser = await chromium.launch({
    headless: true, executablePath: process.env.MECH_BROWSER || undefined,
    args: ['--enable-unsafe-swiftshader'],
});
try {
    const page = await browser.newPage({ viewport: { width: 640, height: 480 }, deviceScaleFactor: 1 });
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    const at = (name) => page.waitForFunction(p => window.mechState?.page === p, name);
    const state = () => page.evaluate(() => window.mechState);
    const tap = async key => {
        await page.keyboard.down(key);
        await page.waitForTimeout(100);
        await page.keyboard.up(key);
        await page.waitForTimeout(90);
    };
    const shot = label => page.screenshot({ path: path.join(out, label + '.png') });
    const variants = [['Duel', 'Light'], ['Duo', 'Line'], ['Duo', 'Heavy'], ['Duel', 'Hover']];
    for (const [i, [mode, label]] of variants.entries()) {
        await page.goto(url + '?playtest=1&finish=' + i);
        await at('Finish');
        const start = await state();
        assert.equal(start.mode, mode);
        assert.equal(start.spectate, i === 2);
        assert.equal(start.finish[2], 1);
        assert.equal(start.replay.angle, 1);
        assert.ok(start.replay.sourceTick < start.tick);
        await page.keyboard.down('Space');
        await tap('KeyJ');
        await page.keyboard.down('KeyP');
        await page.waitForFunction(() => mechState.replay?.angle === 1 && mechState.replay?.offset >= -10);
        await shot(label + '-side');
        await page.waitForFunction(() => mechState.replay?.angle === 2 && mechState.replay?.offset < 0);
        assert.ok((await state()).replay.sourceTick < start.tick);
        await page.waitForFunction(() => mechState.replay?.angle === 2 && mechState.replay?.offset >= 4);
        await shot(label + '-impact');
        await page.waitForFunction(() => mechState.finish && !mechState.replay);
        assert.equal((await state()).tick, start.tick);
        await shot(label + '-pose');
        await page.waitForFunction(() => mechState.finish?.[0] === mechState.finishDuration);
        await page.waitForTimeout(300);
        assert.equal((await state()).page, 'Finish', 'Start held through the animation must not open results');
        await shot(label + '-prompt');
        await page.keyboard.up('KeyP');
        const releasedAt = (await state()).frame;
        await page.waitForFunction(frame => mechState.frame > frame, releasedAt);
        await tap('KeyP');
        await at('Results');
        await shot(label + '-menu');
        await tap('KeyJ');
        await at('Desk');
        await page.keyboard.up('Space');
    }
    await page.goto(url + '?playtest=1&spectate=1');
    await at('Results');
    await tap('ArrowUp');
    await tap('ArrowUp');
    await tap('Space');
    await at('Fight');
    assert.equal((await state()).focus, 0);
    await tap('KeyE');
    assert.equal((await state()).focus, 1, 'R1 advances to the next spectator view');
    await tap('KeyQ');
    assert.equal((await state()).focus, 0, 'L1 goes back');
    await tap('KeyQ');
    assert.equal((await state()).focus, 3, 'L1 wraps to the last living bot');
    assert.deepEqual(errors, []);
    console.log('PASS: four finish poses, fresh Start to open results, one-step rematch and L1/R1 spectator cycling.');
} finally {
    await browser.close();
}
