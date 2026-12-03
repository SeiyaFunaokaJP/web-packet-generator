import { expect, test } from '@playwright/test';
import { login } from './helpers';

test('run a traffic test on the null backend and read the result', async ({ page }) => {
  await login(page);

  // The traffic test is the first screen of the "Traffic" section.
  const nav = page.getByRole('navigation', { name: 'Main navigation' }).first();
  await nav.getByRole('link', { name: 'Traffic test' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Traffic test' })).toBeVisible();
  const results = page.getByRole('region', { name: 'Results' });
  await expect(results).toContainText('Start a test to see');

  // Starting without a stream points at what is missing.
  await page.getByText('Advanced', { exact: true }).click();
  await page.getByRole('combobox', { name: 'Backend' }).selectOption('null');
  await page.getByRole('button', { name: 'Start test' }).click();
  await expect(page.getByText('Choose a template for every stream.')).toBeVisible();

  // The template alone would send one packet; the limits on this screen decide.
  await page.getByRole('combobox', { name: 'Template' }).selectOption('protocols-l4-udp');
  await page.getByRole('textbox', { name: 'Rate' }).fill('1000pps');
  await page.getByRole('textbox', { name: 'Duration' }).fill('');
  await page.getByRole('textbox', { name: 'Packet count' }).fill('200');
  await page.getByRole('button', { name: 'Start test' }).click();

  await expect(results).toContainText('Packet count reached', { timeout: 15_000 });
  await expect(results.getByRole('row', { name: /^udp-datagram 200 / })).toBeVisible();
  await expect(results.getByRole('link', { name: 'Job', exact: true })).toBeVisible();

  // The setup and the last result are still there after a reload.
  await page.reload();
  await expect(page.getByRole('combobox', { name: 'Template' })).toHaveValue('protocols-l4-udp');
  await expect(page.getByRole('textbox', { name: 'Packet count' })).toHaveValue('200');
  await expect(page.getByRole('region', { name: 'Results' }).getByRole('row', { name: /^udp-datagram 200 / })).toBeVisible();
});
