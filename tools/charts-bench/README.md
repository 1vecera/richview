# RichView Charts and ECharts benchmark

The runner measures one hourly line in RichView Charts, ECharts Canvas and ECharts Canvas with LTTB. The two ECharts modes use the same pinned Apache-2.0 browser bundle. The dataset generator uses one seed, and each size takes a prefix of that series. The primary calendar comparison uses unique UTC timestamps with omitted hours. The elapsed-hour comparison retains duplicate x positions and the same sequence of y values.

On the build host, install this tool's dependencies with `npm ci --ignore-scripts`. Build and pack the RichView npm package and unpack the tarball. Give the runner the directory containing the unpacked package's `dist` folder.

```sh
node tools/charts-bench/run.mjs \
  --richview tmp/charts-extracted/package \
  --out tmp/charts-bench-software
```

By default the runner uses full headless Chromium and SwiftShader, testing 30 fresh browser profiles per renderer at each of six sizes from 100 to 1,000,000 observations. `--size 10000 --repeats 1` runs a short smoke. Use `--hardware` on Claw Mini with the granted benchmark window and `PLAYWRIGHT_BROWSERS_PATH` pointing to the existing browser files. Copy the prepared tool, dependencies and npm archive from the build host. Run from the repository root and put the results and `TMPDIR` in sibling folders under one scratch directory in `tmp/`. The hardware runner checks the release holds and scratch usage before each trial.

The default RichView path submits named buffers to npm `mount()`, including a `timestamp-ms` buffer on the calendar axis. Pass `--axis calendar-gap-free` to keep the same values and spikes on consecutive hours. Pass `--axis elapsed-hour` for the secondary comparison or `--axis duplicate-calendar --repeats 1 --size 10000` to capture how the renderers handle duplicates on the calendar axis. The `--row-path` smoke option labels the alternate ingress path in the results. The ECharts page uses an interleaved typed array and adds null-equivalent break markers for missing hours on the calendar axis. Both pages use an 800 × 400 CSS pixel plot with animation off. The runner calibrates the RichView layout against its public SVG output before the browser sessions.

`raw.json` keeps every attempt, resource byte count, frame interval and observed readout. `summary.md` reports median and p95 across trials with 95% bootstrap intervals. The first draw uses navigation as time zero. After the renderer finishes and two animation frames have passed, the runner captures Chromium's composited surface and checks ink at the right edge and three interior peaks. The end of capture supplies the draw timestamp for attempts that pass all four checks. The recorded capture interval includes the compositor and DevTools overhead. ECharts runs with progressive drawing disabled and the LTTB case checks peaks in the retained geometry. The first pointer and wheel probes record availability. Frame capture uses a timed sequence of browser input at 60 Hz. Five separate correctness probes preserve the exact chart coordinate, using a fractional pointer event for RichView and the axis-pointer action for ECharts. They compare both timestamp and value against the source. Failed probes stay in the raw data. Their latencies are excluded from the exact latency statistic.

Run `--breakdown` to capture a separate RichView timing series at 1,000 calendar observations. This records browser navigation, resource and paint entries and adds browser performance marks around Wasm compilation and instantiation. The benchmark splits the browser's streaming instantiation call to time those phases. It then mounts a second chart in the same page and verifies its pixels with the same check.

The memory column is the highest sampled browser process-tree RSS minus its blank-tab RSS. Shared pages can count in more than one process, and the total does not count separate GPU memory allocations. The byte column counts compressed response bodies through the first hover on a fresh page. The dataset is generated on each page so it contributes processing time with zero network bytes.
