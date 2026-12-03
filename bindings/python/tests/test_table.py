"""Check ingress adapters against supported tables and nullable columns."""

from __future__ import annotations

from array import array
from datetime import UTC, datetime, timedelta, timezone
from typing import cast

import pytest

from richview_charts._table import Column, adapt_table


@pytest.mark.parametrize("library", ["pandas", "polars", "pyarrow"])
def test_tabular_adapters(library: str) -> None:
    """Carry typed values, epoch milliseconds and missingness through the buffer interface."""
    module = pytest.importorskip(library)
    dates = [
        datetime(1970, 1, 1, 1, 0, 0, 123000, tzinfo=timezone(timedelta(hours=1))),
        None,
    ]
    observations = {"date": dates, "share": [0.27, None], "country": ["CZ", None]}
    table = module.table(observations) if library == "pyarrow" else module.DataFrame(observations)
    kind, payload = adapt_table(table)
    assert kind == "columns"
    assert cast("list[Column]", payload) == [
        ("date", "timestamp", array("q", [123, 0]), b"\x01\x00"),
        ("share", "number", array("d", [0.27, 0]), b"\x01\x00"),
        ("country", "text", ["CZ", None], None),
    ]


def test_row_adapter() -> None:
    """Keep row ingress as JSON with ISO timestamps and explicit missing values."""
    kind, payload = adapt_table([{"date": datetime(1970, 1, 1, tzinfo=UTC), "share": float("nan")}])
    assert kind == "rows"
    assert payload == '[{"date": "1970-01-01T00:00:00+00:00", "share": null}]'
