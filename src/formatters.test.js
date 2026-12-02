import test from 'node:test';
import assert from 'node:assert/strict';
import { formatMarketTime, formatPercent, formatPrice, formatVolume, kindLabel, tone } from './formatters.js';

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

test('formats volume with thousands separators and a dash for missing data', () => {
  assert.equal(formatVolume(1234567), '1,234,567');
  assert.equal(formatVolume(undefined), '—');
});

test('formats market times in China Standard Time regardless of local zone', () => {
  // 2026-07-20 15:00 CST == 07:00 UTC.
  assert.equal(formatMarketTime(Date.UTC(2026, 6, 20, 7, 0, 0) / 1000), '15:00');
  assert.equal(formatMarketTime(undefined), '—');
});
