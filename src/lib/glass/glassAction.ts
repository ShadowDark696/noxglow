import { glassContext } from "./glassContext";
import { defaultGlassOptions, SvgGlassSurface, type GlassOptions, type GlassVariant } from "./glassSurface";

export interface GlassParams {
  radius?: number;
  variant?: GlassVariant;
}

function resolveOptions(params: GlassParams): GlassOptions {
  const variant = params.variant ?? "panel";
  return {
    ...defaultGlassOptions,
    radius: params.radius ?? (variant === "pill" ? 999 : 20),
    variant,
    chromatic: glassContext.chromatic,
    blur: glassContext.blur,
    distortion: glassContext.distortion,
  };
}

export function glass(element: HTMLElement, params: GlassParams = {}) {
  const options = resolveOptions(params);
  let surface: SvgGlassSurface | null = null;
  let unregister: (() => void) | null = null;
  if (glassContext.mode === "svg") surface = new SvgGlassSurface(element, options);
  else if (glassContext.mode === "webgl" && glassContext.backdrop) {
    unregister = glassContext.backdrop.register(element, options.radius, options.variant === "tiny");
    element.classList.add("glass-webgl");
  } else element.classList.add("glass-simple");
  element.style.borderRadius = `${options.radius}px`;
  return {
    update(next: GlassParams) {
      const nextOptions = resolveOptions(next);
      surface?.update(nextOptions);
      element.style.borderRadius = `${nextOptions.radius}px`;
    },
    destroy() {
      surface?.destroy();
      unregister?.();
    },
  };
}
