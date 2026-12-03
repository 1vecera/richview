// Host reason (ARC-03): Tie a mounted chart's lifetime to a React component.
import { useEffect, useRef, useState } from "react";
import { mount, type ChartData, type MountOptions } from "./index.js";
import type { DataSpec } from "./runtime.js";

export function Chart<D extends ChartData>({ spec, data, theme, locale, motion, actions = true }: {
  spec: NoInfer<DataSpec<D>>;
  data: D;
} & MountOptions) {
  const ref = useRef<HTMLDivElement>(null);
  const [failure, setFailure] = useState<{ error: unknown }>();
  useEffect(() => {
    const target = ref.current;
    if (!target) return;
    let disposed = false;
    let dispose: (() => void) | undefined;
    void mount(target, spec, data, { theme, locale, motion, actions }).then(view => {
      if (disposed) view.dispose();
      else dispose = () => view.dispose();
    }).catch(error => {
      if (!disposed) setFailure({ error });
    });
    return () => {
      disposed = true;
      dispose?.();
    };
  }, [spec, data, theme, locale, motion, actions]);
  if (failure) throw failure.error;
  return <div ref={ref} />;
}
