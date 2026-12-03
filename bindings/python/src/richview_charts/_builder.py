"""Build chart specifications and render them through the shared engine."""

from __future__ import annotations

import json
from collections.abc import Sequence
from copy import deepcopy
from difflib import get_close_matches
from pathlib import Path
from typing import TYPE_CHECKING, Generic, Literal, NotRequired, Self, TypeAlias, TypedDict, TypeVar, cast, get_args

from ._spec import _SEQUENCE_CHANNELS, ChartSpec, Preset, ThemeStep
from ._table import adapt_table, table_column_names

if TYPE_CHECKING:
    from collections.abc import Mapping

    from ._native import NativeChart
    from ._widget import ChartWidget

__all__ = ["Chart", "ChartError", "Diagnostic", "HighlightValue", "theme"]

HighlightValue: TypeAlias = str | int | float | bool
Scalar: TypeAlias = HighlightValue | None
Action: TypeAlias = Literal["table", "png", "csv", "expand", "reset"]
Actions: TypeAlias = bool | Sequence[Action]

S = TypeVar("S", bound=ChartSpec, covariant=True)
T = TypeVar("T")

_default_theme: dict[str, object] | None = None
_PRESETS: tuple[str, ...] = get_args(Preset)


class Diagnostic(TypedDict):
    """Describe a finding from the chart engine."""

    level: str
    code: str
    message: str
    path: str
    line: NotRequired[int | None]
    tag: NotRequired[str | None]


class ChartError(ValueError):
    """Carry the diagnostics emitted when the engine refuses a chart."""

    def __init__(self, diagnostics: list[Diagnostic]) -> None:
        self.diagnostics = diagnostics
        super().__init__("; ".join(item["message"] for item in diagnostics))


# BEGIN GENERATED default theme
def theme(
    preset: Preset,
    *,
    corners: ThemeStep | None = None,
    gridlines: ThemeStep | None = None,
    lines: ThemeStep | None = None,
    motion: ThemeStep | None = None,
    text_size: ThemeStep | None = None,
    tint: ThemeStep | None = None,
    background: str | None = None,
    brand: str | None = None,
    secondary: str | None = None,
) -> None:
    """Set the default theme for charts created afterwards.

    Use `xsmall`, `small`, `medium`, `large`, `xlarge`. The preset's own value is `medium`.

    Args:
        preset: The base palette, typography and visual settings.
        corners: Images, embeds, code, the readout and bar ends.
        gridlines: The chart's soft rules: gridlines, and the tracks and empty cells some charts draw.
        lines: Header bars, callout and metric rules (hairlines stay at least 1 px).
        motion: How far and how long blocks and charts move.
        text_size: The whole type scale.
        tint: How much of your hue the page, rules and text carry.
        background: The authored background colour.
        brand: The authored brand colour.
        secondary: The authored secondary colour.

    Example:
        rv.theme("air", text_size="large")
    """
    options: dict[str, object] = {
        "corners": corners,
        "gridlines": gridlines,
        "lines": lines,
        "motion": motion,
        "text_size": text_size,
        "tint": tint,
        "background": background,
        "brand": brand,
        "secondary": secondary,
    }
    global _default_theme
    _default_theme = _make_theme(preset, options)


# END GENERATED default theme


class Chart(Generic[S]):
    """Build a chart from named columns and pass it to the shared engine."""

    def __init__(self, table: object, kind: str, options: Mapping[str, object], /) -> None:  # noqa: PLR0917
        self._table = table
        self._kind = kind
        self._encoding = {
            key: list(value) if isinstance(value, tuple) else deepcopy(value)
            for key, value in options.items()
            if key not in {"title", "highlight"}
        }
        _check_columns(kind, table, encoding=self._encoding)
        self._title = options.get("title")
        self._subtitle: str | None = None
        self._settings: dict[str, object] = {}
        self._native: NativeChart | None = None
        self._native_options: tuple[str | None, bool] = (None, True)
        self._widget_findings: list[Diagnostic] | None = None
        if _default_theme is not None:
            self._settings["theme"] = deepcopy(_default_theme)
        if "highlight" in options:
            self.highlight(cast("HighlightValue | Sequence[HighlightValue]", options["highlight"]))

    def spec(self) -> S:
        """Return an independent copy of the chart specification."""
        result = {
            "v": 1,
            "type": self._kind,
            **({"title": self._title} if self._title is not None else {}),
            **({"subtitle": self._subtitle} if self._subtitle is not None else {}),
            "encoding": self._encoding,
            **self._settings,
        }
        return cast("S", deepcopy(result))

    def subtitle(self, text: str) -> Self:
        """Set the chart subtitle."""
        self._subtitle = text
        self._invalidate()
        return self

    # BEGIN GENERATED x axis
    def x(
        self,
        *,
        digits: int | None = None,
        format: Literal["number", "number_compact", "percent", "year"] | None = None,
        label: str | None = None,
        locale: Literal["en-US", "en-GB", "cs-CZ", "de-DE", "ja-JP"] | None = None,
        unit: str | None = None,
    ) -> Self:
        """Set the x-axis options.

        Args:
            digits: Significant digits of x values on this axis, from 2 to 6.
            format: The number format of x values.
            label: The x axis title.
            locale: The locale of x values and calendar labels; the report's lang otherwise.
            unit: A unit printed with x values, by the unit rule.

        Example:
            chart.x(label="Month")
        """
        options: dict[str, object] = {
            "digits": digits,
            "format": format,
            "label": label,
            "locale": locale,
            "unit": unit,
        }
        return self._axis("x", options=options)

    # END GENERATED x axis

    # BEGIN GENERATED y axis
    def y(
        self,
        *,
        digits: int | None = None,
        format: Literal["number", "number_compact", "percent", "year"] | None = None,
        label: str | None = None,
        max: float | None = None,
        min: float | None = None,
        unit: str | None = None,
    ) -> Self:
        """Set the y-axis options.

        Args:
            digits: Significant digits of values on this axis, from 2 to 6.
            format: The number format of values.
            label: The value axis title.
            max: The highest value the axis shows.
            min: The lowest value the axis shows; below axes.y.max.
            unit: A unit printed with values, by the unit rule.

        Example:
            chart.y(format="percent", label="Share")
        """
        options: dict[str, object] = {
            "digits": digits,
            "format": format,
            "label": label,
            "max": max,
            "min": min,
            "unit": unit,
        }
        return self._axis("y", options=options)

    # END GENERATED y axis

    def _axis(self, name: str, *, options: Mapping[str, object]) -> Self:
        axes = cast("dict[str, object]", self._settings.setdefault("axes", {}))
        axes[name] = {key: value for key, value in options.items() if value is not None}
        self._invalidate()
        return self

    def highlight(self, value: HighlightValue | Sequence[HighlightValue]) -> Self:
        """Highlight one value or a sequence of values in the bound color column.

        For example, call `chart.highlight("CZ")` on a chart with `color="country"`.
        """
        color = self._encoding.get("color")
        if not isinstance(color, str):
            raise ValueError("Highlight requires a color column. Set color to the column that contains these values.")
        include = [value] if isinstance(value, (str, int, float)) else list(value)
        self._settings["highlight"] = {"by": color, "include": include}
        self._invalidate()
        return self

    def note(self, text: str, /, **anchor: Scalar) -> Self:
        """Add a point note at the supplied data coordinates.

        Give both coordinates using field names or axis keys. For example, call
        `chart.note("Price cut", date="2026-03-01", share=0.31)`.
        """
        return self._annotate({"kind": "point", "at": anchor, "text": text})

    def label(self, text: str, /, **anchor: Scalar) -> Self:
        """Label the supplied data coordinates with text.

        For example, call `chart.label("Peak", date="2026-03-01", share=0.31)`.
        """
        return self._annotate({"kind": "text", "at": anchor, "text": text})

    def rule(self, *, x: Scalar = None, y: Scalar = None, text: str | None = None) -> Self:
        """Draw a rule at one axis value and optionally label it.

        Supply either `x` or `y`. For example, call `chart.rule(y=0.25, text="Target")`.
        """
        axis, value = _single_axis(x, y)
        return self._annotate({"kind": "line", "at": {axis: value}, **_annotation_text(text)})

    def band(
        self, *, x: tuple[Scalar, Scalar] | None = None, y: tuple[Scalar, Scalar] | None = None, text: str | None = None
    ) -> Self:
        """Shade the interval between a start and end on one axis.

        Supply either `x` or `y` as a pair. For example, call
        `chart.band(x=("2026-06-01", "2026-08-31"), text="Summer")`.
        """
        axis, (start, end) = _single_axis(x, y)
        return self._annotate({"kind": "band", "from": {axis: start}, "to": {axis: end}, **_annotation_text(text)})

    def range(self, start: Mapping[str, Scalar], end: Mapping[str, Scalar], *, text: str | None = None) -> Self:
        """Shade a range between two mappings of data coordinates.

        For example, call `chart.range({"x": 1, "y": 2}, {"x": 3, "y": 4}, text="Window")`.
        """
        return self._annotate({"kind": "range", "from": dict(start), "to": dict(end), **_annotation_text(text)})

    def _annotate(self, annotation: dict[str, object]) -> Self:
        cast("list[object]", self._settings.setdefault("annotations", [])).append(annotation)
        self._invalidate()
        return self

    # BEGIN GENERATED chart theme
    def theme(
        self,
        preset: Preset,
        *,
        corners: ThemeStep | None = None,
        gridlines: ThemeStep | None = None,
        lines: ThemeStep | None = None,
        motion: ThemeStep | None = None,
        text_size: ThemeStep | None = None,
        tint: ThemeStep | None = None,
        background: str | None = None,
        brand: str | None = None,
        secondary: str | None = None,
    ) -> Self:
        """Set a preset and override its whole-chart settings.

        Use `xsmall`, `small`, `medium`, `large`, `xlarge`. The preset's own value is `medium`.

        Args:
            preset: The base palette, typography and visual settings.
            corners: Images, embeds, code, the readout and bar ends.
            gridlines: The chart's soft rules: gridlines, and the tracks and empty cells some charts draw.
            lines: Header bars, callout and metric rules (hairlines stay at least 1 px).
            motion: How far and how long blocks and charts move.
            text_size: The whole type scale.
            tint: How much of your hue the page, rules and text carry.
            background: The authored background colour.
            brand: The authored brand colour.
            secondary: The authored secondary colour.

        Example:
            chart.theme("air", gridlines="small", text_size="large")
        """
        options: dict[str, object] = {
            "corners": corners,
            "gridlines": gridlines,
            "lines": lines,
            "motion": motion,
            "text_size": text_size,
            "tint": tint,
            "background": background,
            "brand": brand,
            "secondary": secondary,
        }
        self._settings["theme"] = _make_theme(preset, options)
        self._invalidate()
        return self

    # END GENERATED chart theme

    def validate(self) -> list[Diagnostic]:
        """Return validation findings from the shared engine in the kernel."""
        from ._native import NativeChartError

        try:
            return cast("list[Diagnostic]", json.loads(self._engine().validate()))
        except NativeChartError as error:
            return _read_findings(error)

    def diagnostics(self) -> list[Diagnostic]:
        """Return the latest notebook findings or validate in the kernel."""
        if self._widget_findings is not None:
            return deepcopy(self._widget_findings)
        return self.validate()

    def to_html(self, path: str | Path | None = None, *, locale: str | None = None) -> str:
        """Return self-contained interactive HTML and optionally write it to a file."""
        from ._native import NativeChartError

        try:
            html = self._engine(locale).to_html()
        except NativeChartError as error:
            raise ChartError(_read_findings(error)) from error
        if path is not None:
            Path(path).write_text(html, encoding="utf-8")
        return html

    def to_svg(
        self,
        path: str | Path | None = None,
        *,
        width: float = 800,
        locale: str | None = None,
        embed_fonts: bool = True,
    ) -> str:
        """Return static SVG and optionally write it to a file."""
        from ._native import NativeChartError

        try:
            svg = self._engine(locale, embed_fonts=embed_fonts).to_svg(width)
        except NativeChartError as error:
            raise ChartError(_read_findings(error)) from error
        if path is not None:
            Path(path).write_text(svg, encoding="utf-8")
        return svg

    def to_png(self, path: str | Path | None = None, *, width: float = 800, scale: float = 2) -> bytes:
        """Return PNG bytes rendered by Rust and write them to `path` if supplied.

        `width` sets the layout width in CSS pixels. `scale` multiplies both dimensions before rounding, so
        the default output is 1,600 pixels wide. The engine raises `ChartError` above 16,777,216 pixels.
        """
        from ._native import NativeChartError

        try:
            png = self._engine().to_png_scaled(width, scale)
        except NativeChartError as error:
            raise ChartError(_read_findings(error)) from error
        if path is not None:
            Path(path).write_bytes(png)
        return png

    def show(self, *, actions: Actions = True, locale: str | None = None, motion: bool | None = None) -> None:
        """Display a notebook chart with the selected controls, language and motion."""
        from IPython.display import display

        display(self._widget(actions=actions, locale=locale, motion=motion))

    def _repr_mimebundle_(
        self, *, include: Sequence[str] | None = None, exclude: Sequence[str] | None = None, **_options: object
    ) -> object:
        if include and "image/png" in include and (exclude is None or "image/png" not in exclude):
            return {"image/png": self.to_png()}
        return self._widget(actions=True, locale=None, motion=None)._repr_mimebundle_()

    def _widget(self, *, actions: Actions, locale: str | None, motion: bool | None) -> ChartWidget:
        from ._native import NativeChartError
        from ._widget import create_chart_widget

        try:
            engine = self._engine(locale)
            prepared = engine.prepared()
        except NativeChartError as error:
            raise ChartError(_read_findings(error)) from error
        return create_chart_widget(prepared, self._record_findings, engine=engine, actions=actions, motion=motion)

    def _record_findings(self, findings: list[Diagnostic], engine: NativeChart) -> None:
        if self._native is engine:
            self._widget_findings = findings

    def _invalidate(self) -> None:
        self._native = None
        self._widget_findings = None

    def _engine(self, locale: str | None = None, *, embed_fonts: bool = True) -> NativeChart:
        from ._native import NativeChart

        options = (locale, embed_fonts)
        if self._native is None or self._native_options != options:
            kind, table = adapt_table(self._table)
            self._native = NativeChart(json.dumps(self.spec(), allow_nan=False), kind, table, *options)
            self._native_options = options
            self._widget_findings = None
        return self._native


def _make_theme(preset: Preset, settings: Mapping[str, object]) -> dict[str, object]:
    if preset not in _PRESETS:
        raise ValueError(f"theme.preset {preset!r} is unknown. Use one of: {', '.join(_PRESETS)}.")
    result: dict[str, object] = {"preset": preset}
    colors = {key: settings[key] for key in ("background", "brand", "secondary") if settings.get(key) is not None}
    if colors:
        result["colors"] = colors
    result.update(
        {key.replace("_", "-"): value for key, value in settings.items() if value is not None and key not in colors}
    )
    return result


def _check_columns(kind: str, table: object, *, encoding: Mapping[str, object]) -> None:
    references: list[tuple[str, str]] = []
    for channel, binding in encoding.items():
        if channel in _SEQUENCE_CHANNELS:
            if not isinstance(binding, Sequence) or isinstance(binding, (str, bytes, bytearray)):
                raise TypeError(f"{kind}.{channel} needs a sequence of column names. Pass a list of strings.")
            values = cast("Sequence[object]", binding)
        else:
            values = (binding,)
        for value in values:
            if not isinstance(value, str):
                raise TypeError(f"{kind}.{channel} needs a column name, got {value!r}. Pass a name from the table.")
            references.append((channel, value))
    if not references:
        return
    names = table_column_names(table, {name for _, name in references})
    if names is None:
        return
    for channel, name in references:
        if name not in names:
            suggestions = get_close_matches(name, sorted(names), n=1)
            fix = f"Use {suggestions[0]!r}" if suggestions else f"Use one of: {', '.join(sorted(names))}"
            raise ValueError(f"{kind}.{channel} names {name!r}, which is absent from the table. {fix}.")


def _single_axis(x: T | None, y: T | None) -> tuple[str, T]:
    if x is not None and y is None:
        return "x", x
    if y is not None and x is None:
        return "y", y
    raise ValueError("Supply exactly one of x or y")


def _annotation_text(text: str | None) -> dict[str, str]:
    return {} if text is None else {"text": text}


def _read_findings(error: Exception) -> list[Diagnostic]:
    return cast("list[Diagnostic]", json.loads(str(error)))
