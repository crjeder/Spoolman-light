import { test, expect } from '@playwright/test';

test.describe('Spool table summary line', () => {
  test('is the same on every page and follows the material filter', async ({ page }) => {
    // Pad the inventory so there are at least two pages at 10 / page.
    const [filament] = await (await page.request.get('/api/v1/filament')).json();
    const [location] = await (await page.request.get('/api/v1/location')).json();
    for (let i = 0; i < 11; i++) {
      await page.request.post('/api/v1/spool', {
        data: {
          filament_id: filament.id,
          location_id: location.id,
          colors: [{ r: 10, g: 20, b: 30, a: 255 }],
          initial_weight: 1200,
          net_weight: 1000,
        },
      });
    }

    await page.goto('/spools');
    await page.waitForLoadState('networkidle');
    await page.locator('.pagination select').selectOption('10');

    const summary = page.locator('table.data-table tfoot tr');
    await expect(summary).toContainText(' g');
    const first = await summary.innerText();

    await page.getByTitle('Next page').click();
    await expect(summary).toHaveText(first, { useInnerText: true });

    await page.locator('select.material-filter-select').selectOption({ index: 1 });
    await expect(summary).not.toHaveText(first, { useInnerText: true });
  });
});
