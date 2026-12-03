//! A package chart has only the box its caller gave it.
use super::{Element, Geometry, HtmlElement, View};

pub(super) struct Fitted {
    pub width: f64,
    pub geometry: Geometry,
    pub ratio: Option<f64>,
}

pub(super) fn slot(_: &Element) -> Option<HtmlElement> {
    None
}
pub(super) fn room(_: &View) -> Option<[f64; 2]> {
    None
}
pub(super) fn lettering(_: &Element) -> Option<f64> {
    None
}
pub(super) fn moved(_: &View) -> bool {
    false
}
pub(super) fn leave(_: &View) {}
pub(super) fn place(_: &View, _: f64, _: f64, _: f64, _: f64) {}

pub(super) fn fit(
    _: &mut View,
    width: f64,
    _: f64,
    geometry: Geometry,
    _: &[String],
    _: Option<[f64; 2]>,
) -> Fitted {
    Fitted {
        width,
        geometry,
        ratio: None,
    }
}
