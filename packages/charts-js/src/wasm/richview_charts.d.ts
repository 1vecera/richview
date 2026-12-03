// Host reason (ARC-03): Type the exports of the generated browser Wasm glue.
import type { ChartData, Diagnostic, MountOptions, PreparedMountOptions, WasmChartHandle } from "../runtime.js";

export default function init(options?: { module_or_path: BufferSource }): Promise<unknown>;
export function preloadChartFonts(spec: unknown, options?: MountOptions): void;
export function mount(element: Element, spec: unknown, data: ChartData, options?: MountOptions): WasmChartHandle;
export function validate(spec: unknown, data?: ChartData): Diagnostic[];
export function mountPrepared(element: Element, prepared: unknown, options?: PreparedMountOptions): WasmChartHandle;
