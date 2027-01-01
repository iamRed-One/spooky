// Loaded in <head> without defer, so the right colours are there at the first paint.
{
  const root = document.documentElement;
  const system = matchMedia("(prefers-color-scheme: dark)");
  let chosen;
  try {
    chosen = localStorage.getItem("theme");
  } catch {
    // Storage is blocked: the choice lasts until the page closes
  }

  const apply = () => {
    const dark = chosen ? chosen === "dark" : system.matches;
    root.dataset.theme = dark ? "dark" : "light";
    for (const meta of document.querySelectorAll('meta[name="theme-color"]')) meta.content = dark ? "#0a0a0b" : "#fafafa";
    document.getElementById("theme")?.setAttribute("aria-pressed", dark);
  };
  apply();
  system.addEventListener("change", apply);

  addEventListener("DOMContentLoaded", () => {
    const button = document.getElementById("theme");
    button.hidden = false;
    apply();
    button.addEventListener("click", () => {
      chosen = root.dataset.theme === "dark" ? "light" : "dark";
      try {
        localStorage.setItem("theme", chosen);
      } catch {
        // As above
      }
      const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
      if (calm || !document.startViewTransition) return apply();
      const { left, top, width, height } = button.getBoundingClientRect();
      const [x, y] = [left + width / 2, top + height / 2];
      const radius = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
      const clipPath = [`circle(0 at ${x}px ${y}px)`, `circle(${radius}px at ${x}px ${y}px)`];
      const timing = { duration: 500, easing: "cubic-bezier(0.77, 0, 0.175, 1)", pseudoElement: "::view-transition-new(root)" };
      // A second press skips the first transition, which rejects
      document.startViewTransition(apply).ready.then(
        () => root.animate({ clipPath }, timing),
        () => {},
      );
    });
  });
}
