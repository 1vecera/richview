"""Adapt Python tabular inputs without importing optional table libraries."""

from __future__ import annotations

import json
from array import array
from collections.abc import Mapping
from datetime import UTC, date, datetime
from math import isnan
from typing import TYPE_CHECKING, Protocol, TypeAlias, cast

if TYPE_CHECKING:
    from collections.abc import Iterable, Sequence

__all__ = ["adapt_table", "table_column_names"]

Column: TypeAlias = tuple[str, str, "array[int] | array[float] | bytes | list[object]", bytes | None]

_EPOCH = datetime(1970, 1, 1, tzinfo=UTC)


class _PandasColumn(Protocol):
    dtype: object

    def tolist(self) -> list[object]: ...


class _PandasTable(Protocol):
    columns: Iterable[object]

    def __getitem__(self, name: str) -> _PandasColumn: ...


class _PolarsColumn(Protocol):
    dtype: object

    def to_list(self) -> list[object]: ...


class _PolarsTable(Protocol):
    columns: Iterable[str]

    def get_column(self, name: str) -> _PolarsColumn: ...


class _ArrowColumn(Protocol):
    type: object

    def to_pylist(self) -> list[object]: ...


class _ArrowTable(Protocol):
    column_names: Iterable[str]

    def column(self, index: int) -> _ArrowColumn: ...


def table_column_names(table: object, required: set[str]) -> set[str] | None:
    """Read column names without converting values or importing table libraries."""
    if isinstance(table, list):
        names: set[str] = set()
        for row in cast("list[object]", table):
            if not isinstance(row, Mapping):
                return None
            names.update(name for name in cast("Mapping[object, object]", row) if isinstance(name, str))
            if required <= names:
                return names
        return names or None
    library = type(table).__module__.split(".")[0]
    if library in {"pandas", "polars"}:
        return set(_column_names(cast("_PandasTable | _PolarsTable", table).columns))
    if library == "pyarrow":
        return set(_column_names(cast("_ArrowTable", table).column_names))
    return None


def adapt_table(table: object) -> tuple[str, object]:
    """Convert optional tables to typed buffers and lists of dicts to JSON rows."""
    if isinstance(table, list):
        rows = [
            {key: _row_scalar(value) for key, value in row.items()} for row in cast("list[Mapping[str, object]]", table)
        ]
        return "rows", json.dumps(rows, allow_nan=False)
    library = type(table).__module__.split(".")[0]
    if library == "pandas":
        frame = cast("_PandasTable", table)
        return "columns", [
            _column(name, dtype=str(series.dtype), values=series.tolist())
            for name in _column_names(frame.columns)
            for series in (frame[name],)
        ]
    if library == "polars":
        frame = cast("_PolarsTable", table)
        return "columns", [
            _column(name, dtype=str(series.dtype), values=series.to_list())
            for name in _column_names(frame.columns)
            for series in (frame.get_column(name),)
        ]
    if library == "pyarrow":
        frame = cast("_ArrowTable", table)
        return "columns", [
            _column(name, dtype=str(column.type), values=column.to_pylist())
            for index, name in enumerate(_column_names(frame.column_names))
            for column in (frame.column(index),)
        ]
    raise TypeError("Expected a list of dicts or a pandas, Polars or PyArrow table")


def _column_names(values: Iterable[object]) -> list[str]:
    names: list[str] = []
    for value in values:
        if not isinstance(value, str):
            raise TypeError("Chart column names must be strings")
        names.append(value)
    if len(set(names)) != len(names):
        raise ValueError("Chart column names must be unique")
    return names


def _column(name: str, *, dtype: str, values: Sequence[object]) -> Column:
    normalized = [value if not _is_missing(value) else None for value in values]
    kind = _column_kind(name, dtype=dtype.lower(), values=normalized)
    if kind == "text":
        return name, kind, normalized, None
    if kind == "date":
        dates: list[object] = [cast("date", value).isoformat() if value is not None else None for value in normalized]
        return name, kind, dates, None

    valid = bytes(value is not None for value in normalized)
    if kind == "number":
        numbers = array("d", (float(cast("float", value)) if value is not None else 0 for value in normalized))
        return name, kind, numbers, valid
    if kind == "boolean":
        return name, kind, bytes(bool(value) for value in normalized), valid
    if kind == "timestamp":
        timestamps = array(
            "q", (_timestamp_ms(cast("datetime", value)) if value is not None else 0 for value in normalized)
        )
        return name, kind, timestamps, valid
    return name, kind, array("q", (cast("int", value) if value is not None else 0 for value in normalized)), valid


def _column_kind(name: str, *, dtype: str, values: Sequence[object]) -> str:
    if dtype.startswith(("int", "uint")):
        return "integer"
    if dtype.startswith(("float", "double", "halffloat")):
        return "number"
    if dtype.startswith("bool"):
        return "boolean"
    if dtype.startswith(("datetime", "timestamp")):
        return "timestamp"
    if dtype.startswith("date"):
        return "date"
    if dtype.startswith(("str", "large_string", "utf8")):
        return "text"

    observed = {type(value) for value in values if value is not None}
    for types, kind in (
        ({bool}, "boolean"),
        ({int}, "integer"),
        ({float, int}, "number"),
        ({str}, "text"),
        ({date}, "date"),
        ({datetime}, "timestamp"),
    ):
        if observed and observed <= types:
            return kind
    if not observed:
        return "text"
    raise TypeError(f"Column {name!r} does not contain one supported scalar type ({dtype})")


def _timestamp_ms(value: datetime) -> int:
    delta = (value.replace(tzinfo=UTC) if value.tzinfo is None else value) - _EPOCH
    return (delta.days * 86_400 + delta.seconds) * 1_000 + delta.microseconds // 1_000


def _row_scalar(value: object) -> object:
    if _is_missing(value):
        return None
    if isinstance(value, date):
        return value.isoformat()
    return value


def _is_missing(value: object) -> bool:
    return (isinstance(value, float) and isnan(value)) or (
        type(value).__module__.startswith("pandas.") and type(value).__name__ in {"NAType", "NaTType"}
    )
