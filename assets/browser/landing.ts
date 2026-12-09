// Host reason (ARC-03): start the landing's wasm-bindgen module on the reader's first intent, and mount the public
// chart package on the Charts card as the reader nears it (DRAFT-57).
// Hovering is not intent: a cursor resting over the page gets pointer events as it loads (Firefox).
import demoStills from './demo-stills.json' with { type: 'json' };

declare function wasm_bindgen(options: { module_or_path: string }): Promise<unknown>;

const demoUrl = '/landing/demo';
const demoSettled = 'richview:landing-demo-settled';

(() => {
  const staticPage = document.documentElement.dataset.landing === 'static';
  const events = staticPage
    ? ['pointerdown', 'keydown', 'click', 'focusin', 'input', 'change']
    : ['scroll', 'wheel', 'pointerdown', 'keydown', 'touchstart', 'click', 'focusin', 'input', 'change', 'hashchange'];
  let started = false;
  let observer: IntersectionObserver | undefined;
  function startStill(fallback: HTMLElement) {
    const preview = fallback.querySelector<HTMLImageElement>('#demo-preview');
    const pane = fallback.parentElement;
    if (!preview || !pane || matchMedia('(forced-colors: active)').matches) return;
    const shape = demoStills.find(({ width, dpr }) =>
      matchMedia(`(width: ${width}px) and (resolution: ${dpr}dppx)`).matches);
    if (!shape) return;
    const { width, dpr, file } = shape;
    // The desktop pane can grow with its editor. Keep the preview sized as the settled pane,
    // and show its top while the shorter loading pane clips it.
    const show = () => {
      const box = pane.getBoundingClientRect();
      const heightDifference = preview.naturalHeight - box.height * dpr;
      const fits = !fallback.hidden && preview.naturalWidth > 0 && window.devicePixelRatio === dpr &&
        Math.abs(box.width * dpr - preview.naturalWidth) <= 1 &&
        heightDifference >= -1 && heightDifference <= (width === 1280 ? 36 : 1);
      preview.hidden = !fits;
      fallback.toggleAttribute('data-preview', fits);
    };
    preview.addEventListener('load', () => {
      preview.style.width = `${preview.naturalWidth / dpr}px`;
      preview.style.height = `${preview.naturalHeight / dpr}px`;
      show();
    }, {once: true});
    const size = typeof ResizeObserver === 'function' ? new ResizeObserver(show) : null;
    size?.observe(pane);
    preview.src = `/landing/${file}`;
    return () => {
      size?.disconnect();
      preview.removeAttribute('src');
    };
  }
  function startReport() {
    const frame = document.querySelector<HTMLIFrameElement>('#demo-result');
    if (!frame || frame.hasAttribute('src') || frame.hasAttribute('srcdoc')) return;
    const fallback = document.getElementById('demo-fallback');
    const stopStill = fallback && startStill(fallback);
    let timeout: number | undefined;
    const complete = () => {
      window.clearTimeout(timeout);
      frame.removeEventListener('load', loaded);
      stopStill?.();
      frame.removeAttribute('data-initializing');
      frame.inert = false;
      if (frame.id === 'demo-result' && fallback) fallback.hidden = true;
      window.removeEventListener('message', settled);
    };
    const settled = (event: MessageEvent) => {
      if (event.source === frame.contentWindow && event.data === demoSettled) complete();
    };
    const loaded = () => { timeout = window.setTimeout(complete, 8000); };
    window.addEventListener('message', settled);
    // A response without the report runtime still needs to become readable.
    frame.addEventListener('load', loaded, {once: true});
    frame.setAttribute('data-initializing', '');
    frame.inert = true;
    const load = () => {
      if (frame.id !== 'demo-result' || frame.hasAttribute('srcdoc')) {
        complete();
        return;
      }
      frame.src = demoUrl;
      frame.hidden = false;
      start();
    };
    // Let the high-priority still enter the request queue before the two large downloads.
    if (stopStill) requestAnimationFrame(load);
    else load();
  }
  function start(event?: Event) {
    if (started) return;
    const target = event?.target as Element | null | undefined;
    const key = (event as KeyboardEvent | undefined)?.key;
    const control = target?.closest?.('button, input, textarea, select, a, [data-copy]');
    if (staticPage && event?.type === 'pointerdown' && !control) return;
    if (staticPage && event?.type === 'keydown' && !control && [' ', 'ArrowDown', 'ArrowUp', 'PageDown', 'PageUp', 'Home', 'End'].includes(key!)) return;
    started = true;
    observer?.disconnect();
    for (const name of events) window.removeEventListener(name, start, true);
    // A press on a Copy button is the gesture that starts the module, before the module can answer it.
    // Mark the button, so the module copies when it starts, still inside the press's activation window.
    const copy = target?.closest?.('[data-copy]');
    const press = event?.type === 'pointerdown' || event?.type === 'click' || (event?.type === 'keydown' && (key === 'Enter' || key === ' '));
    if (copy && press) copy.setAttribute('data-copy-pressed', '');
    const demo = document.getElementById('demo');
    demo?.setAttribute('aria-busy', 'true');
    const failed = () => {
      demo?.removeAttribute('aria-busy');
      demo?.setAttribute('data-engine-failed', '');
    };
    const script = document.createElement('script');
    script.src = '/richview_site.js';
    script.onload = () => Promise.resolve().then(() => wasm_bindgen({module_or_path: '/richview_site_bg.wasm'})).catch(failed);
    script.onerror = failed;
    document.head.appendChild(script);
  }
  // The Charts card's live chart (DRAFT-57): as the reader nears the card, mount the public chart
  // package, the one the RichView Charts page loads, on the spec and rows the build wrote into the
  // card, with no action buttons, and show it over the drawing once it has drawn. Without WebGL 2,
  // or if the package fails, the drawing stays.
  function startChart() {
    const holder = document.querySelector<HTMLElement>('[data-chart-live]');
    const json = holder?.querySelector('script[type="application/json"]')?.textContent;
    const card = holder?.closest<HTMLElement>('.element__spec');
    if (!holder || !json || !card || !('IntersectionObserver' in window)) return;
    const near = new IntersectionObserver(entries => {
      if (!entries.some(entry => entry.isIntersecting)) return;
      near.disconnect();
      if (!document.createElement('canvas').getContext('webgl2')) return;
      const url = '/docs/charts-package/index.js';
      import(url).then(async ({ mount }) => {
        const { spec, rows } = JSON.parse(json);
        const chart = await mount(holder, spec, rows, { actions: false });
        await chart.settled();
        if (chart.diagnostics().some((finding: { level: string }) => finding.level === 'error')) {
          chart.dispose();
          return;
        }
        holder.removeAttribute('aria-hidden');
        card.setAttribute('data-live', '');
      }).catch(() => {});
    }, { rootMargin: '600px 0px' });
    near.observe(card);
  }
  startChart();
  for (const name of events) window.addEventListener(name, start, {capture: true, passive: true});
  if (staticPage && 'IntersectionObserver' in window) {
    observer = new IntersectionObserver(entries => { if (entries.some(entry => entry.isIntersecting)) start(); });
    const styles = document.getElementById('styles');
    if (styles) observer.observe(styles);
    const viewport = document.querySelector('.report-viewport');
    if (viewport) {
      const near = new IntersectionObserver(entries => {
        if (!entries.some(entry => entry.isIntersecting)) return;
        near.disconnect();
        startReport();
      }, { rootMargin: '900px 0px' });
      near.observe(viewport);
    }
  } else if (staticPage) {
    const near = () => {
      const viewport = document.querySelector('.report-viewport');
      if (!viewport || viewport.getBoundingClientRect().top > innerHeight + 900) return;
      window.removeEventListener('scroll', near);
      startReport();
    };
    window.addEventListener('scroll', near, {passive: true});
    near();
  }
  if (!staticPage && (location.hash || window.scrollX || window.scrollY)) start();
})();

export {};
