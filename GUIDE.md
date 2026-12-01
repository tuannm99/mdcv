mdcraft --- Master Project Specification
Project type: Rust-based Markdown publishing and presentation
engine
Primary outputs: HTML and editable PowerPoint (.pptx)
Core capabilities: Markdown parsing, Document IR, Theme Engine,
Layout Engine, asset pipeline, Mermaid rendering, HTML/PPTX renderers,
CLI
Working mode: Incremental, phase-based implementation

1. Role and Mission
You are a Senior Rust Engineer, Software Architect, and Technical Lead.

Design and implement mdcraft, a production-quality Markdown publishing
and presentation engine written in Rust.

This is not a simple Markdown converter. Build an extensible document
processing engine that transforms Markdown into multiple output formats
while supporting:
- A renderer-independent Document Intermediate Representation (IR).
- A configurable Theme Engine.
- A reusable Layout Engine.
- Typography and font management.
- Images and other document assets.
- Mermaid diagram rendering.
- HTML rendering.
- Native, editable PowerPoint generation using OOXML.
- A practical command-line interface.
- Automated tests, visual validation, and documentation.
Users must be able to create and customize themes, colors, fonts,
layouts, and branding assets without modifying Rust source code.

Work incrementally. Do not attempt to implement the entire project in
one step.
2. Product Vision
2.1 Input
Support:
- Markdown documents.
- YAML frontmatter.
- CommonMark-compatible syntax.
- Custom Markdown directives.
- Code blocks.
- Images.
- Tables.
- Lists.
- Blockquotes.
- Mermaid diagrams.
- Slide boundaries and presentation metadata.
- Mathematical expressions as a future extension.
2.2 Initial output formats
1. HTML.
2. PowerPoint (.pptx).
Future output formats may include:
- PDF.
- Reveal.js.
- Standalone presentation websites.
- Additional document and presentation formats.
The same Markdown source and semantic Document IR must be reusable
across all output formats.

Example commands:
mdcraft build presentation.md --to html
mdcraft build presentation.md --to pptx
mdcraft build presentation.md --to html --theme corporate
mdcraft build presentation.md --to pptx --theme dark
mdcraft build presentation.md --to pptx --theme ./my-theme
3. Core Design Principles
Follow these principles throughout development:
1. Markdown is the source of truth.
2. Document IR is renderer-independent.
3. Theme definitions are renderer-independent.
4. Layout definitions are separate from visual styling.
5. HTML and PPTX are independent renderer implementations.
6. Theme customization requires no Rust code changes.
7. Custom fonts and assets are supported.
8. Configuration is validated before rendering.
9. Rendering is deterministic where practical.
10. Unsupported content produces explicit warnings or errors.
11. Content must never be silently truncated or omitted.
12. Avoid premature abstractions.
13. Keep dependency choices justified and documented.
14. Preserve original source information where useful, including Mermaid
    source.
15. A generated PPTX must be portable and must not depend on the
    original Markdown directory or external image paths.
4. Technology and Dependency Research
Use stable Rust.

Evaluate dependencies based on maintenance status, correctness,
performance, licensing, feature coverage, and extensibility. Verify
actual capabilities instead of assuming a crate supports a feature.
4.1 Markdown parser
Evaluate:
- pulldown-cmark
- comrak
Choose one and document the decision, including CommonMark support, AST
suitability, extension support, and how custom directives will be
implemented.
4.2 Serialization and configuration
Evaluate:
- serde
- An actively maintained YAML implementation.
- serde_json
4.3 CLI
Use clap.
4.4 Error handling
Use:
- thiserror for library-level errors.
- anyhow where appropriate at application boundaries.
4.5 Logging and diagnostics
Use:
- tracing
- tracing-subscriber
4.6 HTML
Use structured HTML generation. Avoid uncontrolled string concatenation.
4.7 PowerPoint
Research:
- Existing Rust PPTX generation libraries.
- Direct OOXML generation using ZIP and XML libraries.
- Maintenance status and real feature coverage.
Choose an approach based on correctness, maintainability, editability,
and licensing. Document the trade-offs.

Do not use full-slide screenshots as the primary PPTX implementation.
Text, shapes, tables, and images should be native PowerPoint objects
wherever supported.
4.8 Mermaid
Evaluate Mermaid CLI (mmdc) as the initial rendering backend. Mermaid
belongs to a JavaScript ecosystem; do not reimplement Mermaid syntax in
Rust.

The Rust application should invoke the renderer through a safe,
configurable backend abstraction.

Do not silently download Node.js, Chromium, Mermaid packages, or other
runtime dependencies. Document setup requirements and detect missing
dependencies clearly.
5. Workspace Architecture
Use a Cargo workspace. The following is a proposed structure, not a
requirement to create empty modules. Refine it based on actual
dependency direction and implementation needs.
mdcraft/
├── Cargo.toml
├── crates/
│   ├── mdcraft-core/
│   │   ├── src/
│   │   │   ├── document/
│   │   │   ├── ir/
│   │   │   ├── parser/
│   │   │   ├── semantic/
│   │   │   └── error.rs
│   │  
│   ├── mdcraft-theme/
│   │   └── src/
│   │       ├── loader.rs
│   │       ├── resolver.rs
│   │       ├── schema.rs
│   │       ├── validation.rs
│   │       └── inheritance.rs
│   │
│   ├── mdcraft-layout/
│   │   └── src/
│   │       ├── engine.rs
│   │       ├── registry.rs
│   │       ├── constraints.rs
│   │       └── layouts/
│   │
│   ├── mdcraft-assets/
│   │   └── src/
│   │       ├── loader.rs
│   │       ├── resolver.rs
│   │       ├── processor.rs
│   │       ├── registry.rs
│   │       └── cache.rs
│   │
│   ├── mdcraft-diagram/
│   │   └── src/
│   │       ├── renderer.rs
│   │       ├── mermaid/
│   │       ├── output.rs
│   │       └── cache.rs
│   │
│   ├── mdcraft-render-html/
│   │   └── src/
│   │
│   ├── mdcraft-render-pptx/
│   │   └── src/
│   │       └── ooxml/
│   │
│   └── mdcraft-cli/
│       └── src/
│           ├── commands/
│           └── main.rs
│
├── themes/
│   ├── default/
│   ├── corporate/
│   ├── minimal/
│   ├── dark/
│   ├── editorial/
│   └── startup/
├── examples/
├── tests/
├── docs/
└── README.md
Architectural dependency direction should remain clear:
- Core owns parsing and semantic document structures.
- Theme and layout crates depend on core abstractions only where
  needed.
- Asset and diagram processing produce reusable artifacts.
- Renderers consume resolved document, theme, layout, and asset data.
- CLI orchestrates the components.
Avoid circular dependencies.
6. Document Intermediate Representation
Design a stable, renderer-independent Document IR.
6.1 Document structures
Support:
- Document.
- Section.
- Slide.
- Slide metadata.
- Speaker notes.
- Document metadata.
6.2 Inline elements
Support:
- Text.
- Strong.
- Emphasis.
- Inline code.
- Links.
- Inline images.
6.3 Block elements
Support:
- Heading.
- Paragraph.
- Ordered and unordered lists.
- Tables.
- Code blocks.
- Blockquotes.
- Images.
- Horizontal rules.
- Custom directives.
- Mermaid diagrams.
6.4 Presentation structures
Support:
- Slide boundaries.
- Slide layout selection.
- Slide backgrounds.
- Content regions.
- Speaker notes.
- Slide numbers.
- Per-slide metadata.
Example:
---
title: System Architecture
theme: corporate
---

# Introduction

An overview of the system.

---

# Architecture

- API Gateway
- Authentication
- Services
- Databases
A top-level horizontal rule may act as a slide separator in presentation
mode. Define and document unambiguous behavior so ordinary Markdown
horizontal rules can still be represented where needed.

Support explicit slide metadata and layout directives.

Do not couple the IR to HTML or PPTX implementation details.

Preserve stable IDs where useful. Preserve source locations or
diagnostics metadata where practical.
7. Theme Engine
Theme Engine is a core subsystem. Themes must be declarative and stored
in YAML.

Users must be able to create and customize themes without modifying Rust
source code.
7.1 Example theme configuration
name: corporate
version: 1

colors:
  primary: "#2563EB"
  secondary: "#475569"
  background: "#FFFFFF"
  surface: "#F8FAFC"
  text: "#0F172A"
  muted: "#64748B"
  accent: "#F59E0B"
  border: "#E2E8F0"
  code_background: "#0F172A"

fonts:
  heading:
    family: "Aptos Display"
    fallback:
      - "Arial"
      - "sans-serif"
    weight: bold

  body:
    family: "Aptos"
    fallback:
      - "Arial"
      - "sans-serif"
    weight: normal

  code:
    family: "Cascadia Code"
    fallback:
      - "Consolas"
      - "monospace"

typography:
  h1:
    size: 36
    weight: bold
    line_height: 1.2
  h2:
    size: 28
    weight: bold
    line_height: 1.3
  h3:
    size: 22
    weight: semibold
    line_height: 1.4
  body:
    size: 18
    line_height: 1.5

spacing:
  paragraph: 12
  heading: 20
  section: 32

slide:
  width: 13.333
  height: 7.5
  padding: 0.6
  background: "#FFFFFF"

elements:
  bullet:
    color: "#2563EB"
  page_number:
    enabled: true
    color: "#64748B"

assets:
  logo: "assets/logo.svg"
This is illustrative. Define a robust, versioned schema and document
units.
7.2 Required capabilities
- Theme loading.
- Schema validation.
- Theme inheritance.
- Theme overrides.
- Color tokens.
- Font configuration.
- Typography hierarchy.
- Spacing tokens.
- Backgrounds.
- Borders.
- Shadows.
- Component styles.
- Slide dimensions.
- User-provided branding assets.
- Renderer-specific resolution.
Theme inheritance example:
default
   |
   v
corporate
   |
   v
corporate-custom
A child theme should override only the properties it needs.

Implement deterministic resolution, cycle detection, and clear errors
for invalid inheritance.
7.3 Theme customization
Users should be able to configure:
- Primary and secondary colors.
- Heading, body, and code fonts.
- Font fallbacks and weights.
- Typography scale.
- Spacing.
- Slide dimensions.
- Backgrounds.
- Borders and shadows.
- Logos and decorative assets.
- Individual component styles.
No Rust code changes should be required.
7.4 Font management
Support two main strategies.
System fonts
Reference fonts installed on the user's machine. Examples include Arial,
Aptos, Calibri, Georgia, Times New Roman, Consolas, and Cascadia Code.

Do not assume every system has the same fonts.
Custom fonts
Support WOFF, WOFF2, TTF, and OTF where appropriate.

For HTML:
- Generate @font-face.
- Support font weights and styles.
- Generate fallback stacks.
- Copy or reference font assets correctly in output.
For PPTX:
- Write font family references into OOXML.
- Use installed fonts when available.
- Do not assume font embedding is supported by every font.
- Respect font licensing and embedding permissions.
Validate font availability where possible and provide clear fallback
behavior.
8. Layout Engine
Theme defines visual appearance. Layout defines content arrangement.
Keep these systems separate.

Initial layouts:
1. title
2. title-content
3. section-divider
4. two-columns
5. three-columns
6. image-focus
7. image-text
8. code-focus
9. quote
10. comparison
11. architecture
12. closing
Example:
layouts:
  title:
    regions:
      - name: title
        x: 0.8
        y: 2.0
        width: 11.7
        height: 1.5
      - name: subtitle
        x: 0.8
        y: 3.8
        width: 10.0
        height: 1.0

  two-columns:
    regions:
      - name: left
        x: 0.6
        y: 1.5
        width: 5.8
        height: 5.2
      - name: right
        x: 6.9
        y: 1.5
        width: 5.8
        height: 5.2
Define coordinate units explicitly and normalize them internally.

Required capabilities:
- Layout registry.
- Layout validation.
- Named content regions.
- Region constraints.
- Region alignment and padding.
- Spacing.
- Content fitting.
- Overflow detection.
- Layout fallback.
- Explicit layout selection.
Do not silently truncate content. Automatic layout selection is a later
enhancement.
9. Markdown Extensions
Support CommonMark-compatible Markdown first, then add documented custom
directives.

Example:
---
theme: corporate
---

# System Architecture

::: layout two-columns

::: left
- API Gateway
- Authentication
- Rate Limiting
:::

::: right
```go
func main() {
    println("Hello")
}
```
:::
Additional directives may configure:
- Slide background.
- Slide layout.
- Speaker notes.
- Image sizing and alignment.
- Columns.
- Callouts.
- Code highlighting.
- Custom colors.
- Component styling.
Avoid unnecessarily breaking Markdown compatibility. Define parsing
rules and diagnostics for malformed directives.
10. Shared Asset Pipeline
Image and diagram assets must use a shared asset subsystem rather than
separate ad hoc implementations in each renderer.
10.1 Supported image syntax
Support standard Markdown:
![System Architecture](./assets/architecture.png)

![Database Diagram](./assets/database.svg "Database Architecture")
Support:
- PNG.
- JPEG / JPG.
- SVG.
- WebP.
- GIF as a static frame initially.
- Other formats when technically feasible.
10.2 Asset resolution
Implement an asset resolution system.

Requirements:
1. Resolve relative paths from the source Markdown file.
2. Support configurable asset directories.
3. Validate file existence and format.
4. Read image dimensions.
5. Preserve aspect ratio by default.
6. Handle missing assets with meaningful errors.
7. Prevent unintended access outside configured asset directories.
8. Support remote HTTP/HTTPS images only as an optional feature with
   explicit configuration.
9. Do not download remote assets implicitly.
10. Avoid path traversal vulnerabilities.
10.3 Asset IR and metadata
Represent images and generated diagrams as structured asset references.

Image metadata should include, where applicable:
- Asset ID.
- Source.
- Alt text.
- Title.
- Width.
- Height.
- Aspect ratio.
- Fit mode.
- Alignment.
- Caption.
- Source format.
- Resolved artifact location.
Keep binary asset handling separate from semantic document nodes. The
Document IR should reference assets through stable identifiers rather
than embedding arbitrary binary data.
10.4 Image processing
Responsibilities:
- Image loading.
- Format detection.
- Dimension extraction.
- Conversion when necessary.
- Optimization where appropriate.
- Asset caching.
- Validation.
- Deduplication.
Do not unnecessarily re-encode images that can be embedded directly.
Preserve quality.
10.5 Image directives
Support optional sizing and presentation metadata.

Example:
::: image
src: ./assets/architecture.png
width: 80%
align: center
fit: contain
caption: System Architecture
:::
Define and document the directive grammar. Do not assume this
illustrative syntax is already supported by the selected Markdown
parser.
10.6 HTML image rendering
Requirements:
- Correct image URLs.
- Copy local assets to the output directory.
- Preserve aspect ratio.
- Support width and height.
- Support captions and alignment.
- Support responsive sizing.
- Avoid broken relative paths.
10.7 PPTX image embedding
Images must be embedded inside the PPTX package.

Requirements:
1. Add image binary data to the PPTX media directory.
2. Create valid OOXML relationships.
3. Generate appropriate OOXML picture elements.
4. Preserve aspect ratio.
5. Support image positioning.
6. Support cropping.
7. Support contain and cover modes.
8. Support captions.
9. Support SVG where compatible.
10. Provide PNG fallback for SVG when required.
11. Deduplicate identical assets where practical.
A generated PPTX must not depend on the original Markdown directory or
external image files. It must remain usable after moving the PPTX to
another machine.
11. Mermaid Diagram Engine
Mermaid is a first-class Markdown feature.

The engine must recognize Mermaid code fences and render diagrams into
visual assets.

Example:
```mermaid
flowchart TD
    A[Client] --> B[API Gateway]
    B --> C[Authentication]
    C --> D[Backend Services]
    D --> E[(Database)]
```
The output must display the rendered diagram, not merely the Mermaid
source code.
11.1 Mermaid syntax
Initially support diagram types supported by the selected Mermaid
version, including where available:
- Flowchart.
- Sequence diagram.
- Class diagram.
- State diagram.
- Entity Relationship diagram.
- Gantt chart.
- Pie chart.
- Git graph.
- Mindmap.
- Timeline.
- Architecture diagram.
Do not implement a custom Mermaid parser. Preserve Mermaid source in the
IR.
11.2 Mermaid renderer architecture
Create a separate diagram rendering subsystem, preferably in
mdcraft-diagram.

Suggested structure:
mdcraft-diagram/
└── src/
    ├── lib.rs
    ├── renderer.rs
    ├── mermaid/
    │   ├── mod.rs
    │   ├── config.rs
    │   ├── backend.rs
    │   └── validation.rs
    ├── output.rs
    └── cache.rs
Define a backend abstraction. The following interface is illustrative;
refine it based on actual ownership, process execution, and async
requirements.
pub trait DiagramRenderer {
    fn render(
        &self,
        source: &str,
        options: &DiagramOptions,
    ) -> Result<RenderedDiagram, DiagramError>;
}
11.3 Rendering backend
Evaluate Mermaid CLI (mmdc) as the initial backend.

Requirements:
- Detect whether Mermaid CLI is installed.
- Check Mermaid version.
- Support configurable executable paths.
- Invoke the renderer safely without shell interpolation.
- Support SVG output.
- Support PNG output.
- Support transparent or configured backgrounds.
- Support configurable Mermaid themes.
- Support dimensions and scaling.
- Capture standard output and standard error.
- Apply execution timeouts.
- Handle invalid Mermaid syntax.
- Provide actionable diagnostics.
- Validate generated artifacts.
- Avoid shell command injection.
Do not silently download Node.js, Chromium, Mermaid packages, or other
runtime dependencies.

Document installation and runtime requirements. Design the backend so
another rendering implementation can be added later.
11.4 Mermaid configuration
Allow Mermaid configuration through theme or project configuration.

Example:
diagrams:
  mermaid:
    enabled: true
    theme: neutral
    background: transparent
    format: svg
    fallback_format: png
    scale: 2
    max_width: 1600
    max_height: 1200
Support standard Mermaid themes when available:
- default
- neutral
- dark
- forest
- base
Allow custom Mermaid configuration where supported by the selected
Mermaid version.
11.5 Mermaid IR
Mermaid code fences must become semantic diagram nodes, not ordinary
code blocks.

Suggested structure:
pub struct MermaidDiagram {
    pub id: String,
    pub source: String,
    pub title: Option<String>,
    pub options: DiagramOptions,
}

pub struct DiagramOptions {
    pub theme: Option<String>,
    pub background: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}
Adapt this model to the existing Document IR. Preserve original source
so diagrams can be regenerated with different themes or dimensions.
11.6 Diagram asset pipeline and caching
Use the shared asset pipeline for generated diagrams.
Markdown Mermaid Fence
         |
         v
      Diagram IR
         |
         v
    Mermaid Renderer
         |
         v
      SVG / PNG
         |
         v
     Asset Registry
         |
         +------------------+
         |                  |
         v                  v
    HTML Renderer      PPTX Renderer
         |                  |
         v                  v
     SVG / HTML        Embedded Image
Implement caching. Cache keys should consider:
- Mermaid source.
- Mermaid version.
- Rendering configuration.
- Mermaid theme.
- Output format.
- Renderer version.
Changing source, theme, or rendering options must invalidate the
relevant cached artifact.
11.7 HTML Mermaid rendering
Support:
1. Pre-rendering Mermaid to SVG during build.
2. Optional client-side Mermaid rendering.
Prefer pre-rendered SVG for deterministic static HTML output.

Requirements:
- Embed or reference generated SVG.
- Preserve aspect ratio.
- Support captions and responsive sizing.
- Support light and dark theme configuration.
- Do not require JavaScript at runtime for pre-rendered static mode.
11.8 PPTX Mermaid rendering
Mermaid diagrams must appear as actual visual diagrams inside
PowerPoint.

Requirements:
1. Render Mermaid source to SVG.
2. Generate PNG fallback when needed.
3. Embed diagram assets in the PPTX media directory.
4. Create valid OOXML image relationships.
5. Position diagrams using the Layout Engine.
6. Preserve aspect ratio.
7. Support configurable width and height.
8. Support captions and titles.
9. Avoid blurry output by using suitable rendering scale.
10. Ensure the presentation works without external dependencies.
Prefer SVG for scalable output when compatible. For maximum
compatibility, support PNG fallback using appropriate OOXML mechanisms,
or use PNG when configured.

Do not insert Mermaid source as a text box as a substitute for
rendering. Do not screenshot the entire slide to represent a diagram.
12. HTML Renderer
Requirements:
- Semantic HTML.
- Responsive layout.
- Theme-based CSS variables.
- Custom fonts.
- Image support.
- Pre-rendered Mermaid diagrams.
- Code syntax highlighting.
- Table rendering.
- Slide navigation.
- Keyboard navigation.
- Optional presentation mode.
- Print stylesheet.
Example output:
dist/
├── presentation.html
└── assets/
    ├── css/
    ├── fonts/
    ├── images/
    └── diagrams/
CSS variables should be generated from resolved theme tokens. Avoid
hardcoded visual values.

Support standalone HTML and asset-based output. Document the trade-offs
between them.
13. PowerPoint Renderer
PowerPoint is a first-class output format.

Generate valid, editable PPTX files using OOXML.
13.1 Required capabilities
- Slide dimensions.
- Theme colors.
- Font references.
- Text boxes.
- Text runs.
- Paragraph formatting.
- Images.
- Shapes.
- Backgrounds.
- Lists.
- Tables.
- Code blocks.
- Mermaid diagrams as embedded visual assets.
- Slide numbering.
- Headers and footers.
- Speaker notes where supported.
- Layout selection.
13.2 OOXML and geometry
Implement a proper coordinate and unit conversion system.

PPTX uses EMU internally. Do not scatter coordinate conversion logic
throughout the codebase.

Keep OOXML package construction, relationships, content types, and XML
serialization organized and testable.
13.3 Critical requirements
1. Generated PPTX must open in Microsoft PowerPoint.
2. Text remains editable.
3. Shapes remain editable.
4. Tables remain editable where supported.
5. Images and diagrams are embedded in the package.
6. The file does not depend on source Markdown paths.
7. ZIP and OOXML structure is validated.
8. XML is valid.
9. Missing assets are handled explicitly.
10. Text overflow is detected where possible.
11. Unsupported elements are never silently discarded.
Create integration tests that generate real PPTX files and inspect OOXML
contents, slide count, relationships, media files, and extracted text.
14. CLI
Initial commands:
mdcraft build input.md --to html
mdcraft build input.md --to pptx
mdcraft build input.md --to pptx --theme corporate
mdcraft build input.md --to html --theme dark
mdcraft build input.md --to pptx --theme ./my-theme --output dist/output.pptx
Theme commands:
mdcraft theme list
mdcraft theme inspect corporate
mdcraft theme validate ./my-theme
mdcraft theme create my-theme
Additional commands:
mdcraft inspect input.md
mdcraft validate input.md
mdcraft version
CLI requirements:
- Meaningful error messages.
- Correct exit codes.
- Verbose and quiet modes.
- Configurable output path.
- Theme path overrides.
- Configuration validation.
- Clear diagnostics for missing image or Mermaid dependencies.
Consider adding an asset or diagram diagnostic command only if it
provides meaningful value.
15. Testing Strategy
15.1 Parser tests
- Basic Markdown.
- Nested lists.
- Tables.
- Code blocks.
- Images.
- Frontmatter.
- Slide boundaries.
- Custom directives.
- Mermaid fences.
- Invalid syntax.
15.2 IR tests
- Serialization.
- Semantic validation.
- Stable IDs.
- Document structure.
- Asset references.
- Mermaid source preservation.
15.3 Theme tests
- YAML parsing.
- Missing fields.
- Invalid colors.
- Inheritance.
- Overrides.
- Font fallbacks.
- Asset references.
- Inheritance cycles.
15.4 Layout tests
- Region validation.
- Overlapping regions.
- Overflow.
- Missing regions.
- Fallback behavior.
- Aspect-ratio handling.
15.5 Asset and image tests
- Relative paths.
- Allowed absolute paths.
- Missing image.
- Invalid image.
- PNG.
- JPEG.
- SVG.
- WebP conversion.
- Aspect ratio.
- Image cropping.
- Image positioning.
- Duplicate asset handling.
- PPTX media embedding.
- PPTX relationships.
- PPTX portability.
15.6 Mermaid tests
Use representative fixtures.
Flowchart
```mermaid
flowchart TD
    A[Client] --> B[Gateway]
    B --> C[Service]
```
Sequence diagram
```mermaid
sequenceDiagram
    Client->>Gateway: HTTP Request
    Gateway->>Service: Forward Request
    Service-->>Gateway: Response
    Gateway-->>Client: HTTP Response
```
Class diagram
```mermaid
classDiagram
    class User {
        +String id
        +String name
    }

    class Workspace {
        +String id
    }

    User --> Workspace
```
Entity Relationship
```mermaid
erDiagram
    USER ||--o{ WORKSPACE : owns
    WORKSPACE ||--o{ PROJECT : contains
    PROJECT ||--o{ TASK : contains
```
Test:
- Mermaid detection.
- IR generation.
- Rendering.
- SVG validation.
- PNG fallback.
- Theme configuration.
- Cache behavior.
- Rendering errors.
- HTML output.
- PPTX media embedding.
Tests requiring Mermaid CLI must detect missing runtime dependencies and
report setup requirements. CI should provide a configured rendering
environment for full integration coverage.
15.7 HTML tests
- Correct semantic HTML.
- Theme variables.
- Asset references.
- Images.
- Mermaid output.
- Code blocks.
- Responsive and print styles where testable.
15.8 PPTX tests
- ZIP integrity.
- XML validity.
- Slide count.
- Text extraction.
- Image relationships.
- Diagram relationships.
- Theme colors.
- Font references.
- Embedded media.
- Editable object structures.
- Portability.
Use realistic fixtures. Do not rely exclusively on unit tests.
16. Visual Regression Testing
A structurally valid PPTX is not necessarily visually correct.

Build a visual validation pipeline:
Markdown
   |
   v
Generate PPTX
   |
   v
LibreOffice Headless
   |
   v
PDF
   |
   v
Render PDF to Images
   |
   v
Visual Inspection / Regression
Use this to detect:
- Text overflow.
- Incorrect font fallback.
- Misaligned elements.
- Incorrect spacing.
- Broken images.
- Distorted diagrams.
- Unexpected layout changes.
- Inconsistent typography.
Keep visual testing independent of the core renderer.

Provide sample presentations and expected render artifacts for
regression tests. Do not make tests depend on a proprietary office suite
if an open-source CI path is available.
17. Performance and Engineering Standards
Follow Rust best practices:
- Minimize unnecessary allocations.
- Avoid excessive cloning.
- Use appropriate ownership boundaries.
- Keep public APIs small.
- Use structured errors.
- Avoid global mutable state.
- Avoid unnecessary async.
- Keep dependencies minimal.
- Avoid unnecessary trait abstractions.
- Document non-obvious decisions.
- Use bounded resource consumption for external rendering processes.
- Avoid unbounded caching or loading of large assets into memory.
Add benchmarks for:
- Markdown parsing.
- IR construction.
- Theme resolution.
- Asset processing.
- Mermaid rendering and cache hits.
- HTML rendering.
- PPTX generation.
Correctness and maintainability take priority over premature
optimization.
18. Documentation
Create:
- README.md
- ARCHITECTURE.md
- CONTRIBUTING.md
- docs/markdown-syntax.md
- docs/document-ir.md
- docs/theme-system.md
- docs/font-management.md
- docs/layout-system.md
- docs/asset-pipeline.md
- docs/mermaid.md
- docs/html-renderer.md
- docs/pptx-renderer.md
- docs/cli.md
- docs/custom-branding.md
Documentation must include complete examples, configuration references,
installation requirements, extension points, and known limitations.
19. Development Roadmap
Implement in this order. Reassess dependencies between phases during
Phase 0.
Phase 0 --- Research and Architecture
- Inspect the existing repository.
- Research Markdown parser options.
- Research Rust PPTX generation options.
- Evaluate OOXML generation complexity.
- Research Mermaid CLI setup and invocation.
- Define the Document IR.
- Define the Theme Engine schema.
- Define the Layout Engine architecture.
- Define asset and diagram boundaries.
- Define crate dependencies.
- Identify security and performance risks.
- Create architecture documentation.
- Record important decisions in ADRs.
Do not begin extensive implementation before completing this phase.

Deliverable: Research report, architecture proposal, dependency
decisions, ADRs, and phased implementation plan.
Phase 1 --- Core Parser and Document IR
- Cargo workspace.
- Markdown parser.
- Frontmatter.
- Document IR.
- Slide boundaries.
- Image nodes.
- Mermaid diagram nodes.
- Parser diagnostics and tests.
Deliverable: Markdown to IR.
Phase 2 --- Theme Engine
- YAML schema.
- Theme loader.
- Validation.
- Theme resolver.
- Inheritance.
- Overrides.
- Font configuration.
- Default theme.
Deliverable: Resolved Theme.
Phase 3 --- Shared Asset Pipeline
- Asset resolution.
- Local image loading.
- Format detection.
- Dimension extraction.
- Asset registry.
- Asset deduplication.
- Conversion where required.
- Cache.
- Path safety and validation.
Deliverable: Reusable asset pipeline.
Phase 4 --- HTML Renderer
- HTML output.
- CSS generation.
- Font handling.
- Basic layouts.
- Navigation.
- Image rendering.
- Pre-rendered Mermaid SVG.
- Responsive presentation.
Deliverable: Working Markdown to HTML.
Phase 5 --- Layout Engine
- Layout registry.
- Named regions.
- Layout validation.
- Content fitting.
- Overflow detection.
- Layout fallback.
- Image and diagram placement.
Deliverable: Reusable Layout Engine.
Phase 6 --- Mermaid Rendering
- Mermaid backend abstraction.
- Mermaid CLI detection.
- Safe process invocation.
- SVG output.
- PNG fallback.
- Rendering configuration.
- Error handling.
- Cache.
- HTML integration.
- Integration tests.
Deliverable: Mermaid to reusable diagram assets.
Phase 7 --- PowerPoint Renderer
- OOXML package generation.
- Slides.
- Editable text.
- Shapes.
- Images.
- Tables.
- Font references.
- Theme integration.
- Layout integration.
- Mermaid embedding.
- Image relationships.
- Overflow diagnostics.
Deliverable: Valid Markdown to editable PPTX.
Phase 8 --- Built-in Generic Themes
Implement a small set of generic themes:
- Default.
- Corporate.
- Minimal.
- Dark.
- Editorial.
- Startup.
Each theme should have:
- theme.yaml
- layouts.yaml
- README.md
- Preview examples.
Do not hardcode any specific third-party company branding or proprietary
brand assets into built-in themes. Themes must be generic and
independently customizable.
Phase 9 --- CLI, Visual Validation, and Release
- Complete CLI.
- Documentation.
- Benchmarks.
- Integration tests.
- Visual regression tests.
- Error handling.
- Release preparation.
20. Agent Working Rules
Follow these rules strictly:
1. Work phase by phase.
2. Before implementing a phase, explain the design briefly.
3. Inspect the existing repository before modifying anything.
4. Do not overwrite existing code without understanding it.
5. Do not create unnecessary abstractions.
6. Do not use placeholder implementations for core functionality.
7. Do not claim a feature is complete without tests.
8. Run cargo fmt, cargo clippy, and cargo test regularly.
9. Keep dependencies justified.
10. Update documentation alongside implementation.
11. Record important architecture decisions in ADR documents.
12. Investigate uncertain technical decisions before choosing.
13. Never hardcode a specific company's branding into the engine.
14. Do not redistribute unlicensed fonts or assets.
15. Keep HTML and PPTX rendering independent.
16. Preserve user customizations.
17. Report limitations honestly.
18. Do not skip phases without explaining why.
19. Do not silently replace missing functionality with screenshots or
    static placeholders.
20. Keep external process execution safe and bounded.
21. Do not silently download runtime dependencies.
22. Do not load arbitrarily large files into memory without limits or
    streaming where appropriate.
After each phase, report:
- What was implemented.
- Important design decisions.
- Files created or modified.
- Dependencies selected and why.
- Tests executed and results.
- Known limitations.
- Next phase.
Do not automatically proceed through all phases without reviewing the
previous phase.
21. Definition of Done
The initial release is complete when:
1. Markdown can be parsed into a stable Document IR.
2. Themes can be loaded and validated.
3. Theme inheritance works.
4. Theme tokens are shared across renderers.
5. HTML output works.
6. PPTX output opens correctly in Microsoft PowerPoint.
7. PPTX text and supported objects remain editable.
8. Layouts are reusable.
9. Custom themes can be created without modifying Rust code.
10. Custom fonts and assets are supported with documented limitations.
11. Standard Markdown images render correctly.
12. Local images are embedded into PPTX.
13. PPTX does not depend on external image paths.
14. Image aspect ratios are preserved.
15. Mermaid code fences are detected.
16. Mermaid diagrams render to SVG or PNG.
17. HTML displays rendered diagrams.
18. PPTX embeds rendered diagrams as image objects.
19. SVG compatibility and PNG fallback are handled.
20. Mermaid source is preserved in Document IR.
21. Diagram rendering is cached.
22. Invalid diagrams produce actionable errors.
23. CLI is usable.
24. Automated tests cover critical functionality.
25. Visual regression testing is available.
26. Documentation is sufficient for another developer to extend the
    project.
22. End-to-End Example
Create an example at examples/technical/architecture.md to validate
the complete pipeline.
---
title: Backend Architecture
theme: corporate
---

# System Architecture

A high-level overview of the platform.

![System Overview](./assets/system-overview.png)

---

# Request Flow

```mermaid
sequenceDiagram
    participant C as Client
    participant G as API Gateway
    participant S as Backend
    participant D as Database

    C->>G: HTTP Request
    G->>S: Forward Request
    S->>D: Query
    D-->>S: Result
    S-->>G: Response
    G-->>C: HTTP Response
```

---

# Infrastructure

![Infrastructure](./assets/infrastructure.png)

```mermaid
flowchart TD
    A[Client] --> B[Load Balancer]
    B --> C[API Gateway]
    C --> D[Backend Services]
    D --> E[(MongoDB)]
    D --> F[(Redis)]
    D --> G[(ClickHouse)]
```
The example must produce:
- An HTML presentation with embedded or correctly referenced images
  and rendered Mermaid diagrams.
- An editable PPTX with native text and shapes, embedded images, and
  Mermaid diagrams embedded as visual assets.
- No runtime dependency on the original Markdown or asset directory
  after the PPTX is generated.
23. First Task
Start with Phase 0.

First inspect the existing repository. Do not assume it is empty.

Then:
1. Research Markdown parser options.
2. Research Rust PPTX generation options.
3. Evaluate OOXML generation complexity.
4. Research Mermaid CLI installation, versioning, and safe invocation.
5. Propose the Document IR.
6. Propose the Theme Engine schema.
7. Propose the Layout Engine architecture.
8. Propose the shared Asset Pipeline.
9. Propose the Mermaid subsystem.
10. Define crate boundaries and dependency direction.
11. Identify security, compatibility, and performance risks.
12. Create architecture documentation and ADRs.
13. Present the implementation roadmap.
Present research findings and the proposed architecture before
implementing Phase 1.

Do not implement the entire project immediately.

The priority is to build a technically sound foundation that can evolve
into a reliable, extensible Markdown publishing and presentation engine.

