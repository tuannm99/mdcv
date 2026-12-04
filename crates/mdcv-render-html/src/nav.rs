//! Slide navigation (GUIDE.md §12: "Slide navigation.", "Keyboard navigation.",
//! "Optional presentation mode."). Vanilla JS, inlined directly into the page rather
//! than a separate asset file — small enough (a handful of lines) that splitting it
//! out would be premature, and it is identical between `Standalone`/`AssetBased`
//! output modes, so there is nothing mode-specific to separate it for.
//!
//! Default state is the "flowing document" reading mode (all slides stacked,
//! scrollable — also what the print stylesheet targets). Presentation mode (one
//! slide at a time) is opt-in via the controls, not the default, since a document
//! with no top-level `---` renders as a single slide and should just read like a
//! normal page.

pub fn script() -> String {
    r#"<script>
(function () {
  var slides = Array.prototype.slice.call(document.querySelectorAll(".mdcv-slide"));
  if (slides.length === 0) return;
  var current = 0;
  var presenting = false;
  var counter = document.getElementById("mdcv-counter");

  function render() {
    document.body.classList.toggle("mdcv-present", presenting);
    slides.forEach(function (slide, i) {
      slide.classList.toggle("mdcv-current", i === current);
    });
    if (counter) counter.textContent = (current + 1) + " / " + slides.length;
  }

  function go(delta) {
    current = Math.min(slides.length - 1, Math.max(0, current + delta));
    render();
  }

  document.getElementById("mdcv-prev")?.addEventListener("click", function () { go(-1); });
  document.getElementById("mdcv-next")?.addEventListener("click", function () { go(1); });
  document.getElementById("mdcv-toggle-present")?.addEventListener("click", function () {
    presenting = !presenting;
    render();
  });

  document.addEventListener("keydown", function (event) {
    if (event.key === "n" && !event.ctrlKey && !event.metaKey && !event.altKey) {
      document.body.classList.toggle("mdcv-show-notes");
    }
    if (!presenting) return;
    if (event.key === "ArrowRight" || event.key === "PageDown") go(1);
    else if (event.key === "ArrowLeft" || event.key === "PageUp") go(-1);
    else if (event.key === "Home") { current = 0; render(); }
    else if (event.key === "End") { current = slides.length - 1; render(); }
    else if (event.key === "Escape") { presenting = false; render(); }
  });

  render();
})();
</script>"#
        .to_string()
}

pub fn controls(slide_count: usize) -> String {
    if slide_count <= 1 {
        return String::new();
    }
    r#"<div class="mdcv-controls">
  <button id="mdcv-toggle-present" type="button">Present</button>
  <button id="mdcv-prev" type="button">&larr;</button>
  <span class="mdcv-counter" id="mdcv-counter"></span>
  <button id="mdcv-next" type="button">&rarr;</button>
</div>"#
        .to_string()
}
