import { test, expect } from '@playwright/test';

test('Today button sets last used to today', async ({ page }) => {
  const filaments = await (await page.request.get('/api/v1/filament')).json();
  const res = await page.request.post('/api/v1/spool', {
    data: {
      filament_id: filaments[0].id,
      colors: [{ r: 10, g: 20, b: 30, a: 255 }],
      initial_weight: 1200,
      net_weight: 1000,
    },
  });
  const id = (await res.json()).spool.id;
  await page.request.patch(`/api/v1/spool/${id}`, { data: { last_used: '2020-01-01T00:05:00Z' } });

  await page.goto(`/spools/${id}/edit`);
  const input = page.locator('label', { hasText: 'Last used' }).locator('input[type=date]');
  await expect(input).toHaveValue('2020-01-01');
  await page.getByTitle('Set to today').first().click();
  await expect(input).toHaveValue(new Date().toISOString().slice(0, 10));
});
