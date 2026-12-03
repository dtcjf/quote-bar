import test from 'node:test';
import assert from 'node:assert/strict';
import { formatMarketTime, formatMoney, formatPercent, formatPrice, formatVolume, kindLabel, tone } from './formatters.js';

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

test('formats volume and turnover in human-readable units', () => {
  // Below 10,000: plain thousands-separated number, as before.
  assert.equal(formatVolume(9999), '9,999');
  assert.equal(formatMoney(5000), '5,000');
  // 万 / 千万 / 亿 / 千亿, at most 2 decimals, trailing zeros trimmed.
  assert.equal(formatVolume(12345), '1.23万股');
  assert.equal(formatVolume(15000000), '1.5千万股');
  assert.equal(formatVolume(320000000), '3.2亿股');
  assert.equal(formatVolume(123456789012), '1.23千亿股');
  assert.equal(formatMoney(1234567), '123.46万元');
  assert.equal(formatMoney(2500000000), '25亿元');
  assert.equal(formatMoney(320000000), '3.2亿元');
  // Missing data is still a dash.
  assert.equal(formatVolume(undefined), '—');
  assert.equal(formatMoney(undefined), '—');
});

test('formats market times in China Standard Time regardless of local zone', () => {
  // 2026-07-20 15:00 CST == 07:00 UTC.
  assert.equal(formatMarketTime(Date.UTC(2026, 6, 20, 7, 0, 0) / 1000), '15:00');
  assert.equal(formatMarketTime(undefined), '—');
});
