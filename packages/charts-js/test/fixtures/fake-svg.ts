// Use only ECMAScript syntax so the test can stage this file as Wasm glue.
import assert from "node:assert/strict";

let initialized = false;
export default async function init({ module_or_path: bytes }) {
  assert.equal(bytes[0], 7);
  assert.equal(initialized, false);
  initialized = true;
}

export function renderSvg(spec, rows, { width = 800 } = {}) {
  assert.equal(initialized, true);
  assert.equal(spec.encoding.y, "value");
  assert.equal(rows[0].value, 7);
  return `<svg width="${width}"></svg>`;
}
