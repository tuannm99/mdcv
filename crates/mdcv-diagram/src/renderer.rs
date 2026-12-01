use crate::error::DiagramResult;
use crate::options::DiagramOptions;
use crate::output::RenderedDiagram;

/// GUIDE.md §11.2's illustrative backend abstraction, refined per its own
/// instruction ("refine it based on actual ownership, process execution, and async
/// requirements") into a synchronous call — nothing else in mdcv uses async, and a
/// subprocess invocation is naturally blocking.
///
/// An implementation must only return `Ok` for bytes that have already been
/// validated as a well-formed artifact of the requested format (GUIDE.md §11.3:
/// "Validate generated artifacts.") — callers such as [`crate::DiagramCache`] trust
/// that contract rather than re-validating.
pub trait DiagramRenderer {
    fn render(&self, source: &str, options: &DiagramOptions) -> DiagramResult<RenderedDiagram>;

    /// A string identifying this renderer's own version (e.g. the underlying CLI
    /// tool's reported version). Part of the cache key GUIDE.md §11.6 specifies
    /// ("Renderer version") — changing the installed Mermaid CLI must invalidate
    /// artifacts cached from a different version, not silently reuse them.
    fn version(&self) -> DiagramResult<String>;
}
