vec3 hue(float h) {
  vec3 k = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  return k * k * (3.0 - 2.0 * k);
}

float tube(float depth, float at, float width) {
  float d = (depth - at) / width;
  return exp(-d * d);
}

vec4 classicFragment() {
  vec2 p = pointOf(gl_FragCoord);
  float total;
  vec2 place = rimPlace(p, total);
  float depth = place.x;
  if (depth >= band) {
    return CLEAR;
  }
  float along = place.y / total;
  int style = int(uStyle + 0.5);
  bool isWhole = style == 3 || style == 5 || uStill > 0.5;
  float b = 0.5 - 0.5 * cos(along * 2.0 * PI);
  vec2 lit = isWhole ? vec2(1.0 - b, b) : litBy(along);
  float strength = isWhole ? 1.0 : max(lit.x, lit.y);
  if (strength <= 0.0 && style != 4) {
    return CLEAR;
  }
  float waves = max(round(total / 440.0), 1.0);
  float ripple = isWhole ? 1.0 : 1.0 + 0.28 * sin(along * waves * 2.0 * PI - uWiggle);
  vec3 tint = uColorA * lit.x + uColorB * lit.y;
  float reach = thick * ripple * mix(0.55, 1.0, saturate(strength)) * mix(0.15, 1.0, saturate(uIntensity)) * uSwell;
  float core = exp(-depth / (reach * 0.12));
  float spread = reach * 0.6;
  float halo = exp(-(depth / spread) * (depth / spread));
  float glow = core + halo * uGlow * 0.65;
  float white = (lit.x + lit.y) * core * 0.15;
  if (style == 1) {
    float wide = reach * 2.2;
    glow = exp(-(depth / wide) * (depth / wide)) * (0.55 + 0.45 * uGlow) + core * 0.25;
    white = core * 0.08 * strength;
  } else if (style == 2) {
    float thin = exp(-depth / (reach * 0.08));
    glow = thin * 1.4 + halo * 0.35 * uGlow;
    white = thin * 0.45 * strength;
  } else if (style == 3) {
    float ring = tube(depth, (1.0 - uBeat) * reach * 3.0, reach * 0.22) * uBeat;
    glow = glow * (0.45 + 0.55 * uBass) + ring * 1.2;
    white = core * 0.2 + ring * 0.3;
  } else if (style == 4) {
    float headA = body(along, uHeadA, uSpan * 0.35, uTaper + 0.8);
    float headB = body(along, uHeadB, uSpan * 0.35, uTaper + 0.8);
    float trail = max(headA, headB);
    tint = (uColorA * headA + uColorB * headB) / max(headA + headB, 0.0001);
    glow = (core + halo * uGlow) * trail;
    white = core * trail * 0.4;
  } else if (style == 5) {
    float width = max(thick * 0.7, 6.0);
    float index = floor(place.y / width);
    float local = fract(place.y / width);
    float pick = hash(vec2(index, 0.0), 40u);
    vec3 mixer = pick < 0.33 ? vec3(0.75, 0.2, 0.05) : pick < 0.66 ? vec3(0.2, 0.65, 0.15) : vec3(0.05, 0.3, 0.65);
    float level = saturate(dot(mixer, vec3(uBass, uMid, uHigh)));
    float height = reach * (0.35 + 2.2 * pow(level, 0.8));
    float column = sstep(0.0, 0.08, local) * (1.0 - sstep(0.62, 0.7, local));
    float bar = column * (1.0 - sstep(height - 1.5, height, depth));
    float bend = min(size.x, size.y) * 0.2;
    vec2 bendGap = abs(p - clamp(p, vec2(bend, bend), size - bend));
    bar *= 1.0 - sstep(0.0, 24.0, min(bendGap.x, bendGap.y));
    glow = bar * 0.8 + halo * 0.3 * uGlow;
    white = bar * sstep(height * 0.6, height, depth) * 0.2;
  } else if (style == 6) {
    tint = hue(fract(along + uDrift * 0.03)) * strength;
  } else if (style == 7) {
    float nearest = length(vec2(min(p.x, size.x - p.x), min(p.y, size.y - p.y)));
    float corner = 1.0 - sstep(thick * 3.0, thick * 11.0, nearest);
    glow *= corner;
    white *= corner;
  } else if (style == 8) {
    float outer = exp(-depth / (reach * 0.1));
    float inner = tube(depth, reach * 0.9, reach * 0.1);
    glow = (outer + inner) * 1.2 + halo * 0.3 * uGlow;
    white = (outer + inner) * 0.3 * strength;
  }
  float fade = sstep(band, band * 0.75, depth);
  vec3 rgb = (tint * glow + white) * fade;
  float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
  rgb = max(rgb + (grain - 0.5) / 255.0, 0.0);
  rgb *= uPulse * placeMask(p) * pow(saturate(uIntensity), 1.6);
  float peak = max(rgb.r, max(rgb.g, rgb.b));
  rgb *= peak > 0.0 ? (1.0 - exp(-peak * 1.4)) / peak : 0.0;
  return vec4(rgb, saturate(max(rgb.r, max(rgb.g, rgb.b))));
}
