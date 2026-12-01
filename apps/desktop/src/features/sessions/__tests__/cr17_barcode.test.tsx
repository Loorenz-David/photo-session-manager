import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { NewSessionDialog, SHOP_SEARCH_DEBOUNCE_MS } from '../NewSessionDialog';
import { nextSku, searchItems, searchItemsShop, type Item } from '@/services/items';

// CR17·U2 — barcode in the same search box (corrections master plan §5 SH5, §6 v9): row CR17·C7.

vi.mock('@/services/items', () => ({ nextSku: vi.fn(), searchItems: vi.fn(), searchItemsShop: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), listItemTypes: vi.fn(async () => { throw { code: 'no_integration' }; }), refreshItem: vi.fn() }));
globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

afterEach(() => { cleanup(); vi.useRealTimers(); vi.clearAllMocks(); });

const shopTable: Item = {
  id: 0, title: 'Oak table', sku: 'T-100', folder_key: 'T-100', barcode: '7350000000017', item_type: 'Tables',
  origin: 'linked', external_id: 'gid://shopify/Product/1', created_at: 0, updated_at: 0,
};

it('cr17_c7a the box says barcode and a hit found by its barcode says so', async () => {
  vi.useFakeTimers();
  vi.mocked(nextSku).mockResolvedValue(null);
  vi.mocked(searchItems).mockResolvedValue([]);
  vi.mocked(searchItemsShop).mockResolvedValue([shopTable]);
  render(<NewSessionDialog open onOpenChange={() => undefined} onOpened={() => undefined} />);
  const box = screen.getByLabelText('Search items by title, SKU or barcode');
  expect(box).toHaveAttribute('placeholder', 'Title, SKU or barcode');
  fireEvent.change(box, { target: { value: '7350000000017' } });
  await act(async () => { await vi.advanceTimersByTimeAsync(SHOP_SEARCH_DEBOUNCE_MS); });
  expect(searchItemsShop).toHaveBeenCalledWith('7350000000017');
  expect(screen.getByText('T-100 · Tables · in the shop · barcode 7350000000017')).toBeInTheDocument();
});
