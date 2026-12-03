import { matchesSource, observations, referencePoints } from "./dataset.mjs";
import { verifyPaint } from "./pixels.mjs";

export const config = new URLSearchParams(location.search);
const axis = config.get("axis") ?? "calendar";
export const numeric = axis === "elapsed-hour";
export const series = observations(Number(config.get("size")),
  numeric || axis === "duplicate-calendar", axis === "calendar-gap-free");
export const dataReady = performance.now();
export const target = document.querySelector("#chart");
const nextFrame = () => new Promise(resolve => requestAnimationFrame(resolve));

export async function painted() {
  await nextFrame();
  await nextFrame();
}

export function track({ point, activate, readout, zoomed }) {
  let capture;
  let trial;
  let pointerAt;
  const checks = referencePoints(series);
  const status = {};
  let wheel;

  target.addEventListener("pointermove", () => {
    pointerAt = performance.now();
  }, { capture: true });
  target.addEventListener("wheel", event => {
    wheel = { target: event.target.tagName, ctrlKey: event.ctrlKey, prevented: event.defaultPrevented };
  }, { passive: true });

  function recordFrame(time) {
    if (capture) {
      if (capture.last !== undefined) capture.samples.push(time - capture.last);
      capture.last = time;
    }
    if (trial && pointerAt !== undefined && trial.result === undefined) {
      const current = readout();
      if (current && (current.time !== trial.previous?.time || current.value !== trial.previous?.value)) {
        trial.result = {
          time: performance.now(),
          delay: performance.now() - pointerAt,
          reading: current,
          sourceMatch: matchesSource(series, current),
        };
      }
    }
    requestAnimationFrame(recordFrame);
  }
  requestAnimationFrame(recordFrame);

  window.bench = {
    ready(paint) {
      status.frameReady = performance.now();
      status.dataReady = dataReady;
      this.paint = paint;
    },
    verifyPaint,
    failed(error) { status.error = error instanceof Error ? error.message : JSON.stringify(error); },
    status,
    checks,
    duplicate: axis === "duplicate-calendar" && series.time.length > 997
      ? { time: series.time[997], values: [series.value[996], series.value[997]] }
      : null,
    point,
    readout,
    zoomed,
    wheel() { return wheel; },
    startFrames() { capture = { samples: [] }; },
    stopFrames() {
      const samples = capture.samples;
      capture = undefined;
      return samples;
    },
    arm() {
      pointerAt = undefined;
      trial = { previous: readout() };
    },
    probe(time) {
      this.arm();
      pointerAt = performance.now();
      activate(time);
    },
    sample() { return trial?.result; },
  };
  return window.bench;
}
