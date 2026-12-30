import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';

async function files(page: Page, name: string) {
  await page.getByRole('button', { name: 'Files' }).click();
  await page.getByRole('button', { name, exact: true }).click();
}

test('a signed receipt accepts the exported file and rejects an edited one', async ({ page }) => {
  await page.goto('./');
  const next = page.getByRole('button', { name: 'Next decision' });
  await expect(next).toBeVisible();
  while (await next.isVisible()) {
    await next.click();
    await page.locator('[role="radio"]:focus').press('2');
  }
  await page.getByRole('button', { name: 'Export', exact: true }).click();
  const grab = async (label: string) => {
    const [d] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: label }).click()]);
    return readFile((await d.path()) as string);
  };
  const csv = await grab('Merged CSV');
  const receipt = await grab('Signed receipt for all of the above');
  await page.getByRole('button', { name: 'Close' }).click();
  await files(page, 'Verify a receipt');
  const payload = (name: string, buffer: Buffer) => ({ name, mimeType: 'text/plain', buffer });
  await page.getByLabel('Receipt', { exact: true }).setInputFiles(payload('r.json', receipt));
  await page.getByLabel('File to check').setInputFiles(payload('m.csv', csv));
  await page.getByRole('button', { name: 'Verify', exact: true }).click();
  await expect(page.locator('.verdict-line')).toContainText('rowmend-merged.csv matches');
  await page.getByLabel('File to check').setInputFiles(payload('m.csv', Buffer.concat([csv, Buffer.from(' ')])));
  await page.getByRole('button', { name: 'Verify', exact: true }).click();
  await expect(page.locator('.verdict-line')).toContainText('has changed since it was signed');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Files' })).toBeFocused();
});

test('long realistic values wrap without horizontal overflow and focus returns', async ({ page }, info) => {
  await page.goto('./');
  const long = 'Northwind-Consolidated-Harbour-Logistics-and-Cold-Storage-Cooperative-of-the-Eastern-Seaboard';
  const email = 'accounts.payable.shared.mailbox.for.all.regional.subsidiaries@northwind-consolidated.example';
  await files(page, 'Open exports');
  await page.locator('#left').fill(`account,company,mrr,note\nAC-1,${long},100,${email}\n`);
  await page.locator('#right').fill(JSON.stringify([{ account: 'AC-1', company: `${long}-LLC`, mrr: 120, note: `x${email}` }]));
  await page.locator('#right-format').selectOption('json');
  await page.locator('#base').fill('');
  await page.locator('#mapping').fill('');
  await page.locator('#checks').fill('sum mrr by company');
  await page.getByRole('button', { name: 'Merge these exports' }).click();
  await expect(page.locator('.headline')).toContainText('can still change a check');
  const overflow = () => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(await overflow()).toBeLessThanOrEqual(0);
  for (const box of await page.locator('.cell').all()) expect(await box.evaluate((n) => n.scrollWidth - n.clientWidth)).toBeLessThanOrEqual(1);
  await page.screenshot({ path: `test-results/${info.project.name}-long.png` });
  await page.getByRole('button', { name: 'Files' }).click();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Files' })).toBeFocused();
});

test('initial, selected and undone states', async ({ page }, info) => {
  await page.goto('./');
  await page.screenshot({ path: `test-results/${info.project.name}-initial.png` });
  await page.getByRole('button', { name: 'Next decision' }).click();
  await page.locator('[role="radio"]:focus').press('2');
  await expect(page.getByText('✓ Kept')).toBeVisible();
  await page.screenshot({ path: `test-results/${info.project.name}-selected.png` });
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(page.getByText('✓ Kept')).toHaveCount(0);
  await page.screenshot({ path: `test-results/${info.project.name}-undone.png` });
});
