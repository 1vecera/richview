// Host reason (ARC-03): Load and call the DOM-free Wasm renderer from Node.
import { readFile } from "node:fs/promises";
import type { ChartData, DataSpec, MountOptions } from "./runtime.js";

export type SvgOptions = Omit<MountOptions, "actions"> & { width?: number; embedFonts?: boolean };
type SvgRuntime = typeof import("./wasm/richview_charts_svg.js");

let runtime: Promise<SvgRuntime> | undefined;
export async function renderSvg<D extends ChartData>(
  spec: NoInfer<DataSpec<D>>, data: D, options?: SvgOptions,
): Promise<string> {
  runtime ??= load().catch(error => {
    runtime = undefined;
    throw error;
  });
  return (await runtime).renderSvg(spec, data, options);
}

async function load(): Promise<SvgRuntime> {
  const [module, bytes] = await Promise.all([
    import("./wasm/richview_charts_svg.js"),
    readFile(new URL("./wasm/richview_charts_svg_bg.wasm", import.meta.url)),
  ]);
  await module.default({ module_or_path: Uint8Array.from(bytes) });
  return module;
}
