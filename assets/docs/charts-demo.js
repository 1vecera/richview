// Host reason (ARC-03): lazily load and mount the chart package on its single docs page.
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
