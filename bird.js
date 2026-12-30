// Brings every <span class="bird"> to life with the shapes in mark.svg, so the mark stays in one file.
// It expects a <rect> tile, an amber #ffb13d beak, a #f4f1ea ghost and a <circle> eye. Motion is in bird.css.
const birds = [...document.querySelectorAll(".bird")];

try {
  const response = await fetch("mark.svg");
  if (!response.ok) throw new Error(`mark.svg: ${response.status}`);
  const mark = new DOMParser().parseFromString(await response.text(), "image/svg+xml");
  const part = (selector, name) => {
    const shape = mark.querySelector(selector).cloneNode();
    shape.setAttribute("class", name);
    return shape;
  };
  for (const bird of birds) {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    // The drawing without its tile
    svg.setAttribute("viewBox", "136 180 744 644");
    svg.setAttribute("aria-hidden", "true");
    const body = document.createElementNS(svg.namespaceURI, "g");
    body.setAttribute("class", "body");
    body.append(
      part('[fill="#ffb13d"]', "beak"),
      // The ghost twice: the lower copy shows only the hem and sways
      part('[fill="#f4f1ea"]', "ghost hem"),
      part('[fill="#f4f1ea"]', "ghost top"),
      part("circle", "eye"),
    );
    svg.append(body);
    bird.replaceChildren(svg);
  }
} catch (error) {
  console.warn(error);
  for (const bird of birds) bird.classList.add("plain");
}

const seen = new IntersectionObserver((entries) => {
  for (const { target, isIntersecting } of entries) target.classList.toggle("away", !isIntersecting);
});
birds.forEach((bird) => seen.observe(bird));
