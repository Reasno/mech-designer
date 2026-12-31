import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT || 'playwright');
const base = process.env.MECH_PLAY_URL || 'http://127.0.0.1:4189/';
const out = process.env.MECH_SHOTS || '/tmp/mech-awakening';
await fs.mkdir(out, { recursive: true });
const browser = await chromium.launch({
    headless: true,
    executablePath: process.env.MECH_BROWSER || undefined,
    args: ['--enable-unsafe-swiftshader'],
});

try {
    const page = await browser.newPage({ viewport: { width: 640, height: 480 }, deviceScaleFactor: 1 });
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.on('console', m => {
        if (/shader.*(failed|error)/i.test(m.text())) errors.push(m.text());
    });
    await page.addInitScript(() => {
        let snapshot;
        globalThis.awakeningShots = {};
        Object.defineProperty(window, 'mechState', {
            get: () => snapshot,
            set: s => {
                snapshot = s;
                if (s.page !== 'Fight') return;
                const shots = globalThis.awakeningShots;
                const key = s.burstTime > 7.87 ? 'start'
                    : s.burstTime > 0.8 && s.burstTime < 3.7 ? 'active'
                    : s.burstTime === 0 && shots.active ? 'end' : null;
                if (key && !shots[key]) {
                    shots[key] = { tick: s.tick, time: s.burstTime, image: document.querySelector('canvas').toDataURL() };
                }
            },
        });
    });
    for (const [preset, type] of ['机动', '射击', '霸体'].entries()) {
        await page.goto(new URL(`?playtest=1&burst=${preset}`, base).href);
        await page.waitForFunction(() => window.mechState?.page === 'Fight' && mechState.tick > 3);
        const ready = await page.evaluate(() => mechState);
        assert.equal(ready.burstKind, type);
        assert.equal(ready.meter, 100);
        assert.equal(ready.burst, false);
        await page.keyboard.down('KeyO');
        await page.waitForFunction(() => Boolean(awakeningShots.start));
        await page.keyboard.up('KeyO');
        await page.waitForFunction(() => Boolean(awakeningShots.end), null, { timeout: 30000 });
        const { start, active, end } = await page.evaluate(() => awakeningShots);
        assert.ok(start.time > 7.87 && active.time > 0 && end.time === 0);
        assert.ok(end.tick - start.tick >= 470 && end.tick - start.tick <= 483, 'eight seconds of simulated play');
        for (const [key, shot] of Object.entries({ start, active, end })) {
            await fs.writeFile(path.join(out, `awakening-${preset}-${key}.png`), Buffer.from(shot.image.split(',')[1], 'base64'));
        }
        console.log(type, 'started, sustained and expired at', start.tick, active.tick, end.tick);
    }
    assert.deepEqual(errors, []);
} finally {
    await browser.close();
}
