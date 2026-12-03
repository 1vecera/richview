# RichView Charts for Python

Build a chart from named columns. The Rust engine validates the spec, draws SVG and PNG, and prepares the interactive notebook view.

```python
import richview_charts as rv

observations = [
    {"date": "2026-02-01", "share": 0.21, "country": "CZ"},
    {"date": "2026-03-01", "share": 0.31, "country": "CZ"},
    {"date": "2026-02-01", "share": 0.24, "country": "SK"},
    {"date": "2026-03-01", "share": 0.22, "country": "SK"},
]

chart = (
    rv.line(observations, x="date", y="share", color="country", title="CZ leads since March")
    .subtitle("Monthly market share by country")
    .y(format="percent", label="Share")
    .highlight("CZ")
    .note("Price cut", date="2026-03-01", share=0.31)
    .rule(y=0.25, text="Target")
    .band(x=("2026-06-01", "2026-08-31"), text="Summer")
    .theme("midnight", brand="#0b5fff", text_size="large")
)
chart
```

Display a chart with the defaults by evaluating it in a Jupyter notebook cell. Call `chart.show(actions=["table", "png"], locale="cs-CZ", motion=False)` for a configured view. `chart.validate()` returns the engine's findings in the kernel. `chart.diagnostics()` also reports findings from the notebook view once it renders. A chart the engine cannot draw raises `rv.ChartError` on display and export. The exception includes the engine findings on `error.diagnostics`.

`chart.to_html("share.html")` writes an interactive, self-contained file. `chart.to_svg("share.svg", width=800)` writes a static SVG. Both methods return the exported text, so the path is optional. The exports embed their fonts. Pass `embed_fonts=False` to `to_svg` if the destination supplies them. The notebook and HTML use the data and precision chosen by the author through the same Rust engine as a RichView report.

`chart.to_png("share.png", width=800, scale=2)` renders a 1,600-pixel-wide PNG with the chart's preset fonts. It returns PNG bytes and writes the file when you supply a path. In IPython, `display(chart, include=["image/png"])` requests a static notebook image. Raster dimensions above 16,777,216 pixels raise `ChartError` with the engine's diagnostic.

Pass a pandas, Polars or PyArrow table in place of the list of dictionaries. Each table library is optional. Use `rv.theme("air", gridlines="small")` to set the default for charts created later or call `.theme(...)` to set it for one chart. Call `chart.spec()` to pass the chart definition to another RichView binding.

The local package uses an abi3 wheel for CPython 3.11 and newer. From the repository root, `bash scripts/stage-charts.sh` builds the renderer, and `bash bindings/python/tools/rehearse-wheel.sh` includes the matching assets and checks the installed wheel on Python 3.11 and 3.13.

## Local release rehearsal

On Lenovo, install the `aarch64-unknown-linux-gnu` Rust standard library with `rustup target add aarch64-unknown-linux-gnu --toolchain 1.99.0`. From the repository root, `bash bindings/python/tools/rehearse-wheel.sh --release` stages the browser runtime and builds a source distribution. It builds x86_64 and aarch64 Linux wheels from that archive with Maturin and Zig targeting glibc 2.17. It audits both wheels, checks metadata with Twine, lists archive contents, and installs the x86_64 wheel on CPython 3.11 and 3.13 to check notebook assets and compare diagnostics and SVG against the Rust fixtures.

Use the same source distribution for the remaining targets. On each host, unpack it and build from its `pyproject.toml` directory with Rust 1.99.0, Maturin 1.10.2, and a CPython 3.11 interpreter for the target. For macOS and Windows, run `maturin build --locked --release --compatibility pypi --target <target> --interpreter <python>`. The wheel tag should start with `cp311-abi3`.

| Wheel | Build and test on our machines |
| --- | --- |
| macOS arm64 | On Claw Mini, install the Xcode command line tools and the `aarch64-apple-darwin` Rust target. Build and install with arm64 CPython. |
| macOS x86_64 | On Claw Mini, use the Xcode SDK, the `x86_64-apple-darwin` Rust target and an x86_64 CPython under Rosetta. Run the install check with that x86_64 interpreter. |
| Windows x86_64 | Use x86_64 Windows on a physical host or VM with MSVC C++ Build Tools, a Windows SDK, the `x86_64-pc-windows-msvc` Rust target and x86_64 CPython 3.11 with its `python3.lib` import library. Build from the MSVC developer environment and install with x86_64 CPython. |

Run `twine check` and verify the installed extension and the chart fixtures on each target before release. See the [Maturin wheel build guide](https://www.maturin.rs/distribution.html) and the [PyO3 ABI guide](https://pyo3.rs/v0.28.3/building-and-distribution#py_limited_apiabi3).

MIT
