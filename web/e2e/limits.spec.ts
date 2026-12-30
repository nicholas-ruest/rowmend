import { test, expect, type Page } from '@playwright/test';

async function writeRules(page: Page, source: string) {
  await page.goto('./');
  await page.getByRole('button', { name: /Files/ }).click();
  await page.getByRole('button', { name: 'Resolution rules' }).click();
  await page.locator('.code .view-lines').click();
  await page.keyboard.press('ControlOrMeta+a');
  await page.keyboard.press('Delete');
  await page.keyboard.insertText(source);
  await page.getByRole('button', { name: 'Apply rules' }).click();
}

test('a runaway rule is stopped and changes nothing', async ({ page }) => {
  await writeRules(page, 'def resolve(k, c, s):\n    x = 3\n    for i in range(40):\n        x = x * x\n');
  await expect(page.getByRole('alert').filter({ hasText: 'Nothing was applied' })).toBeVisible({ timeout: 10_000 });
  await page.getByRole('button', { name: 'Close' }).click();
  await expect(page.getByText('Decision history (0)')).toBeAttached();
});

test('a broken rule is marked on its line', async ({ page }) => {
  await writeRules(page, 'def resolve(k, c, s):\n    return undefined_name\n');
  await expect(page.getByRole('alert').filter({ hasText: 'Nothing was applied' })).toBeVisible({ timeout: 10_000 });
  await expect(page.locator('.code .squiggly-error')).toBeAttached();
});

test('saved work that cannot be restored is kept', async ({ page }) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem('seeded')) {
      localStorage.setItem('rowmend.workspace.v2', '{"damaged":true}');
      sessionStorage.setItem('seeded', '1');
    }
  });
  await page.goto('./');
  await expect(page.getByText(/could not be restored/)).toBeVisible();
  await page.getByRole('button', { name: /Files/ }).click();
  await expect(page.getByRole('button', { name: 'Download unreadable saved work' })).toBeVisible();
});
