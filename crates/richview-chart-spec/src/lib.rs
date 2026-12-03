//! Shared chart vocabulary, validation and preparation for reports and chart packages.
pub mod brand;
mod chart_schema;
#[doc(hidden)]
pub mod diagnostic;
#[doc(hidden)]
pub mod fixes;
pub mod projection;
pub mod registry;
pub mod settings;
pub mod theme;
pub mod validation;
#[doc(hidden)]
pub mod walker;

pub use chart_schema::json_schema;
pub use diagnostic::Diagnostic;

pub mod checks;
#[doc(hidden)]
pub mod css;
mod figure;
mod figure_metrics;
#[doc(hidden)]
pub mod fonts;
mod prepare;
mod table;

pub use figure::figure_inset;
pub use prepare::{
    Drawing, MountCheck, MountDrawing, PrepareOptions, Prepared, check_mount, draw_mount,
    has_errors, prepare, prepare_mount, validate,
};
pub use table::{Column, ColumnValues, Table};
pub use theme::{Themes, theme};
