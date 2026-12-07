// Host reason (ARC-03): lazily load and mount the chart package on the two docs pages that show a live chart.
const target = document.getElementById("charts-live-demo");

if (target) {
  const notice = target.querySelector("#charts-demo-notice");
  if (!notice) throw new Error("Chart demo notice placeholder is missing");

  const spec = {
    v: 1,
    type: "bar",
    title: "Tickets sold by month",
    encoding: { x: "month", y: "tickets" },
    theme: "air",
    style: { ratio: "16:9" },
  };
  const rows = [
    { month: "February", tickets: 76 },
    { month: "March", tickets: 92 },
    { month: "April", tickets: 135 },
  ];

  let started = false;
  const start = async () => {
    if (started) return;
    started = true;
    if (!document.createElement("canvas").getContext("webgl2")) {
      // Design review pending: WebGL-unavailable notice wording.
      notice.textContent = "This chart needs WebGL 2, which this browser does not provide.";
      return;
    }

    notice.textContent = "Loading the interactive chart…";
    let chart;
    try {
      const { mount } = await import("./charts-package/index.js");
      chart = await mount(target, spec, rows);
      const failed = chart.diagnostics().some((diagnostic) => diagnostic.code === "chart.failed");
      if (failed) {
        // Design review pending: WebGL-startup notice wording.
        notice.textContent = target.querySelector(".rv-chart__notice")?.textContent
          || "This chart needs WebGL 2, but the browser could not start it.";
        chart.dispose();
      } else {
        await chart.settled();
        notice.remove();
      }
    } catch (error) {
      console.error("Interactive chart demo could not start", error);
      chart?.dispose();
      notice.textContent = "The interactive chart could not start in this browser.";
    }
  };

  if ("IntersectionObserver" in window) {
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        observer.disconnect();
        void start();
      }
    }, { rootMargin: "160px" });
    observer.observe(target);
  } else {
    void start();
  }
}

// The half-million-points page: nothing loads until the button is pressed. Its copy, numbers and
// chart spec come from the page's markup; this code loads the readings, mounts the chart and times it.
const large = document.getElementById("half-million-demo");

if (large) {
  const button = large.querySelector("#half-million-load");
  const notice = large.querySelector("#half-million-notice");
  const stage = large.querySelector("#half-million-stage");
  const host = large.querySelector("#half-million-chart");
  const timing = large.querySelector("#half-million-time");
  const { source, spec, start, step } = large.dataset;
  let points = Number(large.dataset.points);
  const small = Number(large.dataset.phonePoints);
  const nextFrame = () => new Promise((resolve) => requestAnimationFrame(resolve));
  const seconds = (ms) => (ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(2)} s`);

  // A touch screen or a small window gets far less memory than a computer, so it loads the smaller set.
  const phone = matchMedia("(pointer: coarse), (max-width: 600px)").matches || navigator.deviceMemory < 4;
  if (phone) {
    points = small;
    button.textContent = large.dataset.phoneLabel;
  }

  const load = async (event) => {
    // The time starts at the press itself when the browser reports it, and otherwise at this handler.
    const pressed = event.timeStamp > 0 && event.timeStamp <= performance.now() ? event.timeStamp : performance.now();
    button.hidden = true;
    notice.textContent = "Loading the chart engine and the readings…";
    let chart;
    try {
      const [{ mount }, response] = await Promise.all([import("./charts-package/index.js"), fetch(source)]);
      if (!response.ok) throw new Error(`The readings could not be loaded (${response.status})`);
      const tenths = new Int16Array(await response.arrayBuffer(), 0, points);
      const data = {
        time: { kind: "timestamp-ms", values: Float64Array.from({ length: points }, (_, at) => Number(start) + at * Number(step)) },
        temperature: Float64Array.from(tenths, (value) => value / 10),
      };
      const loaded = performance.now();
      host.dataset.state = "loading";
      chart = await mount(host, JSON.parse(spec), data, { motion: false });
      const failed = chart.diagnostics().find((diagnostic) => diagnostic.code === "chart.failed");
      if (failed) throw new Error(failed.message);
      await chart.settled();
      host.dataset.state = "ready";
      stage.hidden = true;
      await nextFrame();
      await nextFrame();
      const drawn = performance.now();
      notice.textContent = "";
      timing.textContent = `${seconds(drawn - pressed)} from your press to the first frame with ${points.toLocaleString("en-US")} points drawn: ${seconds(loaded - pressed)} loading the chart engine and the readings, ${seconds(drawn - loaded)} preparing and drawing them.`;
    } catch (error) {
      console.error("The half-million-points demo could not start", error);
      chart?.dispose();
      host.dataset.state = "waiting";
      timing.textContent = "";
      // Design review pending: failure wording.
      if (points > small) {
        points = small;
        button.textContent = large.dataset.phoneLabel;
        notice.textContent = "This browser could not draw that many points. You can try fewer.";
        button.hidden = false;
      } else {
        notice.textContent = "The chart could not start in this browser.";
      }
    }
  };

  if (!document.createElement("canvas").getContext("webgl2")) {
    // Design review pending: WebGL-unavailable notice wording.
    notice.textContent = "This chart needs WebGL 2, which this browser does not provide.";
  } else {
    if (phone) notice.textContent = large.dataset.phoneNotice;
    button.hidden = false;
    button.addEventListener("click", load);
  }
}
