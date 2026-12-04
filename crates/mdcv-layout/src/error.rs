/// Errors from loading or validating a layout set.
#[derive(Debug, thiserror::Error)]
pub enum LayoutError {
    #[error("layout set '{name}' not found (looked in: {searched})")]
    NotFound { name: String, searched: String },

    #[error(
        "layout set '{child}' extends '{parent}', which was not found (looked in: {searched})"
    )]
    ParentNotFound {
        child: String,
        parent: String,
        searched: String,
    },

    #[error("layout sets extend each other in a cycle: {chain}")]
    InheritanceCycle { chain: String },

    #[error("failed to read layout file '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid YAML in layout file '{path}': {source}")]
    InvalidYaml {
        path: String,
        #[source]
        source: serde_norway::Error,
    },

    #[error("layout '{layout}' has duplicate region name '{region}'")]
    DuplicateRegionName { layout: String, region: String },

    #[error(
        "layout '{layout}' region '{region}' has a non-positive size ({width}in x {height}in)"
    )]
    InvalidRegionSize {
        layout: String,
        region: String,
        width: f32,
        height: f32,
    },

    #[error(
        "layout '{layout}' region '{region}' (x={x}, y={y}, {width}in x {height}in) extends \
         outside the slide bounds ({slide_width}in x {slide_height}in)"
    )]
    RegionOutsideSlide {
        layout: String,
        region: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        slide_width: f32,
        slide_height: f32,
    },

    #[error(
        "layout '{layout}' region '{region}' has an invalid alignment value '{value}' (expected \
         'start', 'center', or 'end')"
    )]
    InvalidAlignment {
        layout: String,
        region: String,
        value: String,
    },
}

pub type LayoutResult<T> = Result<T, LayoutError>;
