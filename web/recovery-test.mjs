import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)(process.env.MECH_PLAYWRIGHT || 'playwright');
const url = process.env.MECH_PLAY_URL || 'http://127.0.0.1:4190/';
const browser = await chromium.launch({
    executablePath: process.env.MECH_BROWSER || undefined,
    headless: true,
    args: ['--enable-unsafe-swiftshader'],
});
try {
    const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    const wait = fn => page.waitForFunction(fn, null, { timeout: 15000 });
    await page.addInitScript(() => {
        let state;
        window.recoveryQa = { buttons: [], run: null };
        Object.defineProperty(navigator, 'getGamepads', { value: () => [{
            id: 'Recovery QA', index: 0, connected: true, mapping: 'standard',
            timestamp: performance.now(), axes: [0, 0, 0, 0],
            buttons: Array.from({ length: 17 }, (_, button) => {
                const pressed = recoveryQa.buttons.includes(button);
                return { pressed, touched: pressed, value: Number(pressed) };
            }),
        }] });
        Object.defineProperty(window, 'mechState', { get: () => state, set: s => {
            state = s;
            const qa = recoveryQa;
            const run = qa.run;
            if (!run || run.done || s.page !== 'Fight') return;
            // Change controller input on a rendered simulation checkpoint.
            const { action, tick, guarding, parry, recoveryCancel } = s;
            if (run.kind === 'flight') {
                if (action === 'Takeoff') {
                    run.takeoff = true;
                    qa.buttons = [];
                } else if (action === 'Land' && !recoveryCancel) {
                    run.landed = !guarding;
                    qa.buttons = [4];
                } else if (run.landed && guarding) {
                    run.done = true;
                    run.parry = parry;
                    qa.buttons = [];
                }
                return;
            }
            if (action === 'Sub' || action === 'Skill') run.started = true;
            if (action === run.recovery && !recoveryCancel && run.early == null) {
                qa.buttons = [6];
                run.early = tick;
            } else if (run.early != null && tick > run.early && !run.released) {
                run.released = true;
                run.blocked = action === run.recovery;
                qa.buttons = [];
            } else if (action === run.recovery && recoveryCancel && run.released) {
                qa.buttons = [6];
                run.late = true;
            } else if (action === 'Step') {
                run.done = true;
                qa.buttons = [];
            } else if (action === 'Skill') {
                qa.buttons = [];
            }
        } });
    });
    const buttons = async (...held) => {
        const frame = await page.evaluate(held => {
            recoveryQa.buttons = held;
            return mechState.frame;
        }, held);
        await page.waitForFunction(previous => mechState.frame > previous + 3, frame);
    };
    const tap = async button => { await buttons(button); await buttons(); };
    const run = async (kind, button, recovery) => {
        await page.evaluate(({ kind, button, recovery }) => {
            recoveryQa.run = { kind, recovery };
            recoveryQa.buttons = [button];
        }, { kind, button, recovery });
        try {
            await wait(() => recoveryQa.run?.done);
        } catch (error) {
            console.error(await page.evaluate(() => ({ run: recoveryQa.run, action: mechState.action })));
            throw error;
        }
        return page.evaluate(() => recoveryQa.run);
    };
    await page.goto(`${url}?playtest=1`);
    await wait(() => window.mechState?.page === 'Desk');
    for (let i = 0; i < 3; i++) await tap(13);
    assert.equal(await page.evaluate(() => mechState.row), 3);
    await tap(1);
    await wait(() => mechState.page === 'Parts');
    await tap(2);
    await wait(() => mechState.page === 'Fight' && mechState.ready);

    const flight = await run('flight', 0);
    assert(flight.takeoff && flight.landed && !flight.parry);

    const sub = await run('sub', 5, 'Sub');
    assert(sub.started && sub.blocked && sub.late);
    await tap(9);
    await wait(() => mechState.page === 'Parts');
    await tap(0);
    await wait(() => mechState.page === 'Desk');

    await tap(13);
    await tap(1);
    await wait(() => mechState.page === 'Parts');
    for (let i = 0; i < 6 && await page.evaluate(() => mechState.skill) !== 3; i++) {
        await tap(13);
    }
    assert.equal(await page.evaluate(() => mechState.skill), 3);
    await tap(2);
    await wait(() => mechState.page === 'Fight' && mechState.ready);
    const skill = await run('skill', 7, 'SkillRecover');
    assert(skill.started && skill.blocked && skill.late);
    assert.deepEqual(errors, []);
    console.log('PASS: takeoff, landing and late L1; early/late L2 for R1 and R2 at 640×480.');
} finally {
    await browser.close();
}
