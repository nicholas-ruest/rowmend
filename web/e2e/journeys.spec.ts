import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';

let problems: string[] = [];

test.beforeEach(async ({ page }) => {
  problems = [];
  page.on('console', (m) => m.type() === 'error' && problems.push(m.text()));
  page.on('pageerror', (e) => problems.push(e.message));
  page.on('response', (r) => r.status() >= 400 && problems.push(`${r.status()} ${r.url()}`));
  await page.goto('./');
  await expect(page.getByRole('heading', { name: 'Rowmend' })).toBeVisible();
});

test.afterEach(() => expect(problems).toEqual([]));

const headline = (page: Page) => page.locator('.headline');

/** Secondary actions sit behind Menu on phones. */
async function tool(page: Page, name: string) {
  const button = page.getByRole('button', { name, exact: true });
  if (!(await button.isVisible())) await page.getByRole('button', { name: 'Menu' }).click();
  await button.click();
}

/** Decides every conflict the queue asks for, always taking the new platform value when offered. */
async function settle(page: Page): Promise<number> {
  let n = 0;
  const next = page.getByRole('button', { name: 'Next decision' });
  while (await next.isVisible()) {
    await next.click();
    await page.locator('[role="radio"]:focus').press('2');
    n += 1;
    expect(n).toBeLessThan(60);
  }
  return n;
}

test('decide what matters, then export the merged file and a reverse patch', async ({ page }, info) => {
  await expect(headline(page)).toContainText('can still change a check');
  const total = Number((await headline(page).textContent())?.match(/of (\d+)/)?.[1]);
  await page.screenshot({ path: `test-results/${info.project.name}-start.png` });
  const reviews = await settle(page);
  expect(reviews).toBeGreaterThan(0);
  expect(reviews).toBeLessThan(total);
  await expect(headline(page)).toContainText('Every check now has one possible answer');
  await page.screenshot({ path: `test-results/${info.project.name}-settled.png` });
  await page.getByRole('button', { name: 'Export', exact: true }).click();
  const [file] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Merged CSV' }).click()]);
  expect(await readFile((await file.path()) as string, 'utf8')).toContain('AC-1001,');
  const [patch] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Reverse patch to legacy' }).click()]);
  expect(JSON.parse(await readFile((await patch.path()) as string, 'utf8')).steps.length).toBeGreaterThan(0);
});

test('a broken export and a bad rule leave accepted work unchanged', async ({ page }) => {
  await page.getByRole('button', { name: 'Next decision' }).click();
  await page.locator('[role="radio"]:focus').press('2');
  const before = await headline(page).textContent();
  await tool(page, 'Open exports');
  await page.locator('#right').fill('[{"account":');
  await page.getByRole('button', { name: 'Merge these exports' }).click();
  await expect(page.getByRole('dialog').getByRole('alert')).toContainText('Your current work is unchanged');
  await page.locator('#right').fill('[{"account":"A","x":1},{"account":"A","x":2}]');
  await page.locator('#left').fill('account,x\nA,1\n');
  await page.getByRole('button', { name: 'Merge these exports' }).click();
  await expect(page.getByRole('dialog').getByRole('alert')).toContainText('appears more than once');
  await page.getByRole('button', { name: 'Close' }).click();
  await expect(headline(page)).toHaveText(before as string);

  await tool(page, 'Rules');
  const code = page.locator('.monaco-editor').first();
  await expect(code).toBeVisible();
  await code.click();
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.insertText('def resolve(key, column, sides): return 9');
  await page.getByRole('button', { name: 'Apply rules' }).click();
  await expect(page.getByRole('dialog').getByRole('alert')).toContainText('Nothing was applied');
  await page.getByRole('button', { name: 'Close' }).click();
  await expect(headline(page)).toHaveText(before as string);
});

test('decisions survive reload, undo, save and restore', async ({ page }) => {
  await tool(page, 'Rules');
  await expect(page.locator('.monaco-editor').first()).toBeVisible();
  await page.getByRole('button', { name: 'Apply rules' }).click();
  await expect(page.locator('.message')).toContainText('Rules decided');
  const after = (await headline(page).textContent()) as string;
  const [saved] = await Promise.all([page.waitForEvent('download'), tool(page, 'Save')]);
  const path = (await saved.path()) as string;
  await page.reload();
  await expect(headline(page)).toHaveText(after);
  await tool(page, 'Reset sample');
  await expect(headline(page)).not.toHaveText(after);
  await expect(page.getByText('Decision history (0)')).toBeVisible();
  const [chooser] = await Promise.all([page.waitForEvent('filechooser'), tool(page, 'Restore')]);
  await chooser.setFiles(path);
  await expect(headline(page)).toHaveText(after);
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(page.locator('.message')).toContainText('Reopened');
});

test('keyboard decisions, accessibility and no horizontal overflow', async ({ page }, info) => {
  await page.keyboard.press('n');
  const radio = page.locator('[role="radio"]:focus');
  await expect(radio).toHaveCount(1);
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press(' ');
  await expect(page.locator('[role="radio"][aria-checked="true"]')).toHaveCount(1);
  await expect(page.locator('[role="radio"]:focus')).toHaveAttribute('aria-checked', 'true');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  const results = await new AxeBuilder({ page }).analyze();
  expect(results.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)).toEqual([]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
  if (info.project.name === 'mobile') {
    await page.getByRole('button', { name: /^Record \d+ of \d+$/ }).click();
    await page.screenshot({ path: 'test-results/mobile-list.png' });
    await page.locator('.nav-item').nth(2).click();
    await expect(page.locator('.navigator')).toBeHidden();
  }
});
