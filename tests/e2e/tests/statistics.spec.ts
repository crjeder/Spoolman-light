import { test, expect } from '@playwright/test';

test.describe('Statistics page', () => {
  test('shows material rows and switches to archived', async ({ page }) => {
    await page.goto('/spools');
    await page.click('nav.sidebar a[href="/statistics"]');
    await expect(page.locator('h1')).toContainText('Statistics');

    const rows = page.locator('table.data-table tbody tr');
    await expect(rows.first()).toBeVisible();
    await expect(page.locator('table.data-table tfoot tr')).toContainText('All');
    await expect(page.getByRole('button', { name: 'Current' })).toHaveAttribute('aria-pressed', 'true');
    const current = await page.locator('table.data-table').innerText();

    await page.getByRole('button', { name: 'Archived' }).click();
    await expect(page.locator('table.data-table')).not.toHaveText(current, { useInnerText: true });
  });
});
