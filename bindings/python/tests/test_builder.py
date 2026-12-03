"""Check the Python spec contract against the shared binding fixture."""

import json
from collections.abc import Callable
from inspect import Parameter, signature
from pathlib import Path
from typing import cast

import pytest

import richview_charts as rv
from richview_charts import _builder

_FIXTURES = Path(__file__).resolve().parents[3] / "packages" / "charts-js" / "test"


def test_shared_spec() -> None:
    """Match the exact JSON emitted by the TypeScript builder."""
    rows: object = json.loads((_FIXTURES / "market-share.data.json").read_text())
    chart = (
        rv.line(rows, x="date", y="share", color="country", title="CZ leads since March")
        .subtitle("Monthly market share by country")
        .y(format="percent", label="Share")
        .highlight("CZ")
        .note("Price cut", date="2026-03-01", share=0.31)
        .rule(y=0.25, text="Target")
        .band(x=("2026-06-01", "2026-08-31"), text="Summer")
        .theme("midnight", brand="#0b5fff", text_size="large")
    )
    actual = json.dumps(chart.spec(), separators=(",", ":"), ensure_ascii=False) + "\n"
    assert actual == (_FIXTURES / "market-share.spec.json").read_text()


def test_remaining_annotations_and_snapshot() -> None:
    """Build the other annotation forms and isolate snapshots from mutations."""
    chart = (
        rv.line([], x="date", y="value", color="country", highlight=["CZ"])
        .x(locale="cs-CZ")
        .rule(x="2026-01-01")
        .band(y=(0, 1))
        .range({"x": "2026-01-01", "y": 0}, {"x": "2026-01-02", "y": 1}, text="Range")
        .label("Here", x="2026-01-01", y=1)
    )
    spec = chart.spec()
    assert spec["annotations"] == [
        {"kind": "line", "at": {"x": "2026-01-01"}},
        {"kind": "band", "from": {"y": 0}, "to": {"y": 1}},
        {"kind": "range", "from": {"x": "2026-01-01", "y": 0}, "to": {"x": "2026-01-02", "y": 1}, "text": "Range"},
        {"kind": "text", "at": {"x": "2026-01-01", "y": 1}, "text": "Here"},
    ]
    assert spec["axes"]["x"] == {"locale": "cs-CZ"}
    spec["encoding"]["x"] = "value"
    assert chart.spec()["encoding"]["x"] == "date"


def test_default_theme() -> None:
    """Apply the notebook default to new charts and allow an explicit override."""
    previous = _builder._default_theme
    try:
        rv.theme("air", gridlines="small")
        chart = rv.line([], x="date", y="value")
        assert chart.spec()["theme"] == {"preset": "air", "gridlines": "small"}
        assert chart.theme("midnight").spec()["theme"] == {"preset": "midnight"}
        assert rv.histogram([], x="value").spec()["theme"] == {"preset": "air", "gridlines": "small"}
    finally:
        _builder._default_theme = previous


def test_factory_signatures_and_call_errors() -> None:
    """Expose keyword channels to editors and reject invalid calls before rendering."""
    for factory, required in ((rv.line, "x"), (rv.sankey, "target"), (rv.boxplot, "y")):
        parameter = signature(factory).parameters[required]
        assert parameter.kind == Parameter.KEYWORD_ONLY
        assert parameter.default is Parameter.empty
        assert factory.__doc__ and "Example:" in factory.__doc__

    rows = [{"date": "2026-03-01", "share": 0.31, "source": "A", "target": "B"}]
    with pytest.raises(ValueError, match=r"line\.x names 'daet'.*Use 'date'"):
        rv.line(rows, x="daet", y="share")
    with pytest.raises(TypeError, match="required keyword-only argument: 'target'"):
        cast("Callable[..., object]", rv.sankey)(rows, source="source", y="share")
    with pytest.raises(TypeError, match=r"boxplot\.y needs a column name.*Pass a name"):
        cast("Callable[..., object]", rv.boxplot)(rows, y=1)
    with pytest.raises(ValueError, match=r"theme\.preset 'unknown'.*Use one of:.*air"):
        cast("Callable[..., object]", rv.line(rows, x="date", y="share").theme)("unknown")
