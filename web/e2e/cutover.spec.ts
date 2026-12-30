import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

let problems: string[] = [];

test.beforeEach(async ({ page }) => {
  problems = [];
  page.on('console', (m) => m.type() === 'error' && problems.push(m.text()));
  page.on('pageerror', (e) => problems.push(e.message));
  await page.goto('./');
  await expect(page.getByRole('heading', { name: 'Rowmend' })).toBeVisible();
});

test.afterEach(() => expect(problems).toEqual([]));

async function open(page: Page, part: string) {
  const panel = page.locator(`details[data-part="${part}"]`);
  if ((await panel.getAttribute('open')) === null) await panel.locator('summary').click();
  return panel;
}

async function tool(page: Page, name: string) {
  await page.getByRole('button', { name: 'Files' }).click();
  await page.getByRole('button', { name, exact: true }).click();
}

async function settle(page: Page) {
  const next = page.getByRole('button', { name: 'Next decision' });
  for (let i = 0; i < 60 && (await next.isVisible()); i += 1) {
    await next.click();
    await page.locator('[role="radio"]:focus').press('2');
  }
}

test('a systematic difference, two-person sign-off and a drift preflight', async ({ page }, info) => {
  const patterns = await open(page, 'patterns');
  await expect(patterns).toContainText('new is legacy + 1');
  await patterns.getByRole('button', { name: /^Keep new for \d+ Seats/ }).click();
  await expect(page.locator('.message')).toContainText('conflicts together');
  await expect(patterns).toContainText('All decided');
  await settle(page);

  const signoff = await open(page, 'signoff');
  await signoff.getByLabel('Your name').fill('Ana');
  await signoff.getByRole('button', { name: 'Submit for approval' }).click();
  await signoff.getByLabel('Approver name (someone else)').fill('ana');
  await signoff.getByRole('button', { name: 'Approve' }).click();
  await expect(page.locator('.message')).toContainText('different person');
  await signoff.getByLabel('Approver name (someone else)').fill('Bo');
  await signoff.getByRole('button', { name: 'Approve' }).click();
  await expect(signoff).toContainText('approved by Bo');
  await signoff.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `test-results/${info.project.name}-approved.png` });
  await page.reload();
  await expect(await open(page, 'signoff')).toContainText('approved by Bo');

  await tool(page, 'Preflight a fresh export');
  await page.getByRole('button', { name: 'Run preflight' }).click();
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByRole('status')).toContainText('Preflight clean');
  const fresh = dialog.locator('#fresh');
  await fresh.fill((await fresh.inputValue()).replace('"mrr":560', '"mrr":1').replace('"status":"cancelled"', '"status":"paused"'));
  await page.getByRole('button', { name: 'Run preflight' }).click();
  await expect(dialog.getByRole('status')).toContainText('drifted');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Files' })).toBeFocused();

  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(await open(page, 'signoff')).toContainText('Approval withdrawn');
});

test('long values compare side by side, fit the screen and return focus', async ({ page }, info) => {
  await tool(page, 'Open exports');
  const long = (s: string) => `${s} Quillback Laboratories International Holdings and Subsidiary Partnerships (EMEA)`;
  await page.locator('#left').fill(`id,name\nA-1,${long('The')}\n`);
  await page.locator('#left-format').selectOption('csv');
  await page.locator('#right').fill(JSON.stringify([{ id: 'A-1', name: long('New') }]));
  await page.locator('#base').fill('');
  await page.locator('#key').fill('id');
  await page.locator('#mapping').fill('');
  await page.locator('#checks').fill('count where name = "x" by id');
  await page.getByRole('button', { name: 'Merge these exports' }).click();
  expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
  const compare = page.getByRole('button', { name: 'Compare legacy and new side by side' });
  await compare.click();
  await expect(page.locator('.monaco-diff-editor')).toBeVisible();
  await expect(page.getByRole('dialog')).toContainText('Compare Name · A-1');
  await page.screenshot({ path: `test-results/${info.project.name}-compare.png` });
  await page.getByRole('button', { name: 'Close' }).click();
  await expect(compare).toBeFocused();
});

test('rules are checked while typing and completed from the data', async ({ page }) => {
  await tool(page, 'Resolution rules');
  const code = page.locator('.monaco-editor').first();
  await code.click();
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.insertText('def resolve(key, column, sides):\n    unused = 1\n    return None\n');
  await expect(page.locator('.squiggly-warning').first()).toBeAttached();
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.insertText('x = (');
  await expect(page.locator('.squiggly-error').first()).toBeAttached();
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.press('Backspace');
  await page.keyboard.type('"compa');
  await page.keyboard.press('Control+Space');
  await expect(page.locator('.suggest-widget')).toContainText('company');
  const results = await new AxeBuilder({ page }).exclude('.monaco-editor').analyze();
  expect(results.violations.map((v) => v.id)).toEqual([]);
});
