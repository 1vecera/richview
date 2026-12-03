"""Display only the projected chart payload that the Rust engine prepared."""

from __future__ import annotations

import base64
import json
import re
from functools import lru_cache
from pathlib import Path
from typing import TYPE_CHECKING, cast

from anywidget import AnyWidget
from traitlets import Dict, List, Unicode

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping

    from ._builder import Actions, Diagnostic
    from ._native import NativeChart

__all__ = ["ChartWidget", "create_chart_widget"]

_ASSETS = Path(__file__).with_name("assets")


class ChartWidget(AnyWidget):
    """Hold only prepared chart data and notebook display options."""

    options = Dict().tag(sync=True)
    font_sources = Dict().tag(sync=True)
    prepared = Unicode().tag(sync=True)
    diagnostics = List().tag(sync=True)


def create_chart_widget(
    prepared: str,
    record_findings: Callable[[list[Diagnostic], NativeChart], None],
    *,
    engine: NativeChart,
    actions: Actions,
    motion: bool | None,
) -> ChartWidget:
    """Build a notebook view with prepared data and forward browser diagnostics."""
    options: dict[str, object] = {"actions": actions if isinstance(actions, bool) else list(actions)}
    if motion is not None:
        options["motion"] = motion
    block = cast("dict[str, object]", json.loads(prepared)["payload"]["block"])
    asset_ids = cast("list[str]", block.get("_rvPackageFonts", []))
    widget = ChartWidget(
        _esm=_load_module(),
        prepared=prepared,
        options=options,
        font_sources={asset_id: _font_url(asset_id) for asset_id in asset_ids},
    )

    def receive(change: Mapping[str, object]) -> None:
        record_findings(cast("list[Diagnostic]", change["new"]), engine)

    widget.observe(receive, names="diagnostics")
    return widget


@lru_cache(maxsize=1)
def _load_module() -> str:
    glue = (_ASSETS / "richview_charts.js").read_bytes()
    wasm = (_ASSETS / "richview_charts_bg.wasm").read_bytes()
    module = Path(__file__).with_name("_widget.mjs").read_text(encoding="utf-8")
    return module.replace("__RICHVIEW_GLUE__", base64.b64encode(glue).decode()).replace(
        "__RICHVIEW_WASM__", base64.b64encode(wasm).decode()
    )


@lru_cache(maxsize=32)
def _font_url(asset_id: str) -> str:
    if re.fullmatch(r"[0-9a-f]{64}", asset_id) is None:
        raise ValueError(f"Invalid chart font asset ID: {asset_id!r}")
    font = (_ASSETS / "fonts" / f"{asset_id}.woff2").read_bytes()
    return f"data:font/woff2;base64,{base64.b64encode(font).decode()}"
