// Layout on a phone, keyboard focus in dialogs and the keyboard use of the hex view.
import { expect, test } from '@playwright/test';
import { addLayers, login } from './helpers';

const PAGES = ['', 'test', 'builder', 'jobs', 'templates', 'rx', 'terminal', 'snmp', 'dhcp', 'settings'];

test('no page is cut off at phone width', async ({ page }) => {
  await login(page);
  await page.setViewportSize({ width: 390, height: 844 });
  for (const path of PAGES) {
    await page.goto(`/${path}`);
    await expect(page.locator('main')).toBeVisible();
    if (path === 'templates') await expect(page.getByRole('heading', { level: 2 }).first()).toBeVisible();
    // Tables may scroll in their own box; anything else must end inside the window.
    const cut = await page.locator('main').evaluate((main) => {
      const scrolls = (e: Element) => /auto|scroll|hidden/.test(getComputedStyle(e).overflowX);
      return [...main.querySelectorAll('*')]
        .filter((e) => {
          const r = e.getBoundingClientRect();
          if (r.width === 0 || r.right <= window.innerWidth + 1) return false;
          for (let p = e.parentElement; p && p !== main; p = p.parentElement) if (scrolls(p)) return false;
          return true;
        })
        .map((e) => `${e.tagName} ${e.className}`)
        .slice(0, 3);
    });
    expect(cut, `/${path}`).toEqual([]);
  }
});

test('Tab stays in an open dialog and focus returns on close', async ({ page }) => {
  await login(page);
  await page.goto('/builder');
  await addLayers(page, ['ethernet2', 'ipv4', 'udp']);
  // Saving a template without a name asks for one.
  const open = page.getByRole('button', { name: 'Save', exact: true });
  await open.click();
  const dialog = page.getByRole('dialog');
  await expect(dialog).toBeVisible();
  for (const key of ['Tab', 'Shift+Tab']) {
    for (let i = 0; i < 8; i++) {
      await page.keyboard.press(key);
      expect(await dialog.evaluate((d) => d.contains(document.activeElement))).toBe(true);
    }
  }
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(open).toBeFocused();
});

test('the hex view is one tab stop and arrow keys move the caret', async ({ page }) => {
  await login(page);
  await page.goto('/builder');
  await addLayers(page, ['ethernet2', 'ipv4', 'udp']);
  const stop = page.getByRole('region', { name: 'Hex' }).locator('[tabindex="0"]');
  await expect(stop).toHaveCount(1);
  await stop.focus();
  const before = await stop.boundingBox();
  await page.keyboard.press('ArrowRight');
  await expect(stop).toHaveCount(1);
  await expect(stop).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(stop).toBeFocused();
  const after = await stop.boundingBox();
  expect(after!.x).toBeGreaterThan(before!.x);
  expect(after!.y).toBeGreaterThan(before!.y);
});
