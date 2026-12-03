export const sizes = [100, 1_000, 10_000, 100_000, 500_000, 1_000_000];
export const hourMs = 3_600_000;
export const seed = 0xa39da0ad;
const origin = Date.UTC(2026, 0, 1);
// Center the numeric range so every displayed hour fits the six-digit precision limit.
const hourZero = 200_000;

export function elapsedHour(time) { return (time - origin) / hourMs - hourZero; }
export function utcTime(hour) { return origin + (hour + hourZero) * hourMs; }

export function randomGenerator(initial) {
  let state = initial;
  return () => {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    return (state >>> 0) / 2 ** 32;
  };
}

// Missing hours form gaps on the UTC axis. Duplicates retain distinct values.
export function observations(size, duplicates = false, gapFree = false) {
  if (!sizes.includes(size)) throw new Error(`Unsupported series length: ${size}`);
  const random = randomGenerator(seed);
  const time = new Float64Array(size);
  const value = new Int32Array(size);
  let hour = 0;
  for (let i = 0; i < size; i += 1) {
    if (i > 0) {
      if (!duplicates || i % 997 !== 0) hour += 1;
      if (!gapFree && i % 509 === 0) hour += 72;
    }
    time[i] = origin + hour * hourMs;
    value[i] = Math.round(220 + 100 * Math.sin(i / 31) + 60 * random())
      + (i % 211 === 0 ? 900 : 0) - (i % 433 === 0 ? 600 : 0);
  }
  return { time, value };
}

export function referencePoints({ time, value }) {
  return [0.11, 0.29, 0.47, 0.66, 0.87].map(fraction => {
    let index = Math.floor(fraction * (time.length - 1));
    while (time[index] === time[index - 1] || time[index] === time[index + 1]) index += 1;
    return { time: time[index], value: value[index] };
  });
}

// Choose a high point within each of three interior windows and the last
// point. The all-series data and a sampled renderer can both expose this view.
export function paintPoints(length, valueAt, timeAt) {
  const peaks = [0.2, 0.5, 0.8].map(center => {
    let bestIndex;
    let bestValue = -Infinity;
    for (let i = Math.floor((center - 0.09) * length); i < (center + 0.09) * length; i += 1) {
      const value = valueAt(i);
      if (Number.isFinite(value) && value > bestValue) {
        bestValue = value;
        bestIndex = i;
      }
    }
    return bestIndex;
  });
  return [length - 1, ...peaks].map(index => ({ index, time: timeAt(index), value: valueAt(index) }));
}

// ECharts' regular series needs a break marker for an interval with no observations.
export function chartPairs({ time, value }, numeric = false) {
  let gaps = 0;
  for (let i = 1; i < time.length; i += 1) {
    if (!numeric && time[i] - time[i - 1] > hourMs) gaps += 1;
  }
  const out = new Float64Array(2 * (time.length + gaps));
  let cursor = 0;
  for (let i = 0; i < time.length; i += 1) {
    if (!numeric && i > 0 && time[i] - time[i - 1] > hourMs) {
      out[cursor++] = time[i - 1] + hourMs;
      out[cursor++] = NaN;
    }
    out[cursor++] = numeric ? elapsedHour(time[i]) : time[i];
    out[cursor++] = value[i];
  }
  return out;
}

export function matchesSource(series, reading) {
  if (!reading) return false;
  const { time, value } = series;
  let low = 0;
  let high = time.length;
  while (low < high) {
    const mid = Math.floor((low + high) / 2);
    if (time[mid] < reading.time) low = mid + 1;
    else high = mid;
  }
  for (let i = low; i < time.length && time[i] === reading.time; i += 1) {
    if (value[i] === reading.value) return true;
  }
  return false;
}
