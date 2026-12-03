// Host reason (ARC-03): Type the exports of the generated server Wasm glue.
import type { SvgOptions } from "../svg.js";
import type { ChartData } from "../runtime.js";

export default function init(options?: { module_or_path: BufferSource }): Promise<unknown>;
export function renderSvg(spec: unknown, data: ChartData, options?: SvgOptions): string;
