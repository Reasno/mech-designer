import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT || 'playwright');
const url = process.env.MECH_PLAY_URL || 'http://127.0.0.1:4190/';
const out = process.env.MECH_SHOTS || '/tmp/mech-supply';
await fs.mkdir(out, { recursive: true });
const browser = await chromium.launch({
    executablePath: process.env.MECH_BROWSER || undefined,
    headless: true,
    args: ['--enable-unsafe-swiftshader'],
});

try {
    const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    const wait = predicate => page.waitForFunction(predicate, undefined, { timeout: 20000 });
    const shot = filename => page.screenshot({ path: path.join(out, filename) });
    await page.goto(new URL('?playtest=1&supply=0', url).href);
    await wait(() => window.mechState?.supplies?.[0]?.[1][1] < 2.65 && !mechState.supplies[0][2]);
    assert.equal(await page.evaluate(() => mechState.supplies[0][0]), 3000);
    await shot('supply-descent.png');
    await wait(() => mechState.supplies?.[0]?.[2]);
    await shot('supply-landed.png');
    await page.keyboard.down('ArrowUp');
    try {
        await wait(() => !!mechState.supplyPickups[0]);
    } finally {
        await page.keyboard.up('ArrowUp');
    }
    const player = await page.evaluate(() => mechState);
    assert.deepEqual(player.supplyPickups[0].slice(1), [50, 'Awakening']);
    assert.equal(player.meter, 75);
    assert.equal(player.supplies.length, 0);
    assert.equal(player.supplyPickups[1], null);
    await shot('supply-player.png');

    await page.goto(new URL('?playtest=1&supply=1', url).href);
    await wait(() => !!window.mechState?.supplyPickups?.[1]);
    const ai = await page.evaluate(() => mechState);
    assert.equal(ai.supplyPickups[1][2], 'Repair');
    assert(ai.supplyPickups[1][1] > 0);
    assert(ai.supplyPickups[1][0] < 3261, 'AI should collect before touchdown');
    assert.equal(ai.supplyPickups[0], null);
    assert.equal(ai.supplies.length, 0);
    await shot('supply-ai.png');
    assert.deepEqual(errors, []);
    console.log('PASS: descending crate, ground pickup at', player.supplyPickups[0][0],
        'and AI airborne repair at', ai.supplyPickups[1][0]);
} finally {
    await browser.close();
}
