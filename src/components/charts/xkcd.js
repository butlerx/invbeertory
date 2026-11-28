export function bar(svg, options) {
  try {
    new chartXkcd.Bar(svg, options);
    fitHeightToContent(svg);
    makeResponsive(svg);
  } catch (e) {
    console.error(e);
  }
}

export function line(svg, options) {
  try {
    new chartXkcd.Line(svg, options);
  } catch (e) {
    console.error(e);
  }
}

export function pie(svg, options) {
  try {
    new chartXkcd.Pie(svg, options);
    hideBuiltInLegend(svg);
    cropToContent(svg);
  } catch (e) {
    console.error(e);
  }
}

export function radar(svg, options) {
  try {
    new chartXkcd.Radar(svg, options);
  } catch (e) {
    console.error(e);
  }
}

export function stackedBar(svg, options) {
  try {
    new chartXkcd.StackedBar(svg, options);
    hideBuiltInLegend(svg);
    fitHeightToContent(svg);
    makeResponsive(svg);
  } catch (e) {
    console.error(e);
  }
}

// chart.xkcd sizes the svg at 2/3 of its width, so rotated axis labels
// overflow below it. Grow the svg to cover whatever was actually drawn.
function fitHeightToContent(svg) {
  const box = svg.getBBox();
  const bottom = Math.ceil(box.y + box.height) + 8;
  if (bottom > Number(svg.getAttribute("height"))) {
    svg.setAttribute("height", bottom);
  }
}

// chart.xkcd draws at a fixed pixel size. A viewBox lets the CSS width
// scale the drawing, so charts follow the grid when the window resizes.
function makeResponsive(svg) {
  const width = svg.getAttribute("width");
  const height = svg.getAttribute("height");
  svg.setAttribute("viewBox", `0 0 ${width} ${height}`);
  keepTooltipSize(svg);
}

// chart.xkcd leaves wide margins around a pie. Crop the viewBox to what was
// drawn so the donut fills the space the layout gives it.
function cropToContent(svg) {
  // The hover tooltip is a hidden nested svg; leave it out of the measurement.
  const tooltips = svg.querySelectorAll('svg[style*="visibility: hidden"]');
  tooltips.forEach((tooltip) => (tooltip.style.display = "none"));
  const box = svg.getBBox();
  tooltips.forEach((tooltip) => (tooltip.style.display = ""));

  const pad = 8;
  const width = box.width + 2 * pad;
  const height = box.height + 2 * pad;
  svg.setAttribute("viewBox", `${box.x - pad} ${box.y - pad} ${width} ${height}`);
  // Chrome takes the aspect ratio from these attributes, not the viewBox.
  svg.setAttribute("width", width);
  svg.setAttribute("height", height);
  keepTooltipSize(svg);
}

// The hover tooltip lives inside the scaled svg, so it grows with the chart.
// Publish the inverse of the current zoom for CSS to shrink it back.
const tooltipObservers = new WeakMap();
function keepTooltipSize(svg) {
  const update = () => {
    const rendered = svg.getBoundingClientRect().width;
    const drawn = svg.viewBox.baseVal.width;
    if (rendered > 0 && drawn > 0) {
      svg.style.setProperty("--tooltip-scale", drawn / rendered);
    }
  };
  update();
  if (!tooltipObservers.has(svg)) {
    const observer = new ResizeObserver(update);
    observer.observe(svg);
    tooltipObservers.set(svg, observer);
  }
}

function hideBuiltInLegend(svg) {
  svg
    .querySelectorAll(":scope > g > svg, :scope > g > g > svg")
    .forEach((legend) => legend.remove());
}

export function xy(svg, options) {
  try {
    new chartXkcd.XY(svg, options);
  } catch (e) {
    console.error(e);
  }
}
