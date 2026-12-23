import { createDisplacementMapUrl } from "./displacementMap";
import { createLiquidFilter, type LiquidFilter } from "./filterHost";

export type GlassVariant = "panel" | "pill" | "tiny" | "menu";

export interface GlassOptions {
  radius: number;
  variant: GlassVariant;
  chromatic: boolean;
  blur: number;
  distortion: number;
}

export const defaultGlassOptions: GlassOptions = {
  radius: 20,
  variant: "panel",
  chromatic: true,
  blur: 2,
  distortion: 1,
};

const TINY_SCALE = 14;
const BASE_SCALE = 80;
const MAX_CHROMATIC_AREA = 200_000;

export function effectiveScale(options: GlassOptions): number {
  if (options.variant === "tiny") return TINY_SCALE;
  return BASE_SCALE * options.distortion;
}

export function effectiveBlur(options: GlassOptions): number {
  return options.variant === "menu" ? Math.max(options.blur, 5) : options.blur;
}

export function mapRadius(element: HTMLElement, radius: number): number {
  const box = element.getBoundingClientRect();
  return Math.min(radius, Math.min(box.width, box.height) / 2);
}

export class SvgGlassSurface {
  private filter: LiquidFilter;
  private isChromatic: boolean;
  private observer: ResizeObserver;
  private lastKey = "";

  constructor(
    private element: HTMLElement,
    private options: GlassOptions,
  ) {
    this.isChromatic = this.wantsChromatic();
    this.filter = this.buildFilter();
    this.observer = new ResizeObserver(() => this.refreshMap());
    this.observer.observe(element);
    this.applyClasses();
    this.refreshMap();
  }

  update(options: GlassOptions): void {
    const isNewScale = effectiveScale(options) !== effectiveScale(this.options);
    this.options = options;
    if (isNewScale) this.rebuildFilter();
    this.applyClasses();
    this.refreshMap();
  }

  destroy(): void {
    this.observer.disconnect();
    this.filter.remove();
    this.element.classList.remove("glass-svg", "glass-menu");
    this.element.style.removeProperty("--glass-filter");
    this.element.style.removeProperty("--glass-blur");
  }

  private wantsChromatic(): boolean {
    const { chromatic, variant } = this.options;
    if (!chromatic || (variant !== "panel" && variant !== "pill")) return false;
    return this.element.offsetWidth * this.element.offsetHeight <= MAX_CHROMATIC_AREA;
  }

  private buildFilter(): LiquidFilter {
    return createLiquidFilter({ scale: effectiveScale(this.options), chromatic: this.isChromatic });
  }

  private rebuildFilter(): void {
    this.filter.remove();
    this.isChromatic = this.wantsChromatic();
    this.filter = this.buildFilter();
    this.lastKey = "";
  }

  private applyClasses(): void {
    this.element.classList.add("glass-svg");
    this.element.classList.toggle("glass-menu", this.options.variant === "menu");
    this.element.style.setProperty("--glass-filter", `url(#${this.filter.id})`);
    this.element.style.setProperty("--glass-blur", `${effectiveBlur(this.options)}px`);
  }

  private refreshMap(): void {
    const { offsetWidth: width, offsetHeight: height } = this.element;
    if (width === 0 || height === 0) return;
    if (this.wantsChromatic() !== this.isChromatic) {
      this.rebuildFilter();
      this.applyClasses();
    }
    const { radius } = this.options;
    const key = `${width}x${height}x${radius}`;
    if (key === this.lastKey) return;
    this.lastKey = key;
    this.filter.setMap(createDisplacementMapUrl(width, height, radius, effectiveScale(this.options)));
  }
}
