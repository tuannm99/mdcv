mod components;
mod contrast;
pub mod error;
mod inheritance;
mod loader;
mod mermaid;
mod resolved;
mod resolver;
pub mod schema;
mod validation;

pub use components::{Border, ComponentStyle, Components};
pub use contrast::{contrast_ratio, CodeForeground, SlideInk};
pub use error::{ThemeError, ThemeResult};
pub use loader::{FsThemeSource, MemoryThemeSource, ThemeSource};
pub use resolved::{
    Colors, FontFile, FontSpec, Fonts, Logo, LogoPosition, PageNumber, Slide, Spacing, Theme,
    TypeStyle, Typography,
};
pub use resolver::load_theme;

#[cfg(test)]
mod tests;
