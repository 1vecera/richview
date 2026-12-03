"""Exercise the installed abi3 extension without starting a browser."""

import json
import struct
import sys
from array import array
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import richview_charts as rv
from richview_charts._native import NativeChart


def _check_native_fixtures(fixtures: Path) -> None:
    for name in ("line", "bar", "scatter"):
        fixture = fixtures / name
        spec = (fixture / "spec.json").read_text(encoding="utf-8")
        rows = (fixture / "data.json").read_text(encoding="utf-8")
        chart = NativeChart(spec, "rows", rows)
        diagnostics = json.loads((fixture / "diagnostics.json").read_text(encoding="utf-8"))
        assert json.loads(chart.validate()) == diagnostics, f"{name}: diagnostics differ from Rust"
        expected_svg = (fixture / "chart.svg").read_bytes()
        assert chart.to_svg(800).encode("utf-8") == expected_svg, f"{name}: SVG differs from Rust"
        print(f"Native diagnostics and SVG match Rust for {name}")
        if name == "line":
            marker = "data:font/woff2;base64,"
            assert marker.encode("utf-8") in expected_svg
            assert marker in chart.to_html()
            external_fonts = NativeChart(spec, "rows", rows, None, False).to_svg(800)
            assert marker not in external_fonts
            display = rv.line(json.loads(rows), x="date", y="share", color="country")
            _check_png_options(chart, display)
            mimebundle = display._repr_mimebundle_()
            if isinstance(mimebundle, tuple):
                mimebundle = mimebundle[0]
            assert isinstance(mimebundle, dict)
            assert "application/vnd.jupyter.widget-view+json" in mimebundle


def _check_png_options(native: NativeChart, chart: rv.Chart[rv.ChartSpec]) -> None:
    for scale, size in ((2, (1600, 901)), (1.5, (1200, 676))):
        png = native.to_png_scaled(800, scale)
        assert png[:16] == b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR"
        assert struct.unpack_from(">II", png, 16) == size
    expected_png = chart.to_png()
    assert chart._repr_mimebundle_(include=["image/png"]) == {"image/png": expected_png}
    try:
        chart.to_png(scale=100)
    except rv.ChartError as error:
        finding = error.diagnostics[-1]
        assert finding["code"] == "chart.failed"
        assert finding["path"] == "chart"
        assert finding["tag"] == "chart"
        assert "The PNG limit is 16777216 pixels" in finding["message"]
    else:
        raise AssertionError("PNG export exceeded the pixel limit")


def _check_static_fixtures(fixtures: Path) -> None:
    with TemporaryDirectory(dir=fixtures) as temp:
        image = Path(temp) / "chart.png"
        for kind in ("scatter", "boxplot"):
            fixture = json.loads((fixtures / f"{kind}.json").read_bytes())
            for preset in ("sleek", "air"):
                spec = {**fixture["spec"], "theme": {"preset": preset}}
                chart: rv.Chart[rv.ChartSpec] = rv.Chart(fixture["rows"], kind, spec["encoding"])
                with patch.object(chart, "spec", return_value=spec):
                    svg = chart.to_svg()
                    png = chart.to_png(image)
                expected = fixtures / "native" / preset
                assert svg.encode("utf-8") == (expected / f"{kind}.svg").read_bytes()
                assert png == image.read_bytes() == (expected / f"{kind}.png").read_bytes()
                marker = "legend" if kind == "scatter" else "method"
                assert f'data-rv-export="{marker}"' in svg
                print(f"{kind}/{preset}: Python SVG and PNG match Rust, including the {marker}")


def _check_contract_stub() -> None:
    chart = rv.line([{"date": "2026-03-01", "share": 0.27}], x="date", y="share")
    assert chart.validate() == [
        {
            "code": "chart.test",
            "level": "info",
            "message": "1 rows",
            "path": "chart.encoding.x",
            "line": 7,
            "tag": "chart",
        }
    ]
    assert chart.to_svg(width=640) == '<svg width="640"></svg>'
    assert chart.to_png() == b"contract-fixture"
    assert chart.to_html().startswith("<!doctype html>")

    invalid = rv.line([], x="missing", y="share")
    assert invalid.validate()[0]["code"] == "block.field"
    try:
        invalid.to_html()
    except rv.ChartError as error:
        assert error.diagnostics == invalid.validate()
    else:
        raise AssertionError("A chart with engine errors exported")

    table = [
        ("timestamp", "timestamp", array("q", [123, 0]), b"\x01\x00"),
        ("share", "number", array("d", [0.27, 0]), b"\x01\x00"),
        ("country", "text", ["CZ", None], None),
    ]
    native = NativeChart(json.dumps(chart.spec()), "columns", table, "cs-CZ")
    assert json.loads(native.validate())[0]["message"] == (
        "timestamp=TimestampMillis([Some(123), None]), share=Number([Some(0.27), None]), "
        'country=Text([Some("CZ"), None])'
    )
    prepared = json.loads(native.prepared())
    assert prepared["payload"] == {"fixture": "projected", "lang": "cs-CZ"}


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--static-fixtures":
        _check_static_fixtures(Path(sys.argv[2]))
    elif len(sys.argv) != 2:
        raise SystemExit("Pass the chart fixture directory, --static-fixtures <doc fixtures> or --contract-stub")
    elif sys.argv[1] == "--contract-stub":
        _check_contract_stub()
    else:
        _check_native_fixtures(Path(sys.argv[1]))
