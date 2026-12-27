import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT || 'playwright');
const url = new URL(process.env.MECH_PLAY_URL || 'http://127.0.0.1:4189/');
url.searchParams.set('playtest', '1');
const out = process.env.MECH_SHOTS || '/tmp/mech-tournament';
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
    const state = () => page.evaluate(() => window.mechState);
    const tap = async (key, times = 1) => {
        for (let i = 0; i < times; i++) {
            await page.keyboard.down(key);
            await page.waitForTimeout(110);
            await page.keyboard.up(key);
            await page.waitForTimeout(100);
        }
    };
    const shot = label => page.screenshot({ path: path.join(out, label + '.png') });
    const setup = async (mode, watch) => {
        await page.goto(url.href);
        await at('Desk');
        await tap('KeyO');
        await at('Brief');
        const steps = ['Duel', 'Duo', 'Tournament'].indexOf(mode);
        await tap('ArrowRight', steps);
        assert.equal((await state()).mode, mode);
        if (watch) {
            await tap('ArrowDown', 2);
            await tap('ArrowRight');
        }
        assert.equal((await state()).watch, watch);
    };
    for (const mode of ['Duel', 'Duo']) {
        for (const watch of [false, true]) {
            await setup(mode, watch);
            await tap('KeyP');
            await at('Fight');
            assert.equal((await state()).spectate, watch);
        }
    }
    await setup('Tournament', false);
    await tap('KeyP');
    await at('Bracket');
    await tap('Space');
    await at('Fight');
    assert.equal((await state()).spectate, false);

    await setup('Tournament', true);
    await tap('ArrowDown', 8);
    assert.equal((await state()).row, 10);
    await tap('KeyU');
    await shot('setup');
    await tap('KeyP');
    await at('Bracket');
    await shot('bracket');
    await tap('Space');
    await at('Fight');
    assert.equal((await state()).spectate, true);
    await tap('KeyE');
    assert.equal((await state()).focus, 1);
    await tap('KeyP');
    await at('Pause');
    await tap('ArrowDown');
    await tap('Space');
    await at('Bracket');
    const winners = [];
    for (let i = 0; i < 7; i++) {
        const pair = i < 4 ? [2 * i, 2 * i + 1] : winners.slice(2 * (i - 4), 2 * (i - 4) + 2);
        assert.deepEqual((await state()).tournament.pair, pair);
        await tap('KeyI');
        await page.waitForFunction(i => mechState.tournament?.winners[i] != null, i);
        const winner = (await state()).tournament.winners[i];
        assert.ok(pair.includes(winner));
        winners.push(winner);
    }
    const cup = (await state()).tournament;
    assert.equal(cup.next, null);
    assert.equal(cup.champion, winners[6]);
    await shot('champion');
    await tap('Space');
    await at('Brief');
    assert.deepEqual(errors, []);
    console.log('PASS: pilot/watch for all formats, eight roster slots, spectator camera, and seven match advances to champion.');
} finally {
    await browser.close();
}
