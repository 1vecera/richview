# Generated from the chart schema, registry reference and docs fixtures.
from typing import Literal, NotRequired, TypeAlias, TypedDict

ChartFieldsAnnotationsItem = TypedDict(
    "ChartFieldsAnnotationsItem",
    {
        "at": NotRequired[dict[str, object]],
        "from": NotRequired[dict[str, object]],
        "kind": Literal["point", "range", "line", "band", "text"],
        "rotate": NotRequired[float],
        "text": NotRequired[str],
        "to": NotRequired[dict[str, object]],
    },
)

class ChartFieldsAxesColor(TypedDict):
    digits: NotRequired[int]
    format: NotRequired[Literal["number", "number_compact", "percent", "year"]]
    label: NotRequired[str]
    unit: NotRequired[str]


class ChartFieldsAxesX(TypedDict):
    digits: NotRequired[int]
    format: NotRequired[Literal["number", "number_compact", "percent", "year"]]
    label: NotRequired[str]
    locale: NotRequired[Literal["en-US", "en-GB", "cs-CZ", "de-DE", "ja-JP"]]
    unit: NotRequired[str]


class ChartFieldsAxesY(TypedDict):
    digits: NotRequired[int]
    format: NotRequired[Literal["number", "number_compact", "percent", "year"]]
    label: NotRequired[str]
    max: NotRequired[float]
    min: NotRequired[float]
    unit: NotRequired[str]


class ChartFieldsAxesY2(TypedDict):
    digits: NotRequired[int]
    format: NotRequired[Literal["number", "number_compact", "percent", "year"]]
    label: NotRequired[str]
    max: NotRequired[float]
    min: NotRequired[float]
    unit: NotRequired[str]


class ChartFieldsAxes(TypedDict):
    color: NotRequired[ChartFieldsAxesColor]
    x: NotRequired[ChartFieldsAxesX]
    y: NotRequired[ChartFieldsAxesY]
    y2: NotRequired[ChartFieldsAxesY2]


class ChartFieldsBinning(TypedDict):
    count: NotRequired[int]
    edges: NotRequired[list[float]]
    extent: NotRequired[list[float]]
    measure: NotRequired[Literal["count", "proportion", "density"]]


ChartFieldsControlsItem = TypedDict(
    "ChartFieldsControlsItem",
    {
        "all": NotRequired[str],
        "as": NotRequired[Literal["buttons", "dropdown"]],
        "field": NotRequired[str],
        "id": NotRequired[str],
        "initial": NotRequired[str | float | bool],
        "kind": Literal["playback", "filter", "metric", "variant"],
        "label": NotRequired[str],
        "loop": NotRequired[bool],
        "options": NotRequired[object],
        "speed": NotRequired[float],
    },
)

class ChartFieldsDataCache(TypedDict):
    key: str
    ttl: NotRequired[str]


class ChartFieldsDataMetricflowCache(TypedDict):
    freshness: NotRequired[str]
    key: NotRequired[str]
    refresh: NotRequired[bool]
    ttl: NotRequired[str]


class ChartFieldsDataMetricflow(TypedDict):
    cache: NotRequired[ChartFieldsDataMetricflowCache]
    connector: str
    group_by: NotRequired[list[str]]
    limit: NotRequired[int]
    metrics: list[str]
    order_by: NotRequired[list[str]]
    where: NotRequired[list[str]]


class ChartFieldsDataSqlCache(TypedDict):
    freshness: NotRequired[str]
    key: NotRequired[str]
    refresh: NotRequired[bool]
    ttl: NotRequired[str]


class ChartFieldsDataSql(TypedDict):
    cache: NotRequired[ChartFieldsDataSqlCache]
    connector: str
    inline: NotRequired[str]
    params: NotRequired[dict[str, object]]
    query: NotRequired[str]


class ChartFieldsData(TypedDict):
    cache: NotRequired[ChartFieldsDataCache]
    csv: NotRequired[str]
    inline: NotRequired[list[dict[str, object]]]
    json: NotRequired[str]
    metricflow: NotRequired[ChartFieldsDataMetricflow]
    parquet: NotRequired[str]
    sql: NotRequired[ChartFieldsDataSql]
    url: NotRequired[str]


class ChartFieldsGroupsItem(TypedDict):
    label: str
    nodes: list[str]
    tone: NotRequired[Literal["alert", "muted"]]


class ChartFieldsHighlight(TypedDict):
    by: str
    include: list[str | float | bool]
    mute: NotRequired[bool]
    priority: NotRequired[list[str | float | bool]]


class ChartFieldsNodesItem(TypedDict):
    id: NotRequired[str]
    kind: NotRequired[Literal["step", "decision", "start", "end", "store", "object"]]
    lines: NotRequired[str | list[str]]
    title: str
    tone: NotRequired[Literal["alert", "muted"]]


class ChartFieldsStyle(TypedDict):
    azimuth: NotRequired[float]
    bands: NotRequired[list[dict[str, object]]]
    bandwidth: NotRequired[float]
    cells: NotRequired[float]
    curvature: NotRequired[float]
    curve: NotRequired[Literal["linear", "monotone", "step", "step_before", "step_after"]]
    elevation: NotRequired[float]
    facet_scale: NotRequired[Literal["shared", "free"]]
    gaps: NotRequired[Literal["break", "bridge"]]
    inner: NotRequired[float]
    max: NotRequired[float]
    min: NotRequired[float]
    orientation: NotRequired[Literal["auto", "vertical", "horizontal"]]
    palette: NotRequired[Literal["air", "brutalist", "hand-drawn", "scientific", "sleek"]]
    points: NotRequired[Literal["all", "m4", "band"]]
    ranges: NotRequired[list[float]]
    ratio: NotRequired[float | str]
    shade: NotRequired[bool]


class ChartFieldsThemeOption2Colors(TypedDict):
    background: NotRequired[str]
    brand: NotRequired[str]
    secondary: NotRequired[str]


ChartFieldsThemeOption2 = TypedDict(
    "ChartFieldsThemeOption2",
    {
        "colors": NotRequired[ChartFieldsThemeOption2Colors],
        "corners": NotRequired[Literal["xsmall", "small", "medium", "large", "xlarge"]],
        "gridlines": NotRequired[Literal["xsmall", "small", "medium", "large", "xlarge"]],
        "lines": NotRequired[Literal["xsmall", "small", "medium", "large", "xlarge"]],
        "motion": NotRequired[Literal["xsmall", "small", "medium", "large", "xlarge"]],
        "preset": NotRequired[Literal["sleek", "air", "scientific", "brutalist", "hand-drawn", "midnight", "ledger", "meadow", "signal", "chalk"]],
        "text-size": NotRequired[Literal["xsmall", "small", "medium", "large", "xlarge"]],
        "tint": NotRequired[Literal["xsmall", "small", "medium", "large", "xlarge"]],
    },
)

class ChartFields(TypedDict):
    annotations: NotRequired[list[ChartFieldsAnnotationsItem]]
    auto_annotations: NotRequired[bool]
    axes: NotRequired[ChartFieldsAxes]
    binning: NotRequired[ChartFieldsBinning]
    controls: NotRequired[list[ChartFieldsControlsItem]]
    data: NotRequired[ChartFieldsData]
    digits: NotRequired[int]
    direction: NotRequired[Literal["down", "right"]]
    edges: NotRequired[list[str | dict[str, object]]]
    groups: NotRequired[list[ChartFieldsGroupsItem]]
    highlight: NotRequired[ChartFieldsHighlight]
    nodes: NotRequired[list[ChartFieldsNodesItem]]
    readout_digits: NotRequired[int]
    stack: NotRequired[bool]
    style: NotRequired[ChartFieldsStyle]
    subtitle: NotRequired[str]
    theme: NotRequired[Literal["sleek", "air", "scientific", "brutalist", "hand-drawn", "midnight", "ledger", "meadow", "signal", "chalk"] | ChartFieldsThemeOption2]
    title: NotRequired[str]
    v: NotRequired[Literal[1]]
    wide: NotRequired[bool]


class XAxis(TypedDict):
    digits: NotRequired[int]
    format: NotRequired[Literal["number", "number_compact", "percent", "year"]]
    label: NotRequired[str]
    locale: NotRequired[Literal["en-US", "en-GB", "cs-CZ", "de-DE", "ja-JP"]]
    unit: NotRequired[str]


class YAxis(TypedDict):
    digits: NotRequired[int]
    format: NotRequired[Literal["number", "number_compact", "percent", "year"]]
    label: NotRequired[str]
    max: NotRequired[float]
    min: NotRequired[float]
    unit: NotRequired[str]


Preset: TypeAlias = Literal["sleek", "air", "scientific", "brutalist", "hand-drawn", "midnight", "ledger", "meadow", "signal", "chalk"]
ThemeStep: TypeAlias = Literal["xsmall", "small", "medium", "large", "xlarge"]
_SEQUENCE_CHANNELS = frozenset({"detail", "dimensions"})

class ThemeSettings(TypedDict):
    corners: NotRequired[ThemeStep]
    gridlines: NotRequired[ThemeStep]
    lines: NotRequired[ThemeStep]
    motion: NotRequired[ThemeStep]
    text_size: NotRequired[ThemeStep]
    tint: NotRequired[ThemeStep]
    background: NotRequired[str]
    brand: NotRequired[str]
    secondary: NotRequired[str]


class LineEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class LineSpec(ChartFields):
    type: Literal["line"]
    encoding: LineEncoding


class BarEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class BarSpec(ChartFields):
    type: Literal["bar"]
    encoding: BarEncoding


class ScatterEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    label: NotRequired[str]
    size: NotRequired[str]
    x: str
    y: str


class ScatterSpec(ChartFields):
    type: Literal["scatter"]
    encoding: ScatterEncoding


class AreaEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class AreaSpec(ChartFields):
    type: Literal["area"]
    encoding: AreaEncoding


class PieEncoding(TypedDict):
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class PieSpec(ChartFields):
    type: Literal["pie"]
    encoding: PieEncoding


class HeatmapEncoding(TypedDict):
    color: str
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class HeatmapSpec(ChartFields):
    type: Literal["heatmap"]
    encoding: HeatmapEncoding


class HistogramEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str


class HistogramSpec(ChartFields):
    type: Literal["histogram"]
    encoding: HistogramEncoding


class BoxplotEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: NotRequired[str]
    y: str


class BoxplotSpec(ChartFields):
    type: Literal["boxplot"]
    encoding: BoxplotEncoding


class IntervalEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    lower: str
    upper: str
    x: str
    y: NotRequired[str]


class IntervalSpec(ChartFields):
    type: Literal["interval"]
    encoding: IntervalEncoding


class WaterfallEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    measure: NotRequired[str]
    x: str
    y: str


class WaterfallSpec(ChartFields):
    type: Literal["waterfall"]
    encoding: WaterfallEncoding


class TreemapEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    label: str
    parent: NotRequired[str]
    y: str


class TreemapSpec(ChartFields):
    type: Literal["treemap"]
    encoding: TreemapEncoding


class FunnelEncoding(TypedDict):
    detail: NotRequired[list[str]]
    x: str
    y: str


class FunnelSpec(ChartFields):
    type: Literal["funnel"]
    encoding: FunnelEncoding


class DumbbellEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    lower: str
    upper: str
    x: str


class DumbbellSpec(ChartFields):
    type: Literal["dumbbell"]
    encoding: DumbbellEncoding


class BandEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    lower: str
    upper: str
    x: str
    y: NotRequired[str]


class BandSpec(ChartFields):
    type: Literal["band"]
    encoding: BandEncoding


class BulletEncoding(TypedDict):
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    target: NotRequired[str]
    x: str
    y: str


class BulletSpec(ChartFields):
    type: Literal["bullet"]
    encoding: BulletEncoding


class CandlestickEncoding(TypedDict):
    close: str
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    high: str
    low: str
    open: str
    x: str


class CandlestickSpec(ChartFields):
    type: Literal["candlestick"]
    encoding: CandlestickEncoding


class IcicleEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    label: str
    parent: NotRequired[str]
    y: str


class IcicleSpec(ChartFields):
    type: Literal["icicle"]
    encoding: IcicleEncoding


class MapEncoding(TypedDict):
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    region: str
    y: str


class MapSpec(ChartFields):
    type: Literal["map"]
    encoding: MapEncoding


class OhlcEncoding(TypedDict):
    close: str
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    high: str
    low: str
    open: str
    x: str


class OhlcSpec(ChartFields):
    type: Literal["ohlc"]
    encoding: OhlcEncoding


class RadarEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class RadarSpec(ChartFields):
    type: Literal["radar"]
    encoding: RadarEncoding


class SunburstEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    label: str
    parent: NotRequired[str]
    y: str


class SunburstSpec(ChartFields):
    type: Literal["sunburst"]
    encoding: SunburstEncoding


class ParetoEncoding(TypedDict):
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class ParetoSpec(ChartFields):
    type: Literal["pareto"]
    encoding: ParetoEncoding


class TreeEncoding(TypedDict):
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    label: str
    parent: NotRequired[str]
    y: NotRequired[str]


class TreeSpec(ChartFields):
    type: Literal["tree"]
    encoding: TreeEncoding


class ComboEncoding(TypedDict):
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    line: str
    x: str
    y: str


class ComboSpec(ChartFields):
    type: Literal["combo"]
    encoding: ComboEncoding


class RoseEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class RoseSpec(ChartFields):
    type: Literal["rose"]
    encoding: RoseEncoding


class WaffleEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str
    y: str


class WaffleSpec(ChartFields):
    type: Literal["waffle"]
    encoding: WaffleEncoding


class GaugeEncoding(TypedDict):
    facet: NotRequired[str]
    x: NotRequired[str]
    y: str


class GaugeSpec(ChartFields):
    type: Literal["gauge"]
    encoding: GaugeEncoding


class CalendarEncoding(TypedDict):
    facet: NotRequired[str]
    x: str
    y: str


class CalendarSpec(ChartFields):
    type: Literal["calendar"]
    encoding: CalendarEncoding


class StreamgraphEncoding(TypedDict):
    color: NotRequired[str]
    facet: NotRequired[str]
    x: str
    y: str


class StreamgraphSpec(ChartFields):
    type: Literal["streamgraph"]
    encoding: StreamgraphEncoding


class RibbonEncoding(TypedDict):
    color: NotRequired[str]
    facet: NotRequired[str]
    x: str
    y: str


class RibbonSpec(ChartFields):
    type: Literal["ribbon"]
    encoding: RibbonEncoding


class SankeyEncoding(TypedDict):
    facet: NotRequired[str]
    source: str
    target: str
    y: str


class SankeySpec(ChartFields):
    type: Literal["sankey"]
    encoding: SankeyEncoding


class AlluvialEncoding(TypedDict):
    dimensions: list[str]
    facet: NotRequired[str]
    y: NotRequired[str]


class AlluvialSpec(ChartFields):
    type: Literal["alluvial"]
    encoding: AlluvialEncoding


class ChordEncoding(TypedDict):
    facet: NotRequired[str]
    source: str
    target: str
    y: str


class ChordSpec(ChartFields):
    type: Literal["chord"]
    encoding: ChordEncoding


class NetworkEncoding(TypedDict):
    facet: NotRequired[str]
    source: str
    target: str
    y: NotRequired[str]


class NetworkSpec(ChartFields):
    type: Literal["network"]
    encoding: NetworkEncoding


class LollipopEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: NotRequired[str]
    y: str


class LollipopSpec(ChartFields):
    type: Literal["lollipop"]
    encoding: LollipopEncoding


class ViolinEncoding(TypedDict):
    color: NotRequired[str]
    facet: NotRequired[str]
    x: str
    y: str


class ViolinSpec(ChartFields):
    type: Literal["violin"]
    encoding: ViolinEncoding


class DotplotEncoding(TypedDict):
    color: NotRequired[str]
    facet: NotRequired[str]
    x: str


class DotplotSpec(ChartFields):
    type: Literal["dotplot"]
    encoding: DotplotEncoding


class Bin2dEncoding(TypedDict):
    facet: NotRequired[str]
    x: str
    y: str


class Bin2dSpec(ChartFields):
    type: Literal["bin2d"]
    encoding: Bin2dEncoding


class HexbinEncoding(TypedDict):
    facet: NotRequired[str]
    x: str
    y: str


class HexbinSpec(ChartFields):
    type: Literal["hexbin"]
    encoding: HexbinEncoding


class DensityEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str


class DensitySpec(ChartFields):
    type: Literal["density"]
    encoding: DensityEncoding


class EcdfEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: str


class EcdfSpec(ChartFields):
    type: Literal["ecdf"]
    encoding: EcdfEncoding


class QqEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    y: str


class QqSpec(ChartFields):
    type: Literal["qq"]
    encoding: QqEncoding


class StripEncoding(TypedDict):
    color: NotRequired[str]
    detail: NotRequired[list[str]]
    facet: NotRequired[str]
    x: NotRequired[str]
    y: str


class StripSpec(ChartFields):
    type: Literal["strip"]
    encoding: StripEncoding


class SplomEncoding(TypedDict):
    color: NotRequired[str]
    dimensions: list[str]
    facet: NotRequired[str]
    label: NotRequired[str]


class SplomSpec(ChartFields):
    type: Literal["splom"]
    encoding: SplomEncoding


class ParallelEncoding(TypedDict):
    color: NotRequired[str]
    dimensions: list[str]
    facet: NotRequired[str]
    label: NotRequired[str]


class ParallelSpec(ChartFields):
    type: Literal["parallel"]
    encoding: ParallelEncoding


class GanttEncoding(TypedDict):
    color: NotRequired[str]
    end: str
    facet: NotRequired[str]
    label: str
    start: str


class GanttSpec(ChartFields):
    type: Literal["gantt"]
    encoding: GanttEncoding


class ContourEncoding(TypedDict):
    facet: NotRequired[str]
    x: str
    y: str
    z: str


class ContourSpec(ChartFields):
    type: Literal["contour"]
    encoding: ContourEncoding


class PackedBubbleEncoding(TypedDict):
    color: NotRequired[str]
    facet: NotRequired[str]
    label: str
    y: str


class PackedBubbleSpec(ChartFields):
    type: Literal["packed-bubble"]
    encoding: PackedBubbleEncoding


class WordcloudEncoding(TypedDict):
    facet: NotRequired[str]
    label: str
    y: str


class WordcloudSpec(ChartFields):
    type: Literal["wordcloud"]
    encoding: WordcloudEncoding


class VennEncoding(TypedDict):
    facet: NotRequired[str]
    sets: str
    y: str


class VennSpec(ChartFields):
    type: Literal["venn"]
    encoding: VennEncoding


class VectorEncoding(TypedDict):
    angle: str
    facet: NotRequired[str]
    size: NotRequired[str]
    x: str
    y: str


class VectorSpec(ChartFields):
    type: Literal["vector"]
    encoding: VectorEncoding


class FlowEncoding(TypedDict):
    facet: NotRequired[str]
    label: str
    lane: NotRequired[str]
    source: NotRequired[str]
    target: NotRequired[str]
    y: NotRequired[str]


class FlowSpec(ChartFields):
    type: Literal["flow"]
    encoding: FlowEncoding


class PivotEncoding(TypedDict):
    columns: str
    rows: str
    values: str


class PivotSpec(ChartFields):
    type: Literal["pivot"]
    encoding: PivotEncoding


class SurfaceEncoding(TypedDict):
    x: str
    y: str
    z: str


class SurfaceSpec(ChartFields):
    type: Literal["surface"]
    encoding: SurfaceEncoding


class Scatter3dEncoding(TypedDict):
    color: NotRequired[str]
    label: NotRequired[str]
    size: NotRequired[str]
    x: str
    y: str
    z: str


class Scatter3dSpec(ChartFields):
    type: Literal["scatter3d"]
    encoding: Scatter3dEncoding


class Bar3dEncoding(TypedDict):
    color: NotRequired[str]
    x: str
    y: str


class Bar3dSpec(ChartFields):
    type: Literal["bar3d"]
    encoding: Bar3dEncoding


ChartSpec: TypeAlias = (
    LineSpec
    | BarSpec
    | ScatterSpec
    | AreaSpec
    | PieSpec
    | HeatmapSpec
    | HistogramSpec
    | BoxplotSpec
    | IntervalSpec
    | WaterfallSpec
    | TreemapSpec
    | FunnelSpec
    | DumbbellSpec
    | BandSpec
    | BulletSpec
    | CandlestickSpec
    | IcicleSpec
    | MapSpec
    | OhlcSpec
    | RadarSpec
    | SunburstSpec
    | ParetoSpec
    | TreeSpec
    | ComboSpec
    | RoseSpec
    | WaffleSpec
    | GaugeSpec
    | CalendarSpec
    | StreamgraphSpec
    | RibbonSpec
    | SankeySpec
    | AlluvialSpec
    | ChordSpec
    | NetworkSpec
    | LollipopSpec
    | ViolinSpec
    | DotplotSpec
    | Bin2dSpec
    | HexbinSpec
    | DensitySpec
    | EcdfSpec
    | QqSpec
    | StripSpec
    | SplomSpec
    | ParallelSpec
    | GanttSpec
    | ContourSpec
    | PackedBubbleSpec
    | WordcloudSpec
    | VennSpec
    | VectorSpec
    | FlowSpec
    | PivotSpec
    | SurfaceSpec
    | Scatter3dSpec
    | Bar3dSpec
)
