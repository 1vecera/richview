export const limits = [-600, 1400];
export const plot = { x: 60, y: 36, w: 800, h: 400 };

export function lineSpec(ratio, numeric = false) {
  return {
    v: 1,
    type: "line",
    title: "Hourly observations",
    encoding: { x: "hour", y: "value" },
    axes: {
      ...(numeric ? { x: { format: "number", digits: 6, label: "Hour" } } : {}),
      y: { format: "number", min: limits[0], max: limits[1] },
    },
    digits: 4,
    readout_digits: 4,
    style: { ratio, curve: "linear", gaps: "break" },
  };
}
