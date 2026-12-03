function inkChannels(ink) {
  const context = new OffscreenCanvas(1, 1).getContext("2d");
  context.fillStyle = ink;
  context.fillRect(0, 0, 1, 1);
  return context.getImageData(0, 0, 1, 1).data;
}

export function paintProbe(root, ink, points, position) {
  const { x, y, width, height } = root.getBoundingClientRect();
  const left = Math.floor(x);
  const top = Math.floor(y);
  return {
    clip: { x: left, y: top, width: Math.ceil(x + width) - left, height: Math.ceil(y + height) - top, scale: 1 },
    ink,
    probes: points.map((point, index) => {
      const positionInView = position(point);
      return {
        role: index === 0 ? "right-edge" : "interior-peak",
        ...point,
        x: positionInView.x + x - left,
        y: positionInView.y + y - top,
      };
    }),
  };
}

export async function verifyPaint(data, { ink, probes }) {
  const reference = inkChannels(ink);
  const bytes = Uint8Array.from(atob(data), character => character.charCodeAt(0));
  const image = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
  const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
  context.drawImage(image, 0, 0);
  const pixels = context.getImageData(0, 0, image.width, image.height);
  image.close();
  const results = probes.map(point => {
    const cx = Math.round(point.x);
    const cy = Math.round(point.y);
    let hits = 0;
    let distance = 765;
    for (let py = Math.max(0, cy - 5); py <= Math.min(pixels.height - 1, cy + 5); py += 1) {
      for (let px = Math.max(0, cx - 5); px <= Math.min(pixels.width - 1, cx + 5); px += 1) {
        const offset = (py * pixels.width + px) * 4;
        const delta = Math.abs(pixels.data[offset] - reference[0])
          + Math.abs(pixels.data[offset + 1] - reference[1])
          + Math.abs(pixels.data[offset + 2] - reference[2]);
        distance = Math.min(distance, delta);
        if (delta <= 96) hits += 1;
      }
    }
    let nearest;
    if (!hits) {
      for (let py = Math.max(0, cy - 40); py <= Math.min(pixels.height - 1, cy + 40); py += 1) {
        for (let px = Math.max(0, cx - 40); px <= Math.min(pixels.width - 1, cx + 40); px += 1) {
          const offset = (py * pixels.width + px) * 4;
          const delta = Math.abs(pixels.data[offset] - reference[0])
            + Math.abs(pixels.data[offset + 1] - reference[1])
            + Math.abs(pixels.data[offset + 2] - reference[2]);
          const offsetFromProbe = Math.hypot(px - cx, py - cy);
          if (delta <= 96 && (!nearest || offsetFromProbe < nearest.offsetFromProbe)) {
            nearest = { x: px, y: py, offsetFromProbe };
          }
        }
      }
    }
    return { ...point, hits, distance, nearest };
  });
  return { passed: results.length === 4 && results.every(probe => probe.hits > 0), ink, probes: results };
}
