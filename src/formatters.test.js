import test from 'node:test';
import assert from 'node:assert/strict';
import { formatPercent, formatPrice, kindLabel, tone } from './formatters.js';

test('formats ETF and stock precision independently', () => {
  assert.equal(formatPrice(1.2345, 'etf'), '1.235');
  assert.equal(formatPrice(12.3, 'stock'), '12.30');
});

test('uses mainland market red-up green-down semantics', () => {
  assert.equal(tone(1), 'up');
  assert.equal(tone(-1), 'down');
  assert.equal(formatPercent(1.236), '+1.24%');
  assert.equal(kindLabel('index'), '指数');
  assert.equal(kindLabel('index', 'en'), 'Index');
  assert.equal(formatPercent(undefined, 'en'), 'Waiting');
});
