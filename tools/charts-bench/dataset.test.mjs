import assert from "node:assert/strict";
import { test } from "node:test";
import { chartPairs, hourMs, matchesSource, observations, paintPoints, referencePoints, sizes } from "./dataset.mjs";

test("the calendar trial lengths are prefixes with gaps and spikes", () => {
  const full = observations(sizes.at(-1));
  for (const size of sizes.slice(0, -1)) {
    const prefix = observations(size);
    assert.deepEqual(prefix.time, full.time.subarray(0, size));
    assert.deepEqual(prefix.value, full.value.subarray(0, size));
  }
  assert.equal(full.time[509] - full.time[508], 73 * hourMs);
  assert.equal(full.time[997] - full.time[996], hourMs);
  assert.ok(full.value[211] > 900);
});

test("the gap-free control keeps the same values at consecutive hours", () => {
  const series = observations(10_000, false, true);
  assert.deepEqual(series.value, observations(10_000).value);
  assert.ok(series.time.every((time, i) => time === series.time[0] + i * hourMs));
  assert.equal(chartPairs(series).length, 2 * series.time.length);
});

test("the paint witnesses cover the right edge and nonoverlapping interior peaks", () => {
  for (const size of sizes) {
    const { time, value } = observations(size);
    const witnesses = paintPoints(size, i => value[i], i => time[i]);
    assert.deepEqual(witnesses[0], { index: size - 1, time: time.at(-1), value: value.at(-1) });
    const peaks = witnesses.slice(1);
    assert.ok(peaks.every(peak => matchesSource({ time, value }, peak)));
    assert.ok(peaks.every((peak, i) => peak.time > (peaks[i - 1]?.time ?? time[0]) && peak.time < time.at(-1)));
    if (size >= 1_000) assert.ok(peaks.every(peak => peak.value > 900));
  }
});

test("the elapsed-hour comparison preserves duplicate x values and the same y values", () => {
  const full = observations(sizes.at(-1), true);
  assert.deepEqual(full.value, observations(sizes.at(-1)).value);
  assert.equal(full.time[997], full.time[996]);
  assert.notEqual(full.value[996], full.value[997]);
  const series = observations(10_000, true);
  assert.deepEqual(series.time, full.time.subarray(0, 10_000));
  const pairs = chartPairs(series, true);
  assert.equal(pairs.length, 2 * series.time.length);
  assert.equal(pairs[2 * 996], pairs[2 * 997]);
});

test("break markers keep the source observations and the five checks use unique hours", () => {
  const series = observations(10_000);
  const pairs = chartPairs(series);
  assert.equal(pairs[2 * 509], series.time[508] + hourMs);
  assert.ok(Number.isNaN(pairs[2 * 509 + 1]));
  assert.equal(pairs[2 * 510], series.time[509]);
  const checks = referencePoints(series);
  assert.equal(new Set(checks.map(check => check.time)).size, 5);
  for (const check of checks) {
    assert.ok(matchesSource(series, check));
    assert.ok(!matchesSource(series, { ...check, value: check.value + 10_000 }));
  }
});
