const SVG_NS = "http://www.w3.org/2000/svg";
const XLINK_NS = "http://www.w3.org/1999/xlink";

const CHANNELS: [string, number, string][] = [
  ["red", 0, "1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0"],
  ["green", 6, "0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 1 0"],
  ["blue", 10, "0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0"],
];

export interface LiquidFilterOptions {
  scale: number;
  chromatic: boolean;
}

export interface LiquidFilter {
  id: string;
  setMap(url: string): void;
  remove(): void;
}

let hostDefs: SVGDefsElement | null = null;
let counter = 0;

function getDefs(): SVGDefsElement {
  if (hostDefs) return hostDefs;
  const host = document.createElementNS(SVG_NS, "svg");
  host.setAttribute("width", "0");
  host.setAttribute("height", "0");
  host.setAttribute("aria-hidden", "true");
  host.style.cssText = "position:fixed;width:0;height:0;pointer-events:none";
  hostDefs = document.createElementNS(SVG_NS, "defs");
  host.appendChild(hostDefs);
  document.body.appendChild(host);
  return hostDefs;
}

function createElement(name: string, attributes: Record<string, string>): SVGElement {
  const element = document.createElementNS(SVG_NS, name);
  Object.entries(attributes).forEach(([key, value]) => element.setAttribute(key, value));
  return element;
}

function appendChromaticChain(filter: SVGElement, scale: number): void {
  for (const [name, offset, values] of CHANNELS) {
    filter.appendChild(
      createElement("feDisplacementMap", {
        in: "SourceGraphic",
        in2: "map",
        scale: String(scale + offset),
        xChannelSelector: "R",
        yChannelSelector: "G",
        result: `disp-${name}`,
      }),
    );
    filter.appendChild(
      createElement("feColorMatrix", { in: `disp-${name}`, type: "matrix", values, result: name }),
    );
  }
  filter.appendChild(createElement("feBlend", { in: "red", in2: "green", mode: "screen", result: "rg" }));
  filter.appendChild(createElement("feBlend", { in: "rg", in2: "blue", mode: "screen", result: "output" }));
}

function appendPlainChain(filter: SVGElement, scale: number): void {
  filter.appendChild(
    createElement("feDisplacementMap", {
      in: "SourceGraphic",
      in2: "map",
      scale: String(scale),
      xChannelSelector: "R",
      yChannelSelector: "G",
      result: "output",
    }),
  );
}

export function createLiquidFilter(options: LiquidFilterOptions): LiquidFilter {
  const id = `noxglow-glass-${++counter}`;
  const filter = createElement("filter", {
    id,
    "color-interpolation-filters": "sRGB",
    x: "0%",
    y: "0%",
    width: "100%",
    height: "100%",
  });
  const image = createElement("feImage", {
    result: "map",
    x: "0",
    y: "0",
    width: "100%",
    height: "100%",
    preserveAspectRatio: "none",
  });
  filter.appendChild(image);
  if (options.chromatic) appendChromaticChain(filter, options.scale);
  else appendPlainChain(filter, options.scale);
  filter.appendChild(createElement("feGaussianBlur", { in: "output", stdDeviation: "0.2" }));
  getDefs().appendChild(filter);
  return {
    id,
    setMap(url) {
      image.setAttribute("href", url);
      image.setAttributeNS(XLINK_NS, "xlink:href", url);
    },
    remove() {
      filter.remove();
    },
  };
}
