//! The report runtime (ARC-06): it finds each chart figure in a report, lays its chart out at the
//! width the figure occupies with the engine, and draws the geometry model with WebGL2 (ARC-05,
//! ARC-18). Reading, inspection and the chart actions run here too. The modules outside `web`
//! are pure and tested natively; `web` holds the browser glue.

#[cfg(any(all(target_arch = "wasm32", feature = "dom"), test))]
mod borrow;
#[cfg(any(not(target_arch = "wasm32"), feature = "dom"))]
pub mod data;
#[cfg(any(not(target_arch = "wasm32"), feature = "dom"))]
pub mod mesh;
#[cfg(any(not(target_arch = "wasm32"), feature = "dom"))]
pub mod payload;
#[cfg(any(
    test,
    all(
        target_arch = "wasm32",
        feature = "dom",
        any(feature = "chart", feature = "svg")
    )
))]
pub(crate) mod png_queue;
#[cfg(any(not(target_arch = "wasm32"), feature = "dom"))]
pub mod tween;
#[cfg(any(test, all(target_arch = "wasm32", feature = "dom")))]
pub(crate) mod viewport;

#[cfg(test)]
#[path = "web/host/focus.rs"]
mod test_focus;

#[cfg(test)]
#[path = "web/host/hint_place.rs"]
mod test_hint_place;
#[cfg(test)]
#[path = "web/host/wedge_readout.rs"]
mod test_wedge_readout;

#[cfg(test)]
#[path = "web/host/readout_place.rs"]
mod test_readout_place;

#[cfg(any(all(target_arch = "wasm32", feature = "dom"), test))]
mod readout;

#[cfg(all(target_arch = "wasm32", feature = "dom"))]
mod web;

#[cfg(all(target_arch = "wasm32", any(feature = "chart", feature = "svg")))]
mod package_api;
