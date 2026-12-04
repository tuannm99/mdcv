//! Office Open XML building blocks shared by the PowerPoint and Word renderers
//! (ADR-0003, ADR-0006): packaging, XML, units, safe hyperlinks, document properties,
//! the DrawingML theme and embedded media. Nothing here knows about the Document IR.

pub mod doc_props;
mod error;
pub mod media;
pub mod package;
pub mod style;
pub mod theme;
pub mod units;
pub mod uri;
pub mod xml;

pub use error::{OoxmlError, OoxmlResult};
