// Host reason (ARC-03): Let TypeScript callers author the chart spec and hand it to the shared renderer.
import type { ChartFields, ChartSpec, Preset, ThemeSettings, XAxis, YAxis } from "./charts.js";
import { mount, validate } from "./runtime.js";
import type { ChartData, ChartHandle, MountOptions } from "./runtime.js";

export type Column<R> = R extends object ? Extract<keyof R, string> : never;
export type Scalar = string | number | boolean | null;
export type Anchor<R> = Partial<Record<Column<R> | "x" | "y", Scalar>>;
export type HighlightValue = NonNullable<Scalar>;
type AxisPosition = { x: Scalar; y?: never } | { x?: never; y: Scalar };
type Bounds = readonly [Scalar, Scalar];
type Span = { x: Bounds; y?: never } | { x?: never; y: Bounds };
type BuilderOptions = { title?: string; highlight?: HighlightValue | readonly HighlightValue[] };

export class Chart<R extends object, S extends ChartSpec = ChartSpec<Column<R>>> {
  private readonly fields: ChartFields;
  private readonly encoding: object;
  private readonly data: ChartData;
  private readonly type: S["type"];

  /** @internal Use a chart factory to check the required channels. */
  constructor(data: ChartData, type: S["type"], options: BuilderOptions) {
    this.data = data;
    this.type = type;
    const { title, highlight, ...encoding } = options;
    this.encoding = structuredClone(encoding);
    this.fields = { v: 1, title };
    if (highlight !== undefined) this.highlight(highlight);
  }

  spec(): S {
    const { v, title, subtitle, ...settings } = this.fields;
    return structuredClone({
      v, type: this.type,
      ...(title === undefined ? {} : { title }),
      ...(subtitle === undefined ? {} : { subtitle }),
      encoding: this.encoding,
      ...settings,
    }) as S;
  }

  subtitle(text: string): this {
    this.fields.subtitle = text;
    return this;
  }

  /**
   * Set the x-axis label, number format, precision, unit or locale.
   * @example chart.x({ label: "Month", locale: "cs-CZ" });
   */
  x(options: XAxis): this {
    (this.fields.axes ??= {}).x = { ...options };
    return this;
  }

  /**
   * Set the y-axis label, format, precision, unit or displayed bounds.
   * @example chart.y({ label: "Share", format: "percent", min: 0 });
   */
  y(options: YAxis): this {
    (this.fields.axes ??= {}).y = { ...options };
    return this;
  }

  /**
   * Highlight one value or a list of values from the bound color column.
   * @example chart.highlight("CZ");
   */
  highlight(value: HighlightValue | readonly HighlightValue[]): this {
    if (!("color" in this.encoding) || typeof this.encoding.color !== "string") {
      throw new TypeError("Highlight requires a color column. Set color to the column that contains these values.");
    }
    const include = typeof value === "object" ? [...value] : [value];
    this.fields.highlight = { by: this.encoding.color, include };
    return this;
  }

  /**
   * Place a point note at both data coordinates, using column names or axis keys.
   * @example chart.note("Price cut", { date: "2026-03-01", share: 0.31 });
   */
  note(text: string, at: Anchor<R>): this {
    return this.annotate({ kind: "point", at: { ...at }, text });
  }

  /**
   * Place text at the supplied data coordinates.
   * @example chart.label("Peak", { date: "2026-03-01", share: 0.31 });
   */
  label(text: string, at: Anchor<R>): this {
    return this.annotate({ kind: "text", at: { ...at }, text });
  }

  /**
   * Draw a rule at one x or y value and optionally label it.
   * @example chart.rule({ y: 0.25 }, "Target");
   */
  rule(at: AxisPosition, text?: string): this {
    return this.annotate({ kind: "line", at: { ...at }, ...(text === undefined ? {} : { text }) });
  }

  /**
   * Shade the interval between a start and end on one axis.
   * @example chart.band({ x: ["2026-06-01", "2026-08-31"] }, "Summer");
   */
  band(span: Span, text?: string): this {
    if ((span.x === undefined) === (span.y === undefined)) throw new TypeError("Supply exactly one of x or y");
    const axis = span.x === undefined ? "y" : "x";
    const [start, end] = span.x ?? span.y!;
    return this.annotate({
      kind: "band",
      from: { [axis]: start },
      to: { [axis]: end },
      ...(text === undefined ? {} : { text }),
    });
  }

  /**
   * Shade a range between two sets of data coordinates.
   * @example chart.range({ x: 1, y: 2 }, { x: 3, y: 4 }, "Window");
   */
  range(from: Anchor<R>, to: Anchor<R>, text?: string): this {
    return this.annotate({ kind: "range", from: { ...from }, to: { ...to }, ...(text === undefined ? {} : { text }) });
  }

  /**
   * Set a preset and override its whole-chart settings.
   * @see {@link ThemeSettings} for the five steps and color overrides.
   * @example chart.theme("air", { textSize: "large", gridlines: "small" });
   */
  theme(preset: Preset, options: ThemeSettings = {}): this {
    const { brand, secondary, background, textSize, ...steps } = options;
    const colors = Object.fromEntries(Object.entries({ background, brand, secondary }).filter(([, value]) => value !== undefined));
    this.fields.theme = {
      preset,
      ...(Object.keys(colors).length ? { colors } : {}),
      ...(textSize === undefined ? {} : { "text-size": textSize }),
      ...steps,
    };
    return this;
  }

  mount(element: Element | string, options?: MountOptions): Promise<ChartHandle<R>> {
    return mount(element, this.spec(), this.data, options) as Promise<ChartHandle<R>>;
  }

  validate() {
    return validate(this.spec(), this.data);
  }

  private annotate(annotation: NonNullable<ChartFields["annotations"]>[number]): this {
    this.fields.annotations = [...(this.fields.annotations ?? []), annotation];
    return this;
  }
}
