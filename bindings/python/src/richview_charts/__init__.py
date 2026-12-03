# Generated from the chart schema, registry reference and docs fixtures.
from __future__ import annotations

from collections.abc import Sequence

from ._builder import Chart, ChartError, Diagnostic, HighlightValue, theme
from ._spec import ChartSpec
from ._spec import LineSpec
from ._spec import BarSpec
from ._spec import ScatterSpec
from ._spec import AreaSpec
from ._spec import PieSpec
from ._spec import HeatmapSpec
from ._spec import HistogramSpec
from ._spec import BoxplotSpec
from ._spec import IntervalSpec
from ._spec import WaterfallSpec
from ._spec import TreemapSpec
from ._spec import FunnelSpec
from ._spec import DumbbellSpec
from ._spec import BandSpec
from ._spec import BulletSpec
from ._spec import CandlestickSpec
from ._spec import IcicleSpec
from ._spec import MapSpec
from ._spec import OhlcSpec
from ._spec import RadarSpec
from ._spec import SunburstSpec
from ._spec import ParetoSpec
from ._spec import TreeSpec
from ._spec import ComboSpec
from ._spec import RoseSpec
from ._spec import WaffleSpec
from ._spec import GaugeSpec
from ._spec import CalendarSpec
from ._spec import StreamgraphSpec
from ._spec import RibbonSpec
from ._spec import SankeySpec
from ._spec import AlluvialSpec
from ._spec import ChordSpec
from ._spec import NetworkSpec
from ._spec import LollipopSpec
from ._spec import ViolinSpec
from ._spec import DotplotSpec
from ._spec import Bin2dSpec
from ._spec import HexbinSpec
from ._spec import DensitySpec
from ._spec import EcdfSpec
from ._spec import QqSpec
from ._spec import StripSpec
from ._spec import SplomSpec
from ._spec import ParallelSpec
from ._spec import GanttSpec
from ._spec import ContourSpec
from ._spec import PackedBubbleSpec
from ._spec import WordcloudSpec
from ._spec import VennSpec
from ._spec import VectorSpec
from ._spec import FlowSpec
from ._spec import PivotSpec
from ._spec import SurfaceSpec
from ._spec import Scatter3dSpec
from ._spec import Bar3dSpec

__all__ = [
    "Chart",
    "ChartSpec",
    "ChartError",
    "Diagnostic",
    "theme",
    "line",
    "bar",
    "scatter",
    "area",
    "pie",
    "heatmap",
    "histogram",
    "boxplot",
    "interval",
    "waterfall",
    "treemap",
    "funnel",
    "dumbbell",
    "band",
    "bullet",
    "candlestick",
    "icicle",
    "map",
    "ohlc",
    "radar",
    "sunburst",
    "pareto",
    "tree",
    "combo",
    "rose",
    "waffle",
    "gauge",
    "calendar",
    "streamgraph",
    "ribbon",
    "sankey",
    "alluvial",
    "chord",
    "network",
    "lollipop",
    "violin",
    "dotplot",
    "bin2d",
    "hexbin",
    "density",
    "ecdf",
    "qq",
    "strip",
    "splom",
    "parallel",
    "gantt",
    "contour",
    "packed_bubble",
    "wordcloud",
    "venn",
    "vector",
    "flow",
    "pivot",
    "surface",
    "scatter3d",
    "bar3d",
]

def line(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[LineSpec]:
    """Draw values over a time axis, one line per series.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"bike": "Classic", "month": "2025-01", "trips": 41200},
            {"bike": "Classic", "month": "2025-02", "trips": 43900},
            {"bike": "Classic", "month": "2025-03", "trips": 58300},
        ]
        chart = rv.line(
            rows,
            x="month",
            y="trips",
            color="bike",
            title="E-bikes overtook classic bikes in July",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "line", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def bar(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[BarSpec]:
    """Draw values per category, one bar per series.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"checkpoint": "Terminal 1 North", "minutes": 31},
            {"checkpoint": "Terminal 2 West", "minutes": 14},
            {"checkpoint": "Terminal 1 South", "minutes": 12},
        ]
        chart = rv.bar(
            rows,
            x="checkpoint",
            y="minutes",
            title="Terminal 1 North kept passengers waiting twice the promised time",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "bar", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def scatter(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    label: str | None = None,
    size: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[ScatterSpec]:
    """Draw points on two numeric axes, optionally sized and labelled.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        label: Optional. Column name. The column whose values label scatter points.
        size: Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"altitude": 1720, "bags": 22, "farm": "La Esperanza", "process": "Natural", "score": 90.5},
            {"altitude": 1900, "bags": 30, "farm": "Las Nubes", "process": "Natural", "score": 89},
            {"altitude": 1560, "bags": 75, "farm": "San Isidro", "process": "Natural", "score": 87.5},
        ]
        chart = rv.scatter(
            rows,
            x="altitude",
            y="score",
            color="process",
            label="farm",
            size="bags",
            title="Higher farms scored better, with one frost-hit exception",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "label": label,
        "size": size,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "scatter", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def area(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[AreaSpec]:
    """Draw values over a time axis, filled to the baseline.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"hour": 0, "mw": 22, "source": "Wind"},
            {"hour": 2, "mw": 24, "source": "Wind"},
            {"hour": 4, "mw": 23, "source": "Wind"},
        ]
        chart = rv.area(
            rows,
            x="hour",
            y="mw",
            color="source",
            title="Solar carried the island's midday load; diesel filled the evening peak",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "area", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def pie(
    table: object,
    /,
    *,
    x: str,
    y: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[PieSpec]:
    """Draw shares of a total by category.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"litres": 34, "use": "Showers"},
            {"litres": 24, "use": "Toilets"},
            {"litres": 17, "use": "Laundry"},
        ]
        chart = rv.pie(
            rows,
            x="use",
            y="litres",
            title="Showers and toilets use more than half of a household's water",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "detail": detail,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "pie", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def heatmap(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[HeatmapSpec]:
    """Draw a grid of cells coloured by a numeric value.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Required. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"day": "Mon", "hour": "06:00", "swimmers": 40},
            {"day": "Mon", "hour": "09:00", "swimmers": 16},
            {"day": "Mon", "hour": "12:00", "swimmers": 34},
        ]
        chart = rv.heatmap(
            rows,
            x="hour",
            y="day",
            color="swimmers",
            title="The pool is busiest on weekday evenings and Saturday mornings",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "heatmap", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y", "color"}
    })


def histogram(
    table: object,
    /,
    *,
    x: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[HistogramSpec]:
    """Draw counts of one numeric field in bins.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"minutes": 209},
            {"minutes": 217},
            {"minutes": 218},
        ]
        chart = rv.histogram(
            rows,
            x="minutes",
            title="Runners bunch just under the four-hour mark",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "histogram", {
        key: value for key, value in options.items() if value is not None or key in {"x"}
    })


def boxplot(
    table: object,
    /,
    *,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    x: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[BoxplotSpec]:
    """Draw the distribution of a numeric field per category.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        x: Optional. Column name. The column on the x axis or the categories.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"oven": "Wood-fired", "seconds": 88},
            {"oven": "Wood-fired", "seconds": 90},
            {"oven": "Wood-fired", "seconds": 92},
        ]
        chart = rv.boxplot(
            rows,
            y="seconds",
            x="oven",
            title="The wood-fired oven bakes a pizza in half the time, and more evenly",
        )
        chart.spec()
    """
    options = {
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "x": x,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "boxplot", {
        key: value for key, value in options.items() if value is not None or key in {"y"}
    })


def interval(
    table: object,
    /,
    *,
    x: str,
    lower: str,
    upper: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    y: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[IntervalSpec]:
    """Draw authored lower and upper bounds per category, with an optional estimate.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        lower: Required. Column name. The column with each interval's lower bound; interval charts only.
        upper: Required. Column name. The column with each interval's upper bound; interval charts only.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        y: Optional. Column name. The column that gives the values.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"high": 62, "low": 54, "proposal": "Library", "share": 58},
            {"high": 51, "low": 43, "proposal": "Sports hall", "share": 47},
            {"high": 35, "low": 27, "proposal": "Car park", "share": 31},
        ]
        chart = rv.interval(
            rows,
            x="proposal",
            lower="low",
            upper="high",
            y="share",
            title="Only the library has majority support beyond the margin of error",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "lower": lower,
        "upper": upper,
        "color": color,
        "detail": detail,
        "facet": facet,
        "y": y,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "interval", {
        key: value for key, value in options.items() if value is not None or key in {"x", "lower", "upper"}
    })


def waterfall(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    measure: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[WaterfallSpec]:
    """Draw signed steps from a start to a total, each step drawn from the running level.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        measure: Optional. Column name. The column that marks each waterfall row as `delta` (a step), `start` or `total`.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"amount": 2000, "kind": "start", "step": "January"},
            {"amount": 900, "step": "Referrals"},
            {"amount": 350, "step": "Search"},
        ]
        chart = rv.waterfall(
            rows,
            x="step",
            y="amount",
            measure="kind",
            title="Referrals more than made up for every reader the newsletter lost",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "measure": measure,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "waterfall", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def treemap(
    table: object,
    /,
    *,
    label: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    parent: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[TreemapSpec]:
    """Draw a hierarchy of named parts whose tile areas are their values.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        label: Required. Column name. The column whose values label scatter points.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        parent: Optional. Column name. The column that names each row's parent tile in a treemap.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"part": "Forest"},
            {"kind": "Forest", "km2": 310, "part": "Conifer forest"},
            {"kind": "Forest", "km2": 190, "part": "Broadleaf forest"},
        ]
        chart = rv.treemap(
            rows,
            label="part",
            y="km2",
            parent="kind",
            title="Forest covers more than half the national park",
        )
        chart.spec()
    """
    options = {
        "label": label,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "parent": parent,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "treemap", {
        key: value for key, value in options.items() if value is not None or key in {"label", "y"}
    })


def funnel(
    table: object,
    /,
    *,
    x: str,
    y: str,
    detail: Sequence[str] | None = None,
    title: str | None = None,
) -> Chart[FunnelSpec]:
    """Draw stages from first to last as centred bands as wide as their values.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"stage": "Planted", "trees": 9600},
            {"stage": "First summer", "trees": 6900},
            {"stage": "First winter", "trees": 4700},
        ]
        chart = rv.funnel(
            rows,
            x="stage",
            y="trees",
            title="One in five seedlings became an established tree",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "detail": detail,
        "title": title,
    }
    return Chart(table, "funnel", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def dumbbell(
    table: object,
    /,
    *,
    x: str,
    lower: str,
    upper: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[DumbbellSpec]:
    """Draw a line per category between two values, with a hollow start and a filled end.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        lower: Required. Column name. The column with each interval's lower bound; interval charts only.
        upper: Required. Column name. The column with each interval's upper bound; interval charts only.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"after": 66, "before": 48, "school": "Elm Park"},
            {"after": 67, "before": 52, "school": "Mill Lane"},
            {"after": 70, "before": 61, "school": "St Anne's"},
        ]
        chart = rv.dumbbell(
            rows,
            x="school",
            lower="before",
            upper="after",
            title="Reading scores rose in every school, most where they started lowest",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "lower": lower,
        "upper": upper,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "dumbbell", {
        key: value for key, value in options.items() if value is not None or key in {"x", "lower", "upper"}
    })


def band(
    table: object,
    /,
    *,
    x: str,
    lower: str,
    upper: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    y: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[BandSpec]:
    """Draw a filled range between a lower and an upper value over x, with an optional line for a central value.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        lower: Required. Column name. The column with each interval's lower bound; interval charts only.
        upper: Required. Column name. The column with each interval's upper bound; interval charts only.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        y: Optional. Column name. The column that gives the values.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"day": "2025-04-07", "high": 2.2, "level": 2.1, "low": 2},
            {"day": "2025-04-08", "high": 2.5, "level": 2.3, "low": 2.1},
            {"day": "2025-04-09", "high": 3, "level": 2.7, "low": 2.5},
        ]
        chart = rv.band(
            rows,
            x="day",
            lower="low",
            upper="high",
            y="level",
            title="The river could pass its flood stage this weekend",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "lower": lower,
        "upper": upper,
        "color": color,
        "detail": detail,
        "facet": facet,
        "y": y,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "band", {
        key: value for key, value in options.items() if value is not None or key in {"x", "lower", "upper"}
    })


def bullet(
    table: object,
    /,
    *,
    x: str,
    y: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    target: str | None = None,
    title: str | None = None,
) -> Chart[BulletSpec]:
    """Draw a value bar against a target, with optional shaded ranges, per category.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        target: Optional. Column name. The column that gives each target.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"full": 84, "goal": 75, "reservoir": "Northfork"},
            {"full": 64, "goal": 60, "reservoir": "Highmoor"},
            {"full": 58, "goal": 70, "reservoir": "Cedar Lake"},
        ]
        chart = rv.bullet(
            rows,
            x="reservoir",
            y="full",
            target="goal",
            title="Ashby and Stone Creek sit far below their seasonal targets",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "detail": detail,
        "facet": facet,
        "target": target,
        "title": title,
    }
    return Chart(table, "bullet", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def candlestick(
    table: object,
    /,
    *,
    x: str,
    open: str,
    high: str,
    low: str,
    close: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[CandlestickSpec]:
    """Draw open, high, low and close per period, drawn as a body with wicks.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        open: Required. Column name. The opening value.
        high: Required. Column name. The highest value.
        low: Required. Column name. The lowest value.
        close: Required. Column name. The closing value.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"close": 84.2, "day": "2025-10-06", "high": 84.6, "low": 82.8, "open": 83.4},
            {"close": 85.1, "day": "2025-10-07", "high": 85.5, "low": 83.3, "open": 83.9},
            {"close": 84.6, "day": "2025-10-08", "high": 86.3, "low": 83.7, "open": 85.4},
        ]
        chart = rv.candlestick(
            rows,
            x="day",
            open="open",
            high="high",
            low="low",
            close="close",
            title="Shares fell 12% on the profit warning and won back half within two weeks",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "open": open,
        "high": high,
        "low": low,
        "close": close,
        "detail": detail,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "candlestick", {
        key: value for key, value in options.items() if value is not None or key in {"x", "open", "high", "low", "close"}
    })


def icicle(
    table: object,
    /,
    *,
    label: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    parent: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[IcicleSpec]:
    """Draw a hierarchy as stacked bands by depth; widths are shares of the whole.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        label: Required. Column name. The column whose values label scatter points.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        parent: Optional. Column name. The column that names each row's parent tile in a treemap.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"part": "Images"},
            {"kb": 820, "kind": "Images", "part": "Hero photo"},
            {"kb": 640, "kind": "Images", "part": "Gallery"},
        ]
        chart = rv.icicle(
            rows,
            label="part",
            y="kb",
            parent="kind",
            title="Images weigh more than all the code on the page",
        )
        chart.spec()
    """
    options = {
        "label": label,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "parent": parent,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "icicle", {
        key: value for key, value in options.items() if value is not None or key in {"label", "y"}
    })


def map(
    table: object,
    /,
    *,
    region: str,
    y: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[MapSpec]:
    """Draw regions shaded by value.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        region: Required. Column name. The column naming each region.
        y: Required. Column name. The column that gives the values.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"country": "United States", "readers": 412},
            {"country": "India", "readers": 288},
            {"country": "Germany", "readers": 164},
        ]
        chart = rv.map(
            rows,
            region="country",
            y="readers",
            title="Subscribers on every inhabited continent, led by the United States and India",
        )
        chart.spec()
    """
    options = {
        "region": region,
        "y": y,
        "detail": detail,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "map", {
        key: value for key, value in options.items() if value is not None or key in {"region", "y"}
    })


def ohlc(
    table: object,
    /,
    *,
    x: str,
    open: str,
    high: str,
    low: str,
    close: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[OhlcSpec]:
    """Draw open, high, low and close per period, drawn as ticks on a vertical bar.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        open: Required. Column name. The opening value.
        high: Required. Column name. The highest value.
        low: Required. Column name. The lowest value.
        close: Required. Column name. The closing value.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"close": 211.6, "day": "2025-05-05", "high": 212.6, "low": 211.3, "open": 212},
            {"close": 211.5, "day": "2025-05-06", "high": 212.1, "low": 211.1, "open": 211.6},
            {"close": 211.4, "day": "2025-05-07", "high": 212, "low": 210.1, "open": 211.6},
        ]
        chart = rv.ohlc(
            rows,
            x="day",
            open="open",
            high="high",
            low="low",
            close="close",
            title="Wheat climbed through the dry spell and eased once the rain came",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "open": open,
        "high": high,
        "low": low,
        "close": close,
        "detail": detail,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "ohlc", {
        key: value for key, value in options.items() if value is not None or key in {"x", "open", "high", "low", "close"}
    })


def radar(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[RadarSpec]:
    """Draw spokes at equal angles with one polygon per group.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"camera": "Superzoom", "measure": "Zoom", "score": 9},
            {"camera": "Superzoom", "measure": "Low light", "score": 4},
            {"camera": "Superzoom", "measure": "Battery", "score": 7},
        ]
        chart = rv.radar(
            rows,
            x="measure",
            y="score",
            color="camera",
            title="The superzoom reaches furthest but gives up low light and pocket size",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "radar", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def sunburst(
    table: object,
    /,
    *,
    label: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    parent: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[SunburstSpec]:
    """Draw a hierarchy as rings by depth; angles are shares of the whole.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        label: Required. Column name. The column whose values label scatter points.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        parent: Optional. Column name. The column that names each row's parent tile in a treemap.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"hours": 8.2, "part": "Sleep"},
            {"part": "Work"},
            {"hours": 3.9, "of": "Work", "part": "Focused work"},
        ]
        chart = rv.sunburst(
            rows,
            label="part",
            y="hours",
            parent="of",
            title="Screens take more of the day than sport and friends together",
        )
        chart.spec()
    """
    options = {
        "label": label,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "parent": parent,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "sunburst", {
        key: value for key, value in options.items() if value is not None or key in {"label", "y"}
    })


def pareto(
    table: object,
    /,
    *,
    x: str,
    y: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[ParetoSpec]:
    """Draw bars sorted from the largest down with a running share of the total on a second axis.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"cause": "Password resets", "tickets": 410},
            {"cause": "Printers", "tickets": 260},
            {"cause": "VPN", "tickets": 190},
        ]
        chart = rv.pareto(
            rows,
            x="cause",
            y="tickets",
            title="Three causes explain four in five help-desk tickets",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "detail": detail,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "pareto", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def tree(
    table: object,
    /,
    *,
    label: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    parent: str | None = None,
    y: str | None = None,
    title: str | None = None,
) -> Chart[TreeSpec]:
    """Draw a hierarchy as nodes joined by elbow curves, with an optional value per node.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        label: Required. Column name. The column whose values label scatter points.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        parent: Optional. Column name. The column that names each row's parent tile in a treemap.
        y: Optional. Column name. The column that gives the values.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"part": "Orchestra"},
            {"part": "Strings", "section": "Orchestra"},
            {"part": "Violins", "players": 30, "section": "Strings"},
        ]
        chart = rv.tree(
            rows,
            label="part",
            parent="section",
            y="players",
            title="Strings fill four of the orchestra's ten sections",
        )
        chart.spec()
    """
    options = {
        "label": label,
        "detail": detail,
        "facet": facet,
        "parent": parent,
        "y": y,
        "title": title,
    }
    return Chart(table, "tree", {
        key: value for key, value in options.items() if value is not None or key in {"label"}
    })


def combo(
    table: object,
    /,
    *,
    x: str,
    y: str,
    line: str,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[ComboSpec]:
    """Draw bars for one measure with a line for another on a second axis.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        line: Required. Column name. The column drawn as a line on the second axis.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"litres": 140, "month": "Mar", "temp": 7},
            {"litres": 220, "month": "Apr", "temp": 12},
            {"litres": 350, "month": "May", "temp": 17},
        ]
        chart = rv.combo(
            rows,
            x="month",
            y="litres",
            line="temp",
            title="Ice-cream sales rise and fall with the temperature",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "line": line,
        "detail": detail,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "combo", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y", "line"}
    })


def rose(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[RoseSpec]:
    """Draw bars around a circle, one per category, with radius as the value.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"month": "Jan", "visitors": 18},
            {"month": "Feb", "visitors": 15},
            {"month": "Mar", "visitors": 7},
        ]
        chart = rv.rose(
            rows,
            x="month",
            y="visitors",
            title="The lake has two seasons, swimmers in July and skaters in January",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "rose", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def waffle(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[WaffleSpec]:
    """Draw a grid of squares in which each category fills a share of the whole.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"donors": 45, "type": "O"},
            {"donors": 40, "type": "A"},
            {"donors": 11, "type": "B"},
        ]
        chart = rv.waffle(
            rows,
            x="type",
            y="donors",
            title="Types O and A make up 85 of every 100 blood donors",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "waffle", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def gauge(
    table: object,
    /,
    *,
    y: str,
    facet: str | None = None,
    x: str | None = None,
    title: str | None = None,
) -> Chart[GaugeSpec]:
    """Draw one value on an arc, with optional bands that split the scale.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        y: Required. Column name. The column that gives the values.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        x: Optional. Column name. The column on the x axis or the categories.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"aqi": 132, "station": "City centre"},
        ]
        chart = rv.gauge(
            rows,
            y="aqi",
            x="station",
            title="Tuesday's air was unhealthy for sensitive groups",
        )
        chart.spec()
    """
    options = {
        "y": y,
        "facet": facet,
        "x": x,
        "title": title,
    }
    return Chart(table, "gauge", {
        key: value for key, value in options.items() if value is not None or key in {"y"}
    })


def calendar(
    table: object,
    /,
    *,
    x: str,
    y: str,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[CalendarSpec]:
    """Draw a square for each day in week columns, coloured by value, one strip per year.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"day": "2025-03-04", "km": 9},
            {"day": "2025-03-05", "km": 10},
            {"day": "2025-03-06", "km": 6},
        ]
        chart = rv.calendar(
            rows,
            x="day",
            y="km",
            title="The weekly long run grows for six weeks, then tapers before the race",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "calendar", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def streamgraph(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[StreamgraphSpec]:
    """Draw stacked areas around a moving centre line, one stream per group, thickness as the value.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"month": "2025-01", "range": "Ski", "sales": 92},
            {"month": "2025-02", "range": "Ski", "sales": 84},
            {"month": "2025-03", "range": "Ski", "sales": 51},
        ]
        chart = rv.streamgraph(
            rows,
            x="month",
            y="sales",
            color="range",
            title="Ski gear gives way to hiking and swimwear, then returns in autumn",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "streamgraph", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def ribbon(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[RibbonSpec]:
    """Draw stacked bars ranked by value in each category, with ribbons joining each group across categories.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"hours": 48, "sport": "Tennis", "year": "2021"},
            {"hours": 46, "sport": "Tennis", "year": "2022"},
            {"hours": 45, "sport": "Tennis", "year": "2023"},
        ]
        chart = rv.ribbon(
            rows,
            x="year",
            y="hours",
            color="sport",
            title="Padel climbed from last to first in four years while squash fell to last",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "ribbon", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def sankey(
    table: object,
    /,
    *,
    source: str,
    target: str,
    y: str,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[SankeySpec]:
    """Draw flows between named nodes as ribbons as wide as their values, in columns by longest path from a source.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        source: Required. Column name. The column with the node each link starts at.
        target: Required. Column name. The column with the node each link ends at.
        y: Required. Column name. The column that gives the values.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"from": "Harvested", "to": "Transport", "tonnes": 88},
            {"from": "Harvested", "to": "Field loss", "tonnes": 12},
            {"from": "Transport", "to": "Shops", "tonnes": 76},
        ]
        chart = rv.sankey(
            rows,
            source="from",
            target="to",
            y="tonnes",
            title="Barely half of what is harvested gets eaten",
        )
        chart.spec()
    """
    options = {
        "source": source,
        "target": target,
        "y": y,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "sankey", {
        key: value for key, value in options.items() if value is not None or key in {"source", "target", "y"}
    })


def alluvial(
    table: object,
    /,
    *,
    dimensions: Sequence[str],
    facet: str | None = None,
    y: str | None = None,
    title: str | None = None,
) -> Chart[AlluvialSpec]:
    """Draw rows as paths through several categorical fields, drawn as ribbons between the categories of neighbouring columns.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        dimensions: Required. Column names. The columns of categories, in order from left to right.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        y: Optional. Column name. The column that gives the values.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"Bin": "Sorted", "Fate": "Recycled", "Material": "Glass", "tonnes": 62},
            {"Bin": "Sorted", "Fate": "Landfill", "Material": "Glass", "tonnes": 4},
            {"Bin": "Mixed", "Fate": "Landfill", "Material": "Glass", "tonnes": 9},
        ]
        chart = rv.alluvial(
            rows,
            dimensions=["Material", "Bin", "Fate"],
            y="tonnes",
            title="Most plastic is burned, even from the sorted bin; glass and paper mostly come back",
        )
        chart.spec()
    """
    options = {
        "dimensions": dimensions,
        "facet": facet,
        "y": y,
        "title": title,
    }
    return Chart(table, "alluvial", {
        key: value for key, value in options.items() if value is not None or key in {"dimensions"}
    })


def chord(
    table: object,
    /,
    *,
    source: str,
    target: str,
    y: str,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[ChordSpec]:
    """Draw nodes as arcs around a circle sized by their flow, with ribbons between them as wide as the flow they carry.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        source: Required. Column name. The column with the node each link starts at.
        target: Required. Column name. The column with the node each link ends at.
        y: Required. Column name. The column that gives the values.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"from": "Main Island", "k": 42, "to": "Sandray"},
            {"from": "Main Island", "k": 35, "to": "Kelda"},
            {"from": "Main Island", "k": 12, "to": "Orsay"},
        ]
        chart = rv.chord(
            rows,
            source="from",
            target="to",
            y="k",
            title="Most ferry passengers travel between the three largest islands",
        )
        chart.spec()
    """
    options = {
        "source": source,
        "target": target,
        "y": y,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "chord", {
        key: value for key, value in options.items() if value is not None or key in {"source", "target", "y"}
    })


def network(
    table: object,
    /,
    *,
    source: str,
    target: str,
    facet: str | None = None,
    y: str | None = None,
    title: str | None = None,
) -> Chart[NetworkSpec]:
    """Draw nodes joined by lines in a fixed force layout, with node size by number of links and an optional value that widens each line.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        source: Required. Column name. The column with the node each link starts at.
        target: Required. Column name. The column with the node each link ends at.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        y: Optional. Column name. The column that gives the values.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"dish": "Soup", "ingredient": "Garlic"},
            {"dish": "Stew", "ingredient": "Garlic"},
            {"dish": "Curry", "ingredient": "Garlic"},
        ]
        chart = rv.network(
            rows,
            source="ingredient",
            target="dish",
            title="Garlic and olive oil hold the menu together",
        )
        chart.spec()
    """
    options = {
        "source": source,
        "target": target,
        "facet": facet,
        "y": y,
        "title": title,
    }
    return Chart(table, "network", {
        key: value for key, value in options.items() if value is not None or key in {"source", "target"}
    })


def lollipop(
    table: object,
    /,
    *,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    x: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[LollipopSpec]:
    """Draw a stem from zero with a dot at the value, per category.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        x: Optional. Column name. The column on the x axis or the categories.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"change": 38, "species": "Blackcap"},
            {"change": 27, "species": "Goldfinch"},
            {"change": 19, "species": "Wood pigeon"},
        ]
        chart = rv.lollipop(
            rows,
            y="change",
            x="species",
            title="Swifts fell furthest while blackcaps boomed",
        )
        chart.spec()
    """
    options = {
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "x": x,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "lollipop", {
        key: value for key, value in options.items() if value is not None or key in {"y"}
    })


def violin(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[ViolinSpec]:
    """Draw the distribution of a numeric field per category as a mirrored density shape with quartiles and median.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"class": "Class A", "score": 52},
            {"class": "Class A", "score": 55},
            {"class": "Class A", "score": 58},
        ]
        chart = rv.violin(
            rows,
            x="class",
            y="score",
            title="Both classes average 68, but class B is split in two",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "violin", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def dotplot(
    table: object,
    /,
    *,
    x: str,
    color: str | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[DotplotSpec]:
    """Draw counts of one numeric field in equal-width intervals, one stacked dot for every observation.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        color: Optional. Column name. The column whose distinct values become series.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"grinder": "New", "seconds": 27.5},
            {"grinder": "New", "seconds": 27.5},
            {"grinder": "New", "seconds": 28},
        ]
        chart = rv.dotplot(
            rows,
            x="seconds",
            color="grinder",
            title="The new grinder pulls every shot within a second of 28; the old one wanders",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "color": color,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "dotplot", {
        key: value for key, value in options.items() if value is not None or key in {"x"}
    })


def bin2d(
    table: object,
    /,
    *,
    x: str,
    y: str,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[Bin2dSpec]:
    """Draw counts of observations in a grid of rectangles over two numeric fields, coloured by count.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"area": 31, "price": 35},
            {"area": 34, "price": 38},
            {"area": 43, "price": 41},
        ]
        chart = rv.bin2d(
            rows,
            x="area",
            y="price",
            title="Most flats for sale are small and cheap; family flats form a second cluster",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "bin2d", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def hexbin(
    table: object,
    /,
    *,
    x: str,
    y: str,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[HexbinSpec]:
    """Draw counts of observations in a tiling of hexagons over two numeric fields, coloured by count.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"distance": 23.7, "fare": 16.8},
            {"distance": 6, "fare": 7.1},
            {"distance": 38, "fare": 46.7},
        ]
        chart = rv.hexbin(
            rows,
            x="distance",
            y="fare",
            title="Longer rides cost more",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "hexbin", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })


def density(
    table: object,
    /,
    *,
    x: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[DensitySpec]:
    """Draw a smooth estimate of how values are spread, one filled curve per group.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"grams": 1050, "sex": "Female"},
            {"grams": 1120, "sex": "Female"},
            {"grams": 1120, "sex": "Female"},
        ]
        chart = rv.density(
            rows,
            x="grams",
            color="sex",
            title="Female hawks are heavier than males, with little overlap",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "density", {
        key: value for key, value in options.items() if value is not None or key in {"x"}
    })


def ecdf(
    table: object,
    /,
    *,
    x: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[EcdfSpec]:
    """Draw a step line of the share of values at or below each value, per group.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"minutes": 3, "rider": "Member"},
            {"minutes": 4, "rider": "Member"},
            {"minutes": 5, "rider": "Member"},
        ]
        chart = rv.ecdf(
            rows,
            x="minutes",
            color="rider",
            title="Four in five member trips end within 15 minutes; most visitor trips run longer",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "ecdf", {
        key: value for key, value in options.items() if value is not None or key in {"x"}
    })


def qq(
    table: object,
    /,
    *,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[QqSpec]:
    """Draw sample values against normal quantiles, with a quartile reference line.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"grams": 157},
            {"grams": 166},
            {"grams": 171},
        ]
        chart = rv.qq(
            rows,
            y="grams",
            title="Apple weights follow a normal curve, apart from three giants",
        )
        chart.spec()
    """
    options = {
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "qq", {
        key: value for key, value in options.items() if value is not None or key in {"y"}
    })


def strip(
    table: object,
    /,
    *,
    y: str,
    color: str | None = None,
    detail: Sequence[str] | None = None,
    facet: str | None = None,
    x: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[StripSpec]:
    """Draw every observation as a point, spread sideways so none hide, per category.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        detail: Optional. Column names. Extra columns shown in readouts, Table views and downloads.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        x: Optional. Column name. The column on the x axis or the categories.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"kg": 4.7, "variety": "Roma"},
            {"kg": 3.9, "variety": "Roma"},
            {"kg": 4.2, "variety": "Roma"},
        ]
        chart = rv.strip(
            rows,
            y="kg",
            x="variety",
            title="Roma plants yield alike; Brandywine is a gamble",
        )
        chart.spec()
    """
    options = {
        "y": y,
        "color": color,
        "detail": detail,
        "facet": facet,
        "x": x,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "strip", {
        key: value for key, value in options.items() if value is not None or key in {"y"}
    })


def splom(
    table: object,
    /,
    *,
    dimensions: Sequence[str],
    color: str | None = None,
    facet: str | None = None,
    label: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[SplomSpec]:
    """Draw every pair of several numeric fields as a small scatterplot in a grid, with the field names on the diagonal.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        dimensions: Required. Column names.
        color: Optional. Column name. The column whose distinct values become series.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        label: Optional. Column name. The column whose values label scatter points.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"Diameter": 8.3, "Height": 70, "Volume": 10.3},
            {"Diameter": 8.6, "Height": 65, "Volume": 10.3},
            {"Diameter": 8.8, "Height": 63, "Volume": 10.2},
        ]
        chart = rv.splom(
            rows,
            dimensions=["Diameter", "Height", "Volume"],
            title="Thicker cherry trees hold far more timber; height tells much less",
        )
        chart.spec()
    """
    options = {
        "dimensions": dimensions,
        "color": color,
        "facet": facet,
        "label": label,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "splom", {
        key: value for key, value in options.items() if value is not None or key in {"dimensions"}
    })


def parallel(
    table: object,
    /,
    *,
    dimensions: Sequence[str],
    color: str | None = None,
    facet: str | None = None,
    label: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[ParallelSpec]:
    """Draw a vertical axis for each of several numeric fields, scaled to its own range, with one line per row across them.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        dimensions: Required. Column names.
        color: Optional. Column name. The column whose distinct values become series.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        label: Optional. Column name. The column whose values label scatter points.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"accel": 12.5, "class": "Small", "model": "Mini", "mpg": 38, "power": 85, "weight": 1050},
            {"accel": 13.8, "class": "Small", "model": "Zip", "mpg": 42, "power": 75, "weight": 980},
            {"accel": 11.9, "class": "Small", "model": "Kei", "mpg": 35, "power": 95, "weight": 1120},
        ]
        chart = rv.parallel(
            rows,
            dimensions=["mpg", "power", "weight", "accel"],
            color="class",
            label="model",
            title="Sports cars trade mileage for power and speed",
        )
        chart.spec()
    """
    options = {
        "dimensions": dimensions,
        "color": color,
        "facet": facet,
        "label": label,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "parallel", {
        key: value for key, value in options.items() if value is not None or key in {"dimensions"}
    })


def gantt(
    table: object,
    /,
    *,
    label: str,
    start: str,
    end: str,
    color: str | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[GanttSpec]:
    """Draw one bar per task from its start to its end on a time axis, tasks in source order.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        label: Required. Column name. The column whose values label scatter points.
        start: Required. Column name. The column holding each task's start, as a date or a number.
        end: Required. Column name. The column holding each task's end, as a date or a number of the same kind as the start.
        color: Optional. Column name. The column whose distinct values become series.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"end": "2025-02-28", "phase": "Vines", "start": "2025-01-08", "task": "Winter pruning"},
            {"end": "2025-05-30", "phase": "Vines", "start": "2025-04-14", "task": "Tying the shoots"},
            {"end": "2025-07-18", "phase": "Vines", "start": "2025-06-09", "task": "Leaf thinning"},
        ]
        chart = rv.gantt(
            rows,
            label="task",
            start="start",
            end="end",
            color="phase",
            title="Harvest, pressing and fermentation all crowd into September",
        )
        chart.spec()
    """
    options = {
        "label": label,
        "start": start,
        "end": end,
        "color": color,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "gantt", {
        key: value for key, value in options.items() if value is not None or key in {"label", "start", "end"}
    })


def contour(
    table: object,
    /,
    *,
    x: str,
    y: str,
    z: str,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[ContourSpec]:
    """Draw iso-lines of a value over the plane at round levels, coloured along the style's ramp, with a key.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        z: Required. Column name. The numeric column drawn as iso-lines or as the third coordinate.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"east": 0, "height": 13.7, "north": 0},
            {"east": 1, "height": 16.8, "north": 0},
            {"east": 2, "height": 21.6, "north": 0},
        ]
        chart = rv.contour(
            rows,
            x="east",
            y="north",
            z="height",
            title="Two hills rise above the valley floor",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "z": z,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "contour", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y", "z"}
    })


def packed_bubble(
    table: object,
    /,
    *,
    label: str,
    y: str,
    color: str | None = None,
    facet: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[PackedBubbleSpec]:
    """Draw circles packed together, each as large in area as its value, coloured by group.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        label: Required. Column name. The column whose values label scatter points.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"product": "Coffee", "sector": "Farming", "usd": 480},
            {"product": "Flowers", "sector": "Farming", "usd": 310},
            {"product": "Tea", "sector": "Farming", "usd": 190},
        ]
        chart = rv.packed_bubble(
            rows,
            label="product",
            y="usd",
            color="sector",
            title="Coffee and tourism each earn more than all industry together",
        )
        chart.spec()
    """
    options = {
        "label": label,
        "y": y,
        "color": color,
        "facet": facet,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "packed-bubble", {
        key: value for key, value in options.items() if value is not None or key in {"label", "y"}
    })


def wordcloud(
    table: object,
    /,
    *,
    label: str,
    y: str,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[WordcloudSpec]:
    """Draw words sized by their values, packed together without overlap.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        label: Required. Column name. The column whose values label scatter points.
        y: Required. Column name. The column that gives the values.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"reviews": 412, "word": "quiet"},
            {"reviews": 388, "word": "breakfast"},
            {"reviews": 301, "word": "view"},
        ]
        chart = rv.wordcloud(
            rows,
            label="word",
            y="reviews",
            title="The quiet and the breakfast come up most in the guesthouse's reviews",
        )
        chart.spec()
    """
    options = {
        "label": label,
        "y": y,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "wordcloud", {
        key: value for key, value in options.items() if value is not None or key in {"label", "y"}
    })


def venn(
    table: object,
    /,
    *,
    sets: str,
    y: str,
    facet: str | None = None,
    title: str | None = None,
) -> Chart[VennSpec]:
    """Draw two or three overlapping circles whose areas are the sets' sizes and whose overlaps are drawn at their own sizes.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        sets: Required. Column name. The column naming the sets of each row, joined by `&` or a comma, such as `A&B`.
        y: Required. Column name. The column that gives the values.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"format": "Print", "members": 900},
            {"format": "E-book", "members": 500},
            {"format": "Audio", "members": 420},
        ]
        chart = rv.venn(
            rows,
            sets="format",
            y="members",
            title="Print and e-book borrowers are nearly separate crowds; audiobook listeners overlap both",
        )
        chart.spec()
    """
    options = {
        "sets": sets,
        "y": y,
        "facet": facet,
        "title": title,
    }
    return Chart(table, "venn", {
        key: value for key, value in options.items() if value is not None or key in {"sets", "y"}
    })


def vector(
    table: object,
    /,
    *,
    x: str,
    y: str,
    angle: str,
    facet: str | None = None,
    size: str | None = None,
    title: str | None = None,
) -> Chart[VectorSpec]:
    """Draw an arrow at each position pointing in the direction of its angle, optionally as long and as coloured as its value.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        angle: Required. Column name. The column holding each arrow's direction in degrees, counter-clockwise from east.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        size: Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"direction": 322, "east": 0, "north": 0, "speed": 15},
            {"direction": 333, "east": 50, "north": 0, "speed": 18},
            {"direction": 351, "east": 100, "north": 0, "speed": 19},
        ]
        chart = rv.vector(
            rows,
            x="east",
            y="north",
            angle="direction",
            size="speed",
            title="The wind circles the low and blows hardest on its eastern side",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "angle": angle,
        "facet": facet,
        "size": size,
        "title": title,
    }
    return Chart(table, "vector", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y", "angle"}
    })


def flow(
    table: object,
    /,
    *,
    label: str,
    facet: str | None = None,
    lane: str | None = None,
    source: str | None = None,
    target: str | None = None,
    y: str | None = None,
    title: str | None = None,
) -> Chart[FlowSpec]:
    """Draw cards in ranks along the flow, written as `nodes` and `edges` or drawn from data, joined by right-angled lines that never cross a card.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        label: Required. Column name. The column whose values label scatter points.
        facet: Optional. Column name. The column whose distinct values split the chart into panels.
        lane: Optional. Column name. The column naming the lane, drawn as a band, that each step sits in.
        source: Optional. Column name. The column with the node each link starts at.
        target: Optional. Column name. The column with the node each link ends at.
        y: Optional. Column name. The column that gives the values.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"title": "Nightly run starts"},
            {"title": "New files since the last run?"},
            {"title": "Wait and look again"},
        ]
        chart = rv.flow(
            rows,
            label="title",
            title="Nothing is written until every check passes",
        )
        chart.spec()
    """
    options = {
        "label": label,
        "facet": facet,
        "lane": lane,
        "source": source,
        "target": target,
        "y": y,
        "title": title,
    }
    return Chart(table, "flow", {
        key: value for key, value in options.items() if value is not None or key in {"label"}
    })


def pivot(
    table: object,
    /,
    *,
    rows: str,
    columns: str,
    values: str,
    title: str | None = None,
) -> Chart[PivotSpec]:
    """Draw a matrix of sums with row, column and grand totals, as in a spreadsheet pivot table.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        rows: Required. Column name. The column whose values head the rows of the matrix.
        columns: Required. Column name. The column whose values head the columns of the matrix.
        values: Required. Column name. The numeric column summed into each cell.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"Bake": "Baguette", "Day": "Mon", "sold": 42},
            {"Bake": "Baguette", "Day": "Wed", "sold": 45},
            {"Bake": "Baguette", "Day": "Fri", "sold": 61},
        ]
        chart = rv.pivot(
            rows,
            rows="Bake",
            columns="Day",
            values="sold",
            title="Everything sells best on Saturday except rye, which peaks on Wednesday",
        )
        chart.spec()
    """
    options = {
        "rows": rows,
        "columns": columns,
        "values": values,
        "title": title,
    }
    return Chart(table, "pivot", {
        key: value for key, value in options.items() if value is not None or key in {"rows", "columns", "values"}
    })


def surface(
    table: object,
    /,
    *,
    x: str,
    y: str,
    z: str,
    title: str | None = None,
) -> Chart[SurfaceSpec]:
    """Draw a mesh of z over the x-y plane seen from a set angle, coloured by z.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        z: Required. Column name. The numeric column drawn as iso-lines or as the third coordinate.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.

    Example:
        import richview_charts as rv
        rows = [
            {"nitrogen": 0, "water": 100, "yield": 2.2},
            {"nitrogen": 20, "water": 100, "yield": 2.5},
            {"nitrogen": 40, "water": 100, "yield": 2.8},
        ]
        chart = rv.surface(
            rows,
            x="water",
            y="nitrogen",
            z="yield",
            title="Yield peaks at moderate water and 80 kg of nitrogen",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "z": z,
        "title": title,
    }
    return Chart(table, "surface", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y", "z"}
    })


def scatter3d(
    table: object,
    /,
    *,
    x: str,
    y: str,
    z: str,
    color: str | None = None,
    label: str | None = None,
    size: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[Scatter3dSpec]:
    """Draw points in a box seen from a set angle, nearer dots larger, coloured by group and sized by a value.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        z: Required. Column name.
        color: Optional. Column name. The column whose distinct values become series.
        label: Optional. Column name. The column whose values label scatter points.
        size: Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"bill_depth": 18.8, "bill_length": 38.3, "flipper": 189, "species": "Adelie"},
            {"bill_depth": 18.1, "bill_length": 36.9, "flipper": 196, "species": "Adelie"},
            {"bill_depth": 18.5, "bill_length": 40.9, "flipper": 192, "species": "Adelie"},
        ]
        chart = rv.scatter3d(
            rows,
            x="bill_length",
            y="bill_depth",
            z="flipper",
            color="species",
            title="Gentoo penguins stand apart in bill depth and flipper length",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "z": z,
        "color": color,
        "label": label,
        "size": size,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "scatter3d", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y", "z"}
    })


def bar3d(
    table: object,
    /,
    *,
    x: str,
    y: str,
    color: str | None = None,
    title: str | None = None,
    highlight: HighlightValue | Sequence[HighlightValue] | None = None,
) -> Chart[Bar3dSpec]:
    """Draw bars as boxes on a grid of two categories, seen from a set angle, with the height as the value.

    Args:
        table: A list of rows, or a pandas, Polars or PyArrow table.
        x: Required. Column name. The column on the x axis or the categories.
        y: Required. Column name. The column that gives the values.
        color: Optional. Column name. The column whose distinct values become series.
        title: The title that states the claim; it is the caption heading and the chart's accessible name.
        highlight: One or more values from the color column to emphasize.

    Example:
        import richview_charts as rv
        rows = [
            {"rain": 310, "season": "Winter", "station": "Coast"},
            {"rain": 170, "season": "Spring", "station": "Coast"},
            {"rain": 60, "season": "Summer", "station": "Coast"},
        ]
        chart = rv.bar3d(
            rows,
            x="station",
            y="rain",
            color="season",
            title="The coast gets its rain in winter, the mountains in summer",
        )
        chart.spec()
    """
    options = {
        "x": x,
        "y": y,
        "color": color,
        "title": title,
        "highlight": highlight,
    }
    return Chart(table, "bar3d", {
        key: value for key, value in options.items() if value is not None or key in {"x", "y"}
    })
