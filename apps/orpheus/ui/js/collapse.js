/** How far before the header is compact it starts turning into it. */
const REVEAL = 96;

/** A header that keeps its bottom on screen, rearranged, once the rest is scrolled away. */
export function collapsing(header) {
  const scroller = header.closest("main");
  const compact = () => header.classList.contains("compact");

  function update() {
    // Nothing to measure on a page that is not shown.
    if (!header.offsetParent) return;
    const small = Number.parseFloat(getComputedStyle(header).getPropertyValue("--compact-height"));
    const full = header.offsetHeight;
    header.style.top = `${small - full}px`;
    const gone =
      scroller.getBoundingClientRect().top - header.parentElement.getBoundingClientRect().top;
    const left = full - small - gone;
    const reveal = gone > 0 ? Math.min(Math.max(1 - left / REVEAL, 0), 1) : 0;
    header.style.setProperty("--reveal", reveal);
    header.classList.toggle("revealing", reveal > 0);
    const collapsed = gone > 0 && left <= 0;
    if (collapsed === compact()) return;
    // Its content leaves the flow once compact: without this the list would jump.
    header.style.height = collapsed ? `${full}px` : "";
    header.classList.toggle("compact", collapsed);
  }

  scroller.addEventListener("scroll", update, { passive: true });
  new ResizeObserver(update).observe(header);
  // The height held is the one of the former width.
  addEventListener("resize", () => {
    header.style.height = "";
    header.classList.remove("compact");
    update();
  });
}
