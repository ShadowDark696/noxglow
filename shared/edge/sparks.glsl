const vec4 HIDDEN = vec4(2.0, 2.0, 0.0, 1.0);

float roll(float mote, float generation, uint lane) {
  return hash(vec2(mote, generation), lane);
}

vec4 emberPlace(vec2 corner, float mote, out vec2 local, out float stretch, out vec3 tone) {
  local = vec2(0.0, 0.0);
  stretch = 1.0;
  tone = vec3(0.0, 0.0, 0.0);
  float bend = min(size.x, size.y) * 0.2;
  float total = 2.0 * (size.x + size.y - 4.0 * bend) + 2.0 * PI * bend;
  float cycle = 1.9 + roll(mote, -1.0, 11u) * 1.4;
  float clock = uTime + roll(mote, -2.0, 12u) * cycle;
  float generation = floor(clock / cycle);
  float age = clock - generation * cycle;
  float life = cycle * (0.55 + 0.3 * roll(mote, generation, 1u));
  if (age > life) {
    return HIDDEN;
  }
  float chance = roll(mote, generation, 2u);
  float allowed = sstep(chance - 0.08, chance + 0.08, uSparkle);
  if (allowed <= 0.0) {
    return HIDDEN;
  }
  float glide = (roll(mote, generation, 4u) - 0.5) * 18.0 * age + (roll(mote, generation, 3u) - 0.5) * 60.0;
  float along = fract(mote * 0.6180339887 + glide / total);
  vec2 lit = litBy(along);
  float lightness = lit.x + lit.y;
  if (lightness <= 0.001) {
    return HIDDEN;
  }
  float reach = 22.0 + roll(mote, generation, 5u) * 40.0;
  float ease = 2.2 + roll(mote, generation, 6u) * 1.6;
  float settle = exp(-ease * age);
  float depth = 3.0 + reach * (1.0 - settle);
  float rate = reach * ease * settle;
  float u = age / life;
  float envelope = sstep(0.0, 0.1, u) * pow(1.0 - u, 0.8);
  float flicker = 0.7 + 0.3 * sin(age * (7.0 + 6.0 * roll(mote, generation, 7u)) + roll(mote, generation, 8u) * 2.0 * PI);
  float inside = 1.0 - sstep(uBand * 0.65, uBand, depth);
  vec3 tint = (uColorA * lit.x + uColorB * lit.y) / lightness;
  vec3 hot = mix(tint, WHITE, 0.45 * (1.0 - u));
  vec2 centre = rimPoint(along, depth, size, bend);
  vec2 ahead = rimPoint(along, depth + 1.0, size, bend) - centre;
  vec2 inward = dot(ahead, ahead) > 0.0 ? normalize(ahead) : vec2(0.0, 1.0);
  vec2 across = vec2(-inward.y, inward.x);
  float presence = pow(saturate(uIntensity), 1.5);
  tone = hot * envelope * flicker * allowed * inside * saturate(lightness * 1.4) * presence * uPulse
    * placeMask(centre);
  stretch = 1.0 + min(rate / 25.0, 2.5);
  float radius = 0.9 + roll(mote, generation, 9u);
  local = corner * vec2(5.0 * stretch, 5.0);
  vec2 spot = (centre + (inward * local.x + across * local.y) * radius) / size;
  return vec4(spot.x * 2.0 - 1.0, 1.0 - spot.y * 2.0, 0.0, 1.0);
}

vec4 emberGlow(vec2 local, float stretch, vec3 tone) {
  vec2 q = vec2(local.x / stretch, local.y);
  float d2 = dot(q, q);
  float glow = exp(-d2) + 0.3 * exp(-d2 / 8.0);
  vec3 light = tone * glow;
  return vec4(light, max(light.r, max(light.g, light.b)));
}
