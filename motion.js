// Marks a part once it is properly in view; motion.css does the rest.
const seen = new IntersectionObserver(
  (entries) => {
    for (const { target, isIntersecting } of entries) {
      if (!isIntersecting) continue;
      target.classList.add("seen");
      seen.unobserve(target);
    }
  },
  { threshold: 0.4 },
);
document.querySelectorAll(".keys, .speed, .cell:has(.shot)").forEach((part) => seen.observe(part));
