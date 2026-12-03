// Host reason (ARC-03): anywidget loads a browser ES module for notebook display.
const glue = "data:text/javascript;base64,__RICHVIEW_GLUE__";
const wasm = "data:application/wasm;base64,__RICHVIEW_WASM__";
// Share the renderer with every cell and with the npm package on the same page.
const runtimeKey = Symbol.for("richview.charts.browser-runtime.v1");

function loadRuntime() {
  return globalThis[runtimeKey] ??= import(glue).then(async module => {
    const bytes = await (await fetch(wasm)).arrayBuffer();
    await module.default({ module_or_path: new Uint8Array(bytes) });
    return module;
  }).catch(error => {
    delete globalThis[runtimeKey];
    throw error;
  });
}

export default {
  async render({ model, el }) {
    const module = await loadRuntime();
    const fonts = model.get("font_sources");
    if (Object.keys(fonts).length) module.configureChartFonts(fonts);
    const view = module.mountPrepared(el, JSON.parse(model.get("prepared")), model.get("options"));
    let disposed = false;
    const publish = (findings) => {
      model.set("diagnostics", findings);
      model.save_changes();
    };
    void view.settled().then(
      () => { if (!disposed) publish(view.diagnostics()); },
      (error) => {
        if (disposed) return;
        if (Array.isArray(error)) publish(error);
        else throw error;
      },
    );
    const observer = new ResizeObserver(() => view.resize());
    observer.observe(el);
    return () => {
      if (disposed) return;
      disposed = true;
      observer.disconnect();
      try {
        view.dispose();
      } finally {
        view.free();
      }
    };
  },
};
