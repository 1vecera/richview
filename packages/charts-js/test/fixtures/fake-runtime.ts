// Use only ECMAScript syntax so the test can stage this file as Wasm glue.
export const calls = [];
export const findings = [{
  level: "info", code: "chart.test", message: "Runtime called",
  path: "chart.annotations[0]", line: 7, tag: "chart",
}];

export async function init() {
  calls.push(["init"]);
}
export default init;

export function preloadChartFonts(spec, options) {
  calls.push(["preload", spec, options]);
}

function handle() {
  return {
    update(input) { calls.push(["update", input]); },
    resize() { calls.push(["resize"]); },
    dispose() { calls.push(["dispose"]); },
    free() { calls.push(["free"]); },
    async settled() { calls.push(["settled"]); },
    diagnostics() { calls.push(["diagnostics"]); return findings; },
  };
}

export function mount(element, spec, rows, options) {
  calls.push(["mount", element, spec, rows, options]);
  return handle();
}

export function configureChartFonts(sources) {
  calls.push(["configureChartFonts", sources]);
}

export function mountPrepared(element, prepared, options) {
  calls.push(["mountPrepared", element, prepared, options]);
  return handle();
}

export function validate(spec, rows) {
  calls.push(["validate", spec, rows]);
  return findings;
}
