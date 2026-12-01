/// Non-fatal issues found while validating a layout set.
///
/// ARCHITECTURE.md §4: overlapping regions are flagged, not rejected — real usage
/// data may justify making this a hard error later, but hard-rejecting it now would
/// be guessing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutWarning {
    OverlappingRegions {
        layout: String,
        a: String,
        b: String,
    },
}
