export function traceWasm() {
  const streaming = WebAssembly.compileStreaming.bind(WebAssembly);
  const compile = WebAssembly.compile.bind(WebAssembly);
  const instantiate = WebAssembly.instantiate.bind(WebAssembly);
  async function measure(source, imports, compileModule, mode) {
    performance.mark(`wasm-${mode}-compile-start`);
    const module = await compileModule(source);
    performance.mark(`wasm-${mode}-compile-end`);
    const instance = await instantiate(module, imports);
    performance.mark(`wasm-${mode}-instantiate-end`);
    return { module, instance };
  }
  WebAssembly.instantiateStreaming = (source, imports) => measure(source, imports, streaming, "stream");
  WebAssembly.instantiate = (source, imports) => source instanceof WebAssembly.Module
    ? instantiate(source, imports)
    : measure(source, imports, compile, "buffer");
}
