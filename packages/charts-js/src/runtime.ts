// Host reason (ARC-03): Share the browser Wasm instance and mount it in caller-owned DOM.
import type { Column } from "./builder.js";
import type { ChartSpec, Theme } from "./charts.js";

export type Diagnostic = {
  level: "info" | "warning" | "error";
  code: string;
  message: string;
  path: string;
  line?: number | null;
  tag?: string | null;
};

export type ChartAction = "table" | "png" | "csv" | "expand" | "reset";
export type ChartActions = boolean | readonly ChartAction[];
export type MountOptions = { theme?: Theme; locale?: string; motion?: boolean; actions?: ChartActions };
export type PreparedMountOptions = Pick<MountOptions, "actions" | "motion">;
export type ChartNumericColumn = Float64Array | Int32Array | BigInt64Array;
export type ChartTimeColumn = { readonly kind: "timestamp-ms"; readonly values: ChartNumericColumn };
export type ChartColumn = ChartNumericColumn | readonly (string | null)[] | ChartTimeColumn;
export type ChartColumns<C extends string = string> = Readonly<Record<C, ChartColumn>>;
export type ChartData<R extends object = object> = readonly R[] | ChartColumns;
export type ChartRow<D extends ChartData> = D extends readonly (infer R extends object)[] ? R : Record<Column<D>, unknown>;
// Previously typed portable specs still mount with row data. For named buffers, use their keys.
export type DataSpec<D extends ChartData> = D extends readonly object[] ? ChartSpec : ChartSpec<Column<D>>;

export type ChartHandle<R extends object = Record<string, unknown>> = {
  update(input: readonly R[] | ChartColumns<Column<R>> | ChartSpec<Column<R>>): void;
  resize(): void;
  dispose(): void;
  settled(): Promise<void>;
  diagnostics(): Diagnostic[];
};

export type WasmChartHandle = Omit<ChartHandle, "update"> & {
  update(input: unknown): void;
  free(): void;
};

type Runtime = {
  preloadChartFonts?(spec: ChartSpec, options?: MountOptions): void;
  mount(target: Element, spec: unknown, data: ChartData, options?: MountOptions): WasmChartHandle;
  mountPrepared(target: Element, prepared: unknown, options?: PreparedMountOptions): WasmChartHandle;
  validate(spec: unknown, data?: ChartData): Diagnostic[];
};

// Also used by the notebook bridge. Bump the key if the browser payload ABI changes.
const runtimeKey = Symbol.for("richview.charts.browser-runtime.v1");
const page = globalThis as typeof globalThis & Partial<Record<symbol, Promise<Runtime>>>;
let stagedModule: Promise<typeof import("./wasm/richview_charts.js")> | undefined;
// The figure's lifetime is explicit. Losing the caller's handle must not run the Wasm finalizer.
const mountedViews = new Set<WasmChartHandle>();

function requestFonts(module: Promise<Runtime>, spec?: ChartSpec, options?: MountOptions) {
  if (spec) {
    // The Rust mount still loads the face and returns its registered diagnostics on failure.
    void module.then(runtime => runtime.preloadChartFonts?.(spec, options)).catch(() => undefined);
  }
}

function load(spec?: ChartSpec, options?: MountOptions): Promise<Runtime> {
  const ready = page[runtimeKey];
  if (ready) {
    requestFonts(stagedModule ?? ready, spec, options);
    return ready;
  }
  const staged = stagedModule ??= import("./wasm/richview_charts.js");
  requestFonts(staged, spec, options);
  return page[runtimeKey] = staged.then(async module => {
    await module.default();
    return module;
  }).catch(error => {
    stagedModule = undefined;
    delete page[runtimeKey];
    throw error;
  });
}

export async function mount<D extends ChartData>(
  element: Element | string, spec: NoInfer<DataSpec<D>>, data: D, options?: MountOptions,
): Promise<ChartHandle<ChartRow<D>>> {
  const target = typeof element === "string" ? document.querySelector(element) : element;
  if (!target) throw new Error(`Chart mount target not found: ${element}`);
  let raw: WasmChartHandle | undefined = (await load(spec, options)).mount(target, spec, data, options);
  mountedViews.add(raw);
  function active(): WasmChartHandle {
    if (!raw) throw new Error("The chart has been disposed");
    return raw;
  }
  return {
    update(input) { active().update(input); },
    resize() { raw?.resize(); },
    async settled() { await active().settled(); },
    diagnostics() { return active().diagnostics(); },
    dispose() {
      const view = raw;
      if (!view) return;
      raw = undefined;
      try {
        view.dispose();
      } finally {
        mountedViews.delete(view);
        view.free();
      }
    },
  };
}

export async function validate(spec: unknown, data?: ChartData): Promise<Diagnostic[]> {
  return (await load()).validate(spec, data);
}
