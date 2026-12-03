import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { JSDOM } from 'jsdom';

const here = dirname(fileURLToPath(import.meta.url));
const html = readFileSync(join(here, 'index.html'), 'utf8');

// Six rows, each 60px tall in the fake layout below: A 0-60, B 60-120,
// C 120-180, D 180-240, E 240-300, F 300-360.
const BASE_SYMBOLS = ['A', 'B', 'C', 'D', 'E', 'F'];
const nowSeconds = Math.floor(Date.now() / 1000);

let mockWatchlist = BASE_SYMBOLS.map((symbol) => ({ symbol, name: `Name ${symbol}`, kind: 'stock' }));
const orderCalls = [];
const removeCalls = [];

function snapshot() {
  const quotes = {};
  for (const { symbol } of mockWatchlist) {
    quotes[symbol] = { last: 10, changePercent: 1, open: 9.9, high: 10.2, low: 9.8, volume: 1234567, turnover: 12345678, timestamp: nowSeconds };
  }
  return {
    settings: { language: 'zh', refreshSeconds: 15, rotateSeconds: 6, openAtLogin: false, glassDensity: 50, displayMode: 'popover' },
    status: { phase: 'connected', catalogReady: true },
    marketStatus: { phase: 'trading', endsAt: nowSeconds + 3600, nextOpen: nowSeconds + 3600 },
    watchlist: mockWatchlist.map((item) => ({ ...item })),
    quotes,
  };
}

const flush = async () => { for (let i = 0; i < 5; i++) await new Promise((resolve) => setImmediate(resolve)); };

function setupDom() {
  const dom = new JSDOM(html, { url: 'http://localhost/', pretendToBeVisual: true });
  const { window } = dom;
  globalThis.window = window;
  globalThis.document = window.document;
  globalThis.Element = window.Element;
  globalThis.HTMLElement = window.HTMLElement;
  globalThis.Node = window.Node;
  globalThis.CSS = window.CSS ?? {
    // jsdom 26 has no window.CSS; the app only needs escape() for
    // attribute selectors, and test symbols need no escaping beyond
    // backslash and quote.
    escape: (value) => String(value).replace(/\\/g, '\\\\').replace(/"/g, '\\"'),
  };
  globalThis.CustomEvent = window.CustomEvent;
  globalThis.Event = window.Event;
  globalThis.KeyboardEvent = window.KeyboardEvent;
  if (window.PointerEvent) globalThis.PointerEvent = window.PointerEvent;
  // jsdom has no matchMedia; the app only reads .matches and subscribes.
  window.matchMedia = () => ({ matches: false, media: '', addEventListener() {}, removeEventListener() {} });
  // jsdom returns zero rects; give rows a stable fake layout so the drag
  // code can decide the drop position from pointer Y.
  window.Element.prototype.getBoundingClientRect = function () {
    if (this.classList?.contains('quote-row')) {
      const rows = [...document.querySelectorAll('.quote-row')];
      const index = rows.indexOf(this);
      return { top: index * 60, bottom: index * 60 + 60, left: 0, right: 400, width: 400, height: 60, x: 0, y: index * 60, toJSON: () => ({}) };
    }
    return { top: 0, bottom: 0, left: 0, right: 0, width: 0, height: 0, x: 0, y: 0, toJSON: () => ({}) };
  };
  return dom;
}

function pointerEvent(type, target, clientY) {
  let event;
  if (typeof window.PointerEvent === 'function') {
    event = new window.PointerEvent(type, { bubbles: true, cancelable: true, clientY, pointerId: 1, button: 0, isPrimary: true });
  } else {
    event = new window.Event(type, { bubbles: true, cancelable: true });
    Object.assign(event, { clientY, pointerId: 1, button: 0, isPrimary: true });
  }
  target.dispatchEvent(event);
}

const rowOrder = () => [...document.querySelectorAll('.quote-row')].map((row) => row.dataset.symbol);
const rowFor = (symbol) => document.querySelector(`.quote-row[data-symbol="${symbol}"]`);

let emit;
let editButton;

async function resetList() {
  mockWatchlist = BASE_SYMBOLS.map((symbol) => ({ symbol, name: `Name ${symbol}`, kind: 'stock' }));
  orderCalls.length = 0;
  removeCalls.length = 0;
  if (editButton.classList.contains('active')) { editButton.click(); await flush(); }
  await emit('state-changed', snapshot());
  await flush();
  assert.deepEqual(rowOrder(), BASE_SYMBOLS);
}

async function enterEditMode() {
  editButton.click();
  await flush();
  assert.equal(editButton.classList.contains('active'), true);
}

// Module-level setup: DOM + Tauri mocks first, then import the app so its
// top-level code (element lookups, initialize()) runs against them.
setupDom();
const { mockIPC, mockWindows } = await import('@tauri-apps/api/mocks');
const { emit: emitFn } = await import('@tauri-apps/api/event');
emit = emitFn;
mockWindows('main');
mockIPC((command, args) => {
  switch (command) {
    case 'get_state': return snapshot();
    case 'plugin:autostart|is_enabled': return false;
    case 'set_watchlist_order': {
      orderCalls.push([...args.symbols]);
      const bySymbol = new Map(mockWatchlist.map((item) => [item.symbol, item]));
      mockWatchlist = args.symbols.map((symbol) => bySymbol.get(symbol)).filter(Boolean);
      return snapshot();
    }
    case 'remove_watch_item': {
      removeCalls.push(args.symbol);
      mockWatchlist = mockWatchlist.filter((item) => item.symbol !== args.symbol);
      return snapshot();
    }
    case 'sort_watchlist_by_change': return snapshot();
    default: return snapshot();
  }
}, { shouldMockEvents: true });
await import('./main.js');
await flush();
editButton = document.querySelector('#editButton');
assert.deepEqual(rowOrder(), BASE_SYMBOLS);

test('pointer drag moves a row down and persists the new order', async () => {
  await resetList();
  await enterEditMode();
  const rowB = rowFor('B');
  pointerEvent('pointerdown', rowB.querySelector('.drag-handle'), 90);
  pointerEvent('pointermove', window, 200);
  // Mid-drag feedback: row follows the pointer, drop line marks the slot.
  assert.equal(rowB.classList.contains('dragging'), true);
  assert.equal(rowB.style.transform, 'translateY(110px)');
  assert.equal(rowFor('D').classList.contains('drop-before'), true);
  pointerEvent('pointerup', window, 200);
  await flush();
  assert.deepEqual(orderCalls.at(-1), ['A', 'C', 'B', 'D', 'E', 'F']);
  assert.deepEqual(rowOrder(), ['A', 'C', 'B', 'D', 'E', 'F']);
  assert.equal(document.querySelector('.quote-row.dragging'), null);
});

test('pointer drag moves a row up', async () => {
  await resetList();
  await enterEditMode();
  pointerEvent('pointerdown', rowFor('D').querySelector('.drag-handle'), 210);
  pointerEvent('pointermove', window, 80);
  assert.equal(rowFor('B').classList.contains('drop-before'), true);
  pointerEvent('pointerup', window, 80);
  await flush();
  assert.deepEqual(orderCalls.at(-1), ['A', 'D', 'B', 'C', 'E', 'F']);
  assert.deepEqual(rowOrder(), ['A', 'D', 'B', 'C', 'E', 'F']);
});

test('pointercancel aborts the drag without saving', async () => {
  await resetList();
  await enterEditMode();
  pointerEvent('pointerdown', rowFor('B').querySelector('.drag-handle'), 90);
  pointerEvent('pointermove', window, 200);
  assert.equal(rowBHasDrag(), true);
  pointerEvent('pointercancel', window, 200);
  await flush();
  assert.equal(orderCalls.length, 0);
  assert.deepEqual(rowOrder(), BASE_SYMBOLS);
  assert.equal(document.querySelector('.quote-row.dragging'), null);
  assert.equal(document.querySelector('.quote-row.drop-before'), null);

  function rowBHasDrag() { return rowFor('B').classList.contains('dragging'); }
});

test('click without movement does not reorder', async () => {
  await resetList();
  await enterEditMode();
  pointerEvent('pointerdown', rowFor('B').querySelector('.drag-handle'), 90);
  pointerEvent('pointerup', window, 90);
  await flush();
  assert.equal(orderCalls.length, 0);
  assert.deepEqual(rowOrder(), BASE_SYMBOLS);
});

test('pointerdown on the delete button does not start a drag, and delete still works', async () => {
  await resetList();
  await enterEditMode();
  const removeButton = rowFor('C').querySelector('[data-remove]');
  pointerEvent('pointerdown', removeButton, 150);
  assert.equal(document.querySelector('.quote-row.dragging'), null);
  removeButton.click();
  await flush();
  assert.deepEqual(removeCalls, ['C']);
  assert.deepEqual(rowOrder(), ['A', 'B', 'D', 'E', 'F']);
});

test('a live push mid-drag does not destroy the dragged element', async () => {
  await resetList();
  await enterEditMode();
  const rowB = rowFor('B');
  pointerEvent('pointerdown', rowB.querySelector('.drag-handle'), 90);
  pointerEvent('pointermove', window, 200);
  await emit('state-changed', snapshot());
  await flush();
  assert.equal(document.contains(rowB), true);
  assert.equal(rowB.classList.contains('dragging'), true);
  pointerEvent('pointerup', window, 200);
  await flush();
  assert.deepEqual(rowOrder(), ['A', 'C', 'B', 'D', 'E', 'F']);
});

test('row click expands details in normal mode, not in edit mode', async () => {
  await resetList();
  rowFor('A').click();
  await flush();
  assert.equal(rowFor('A').querySelector('.quote-detail').hidden, false);
  await enterEditMode();
  rowFor('A').click();
  await flush();
  assert.equal(rowFor('A').querySelector('.quote-detail').hidden, true);
});
