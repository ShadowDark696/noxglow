const float PI = 3.14159265358979;
const float CORNER = 12.0;
const vec4 CLEAR = vec4(0.0, 0.0, 0.0, 0.0);
const vec3 WHITE = vec3(1.0, 1.0, 1.0);
const int LOOK_SNAKE = 0, LOOK_TWIN = 1;

float sstep(float e0, float e1, float x) {
  float t = clamp((x - e0) / (e1 - e0), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}

float depthInside(vec2 p, vec2 box, float r) {
  vec2 q = abs(p - box * 0.5) - (box * 0.5 - r);
  float outside = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
  return max(-outside, 0.0);
}

float rimDistance(vec2 p, vec2 box, float bend, out float total) {
  float sw = box.x - 2.0 * bend;
  float sh = box.y - 2.0 * bend;
  float arc = bend * PI * 0.5;
  total = 2.0 * (sw + sh) + 4.0 * arc;
  float top = p.x - bend;
  float right = sw + arc + (p.y - bend);
  float bottom = sw + 2.0 * arc + sh + (box.x - bend - p.x);
  float left = 2.0 * sw + 3.0 * arc + sh + (box.y - bend - p.y);
  vec2 d = p - clamp(p, vec2(bend, bend), box - bend);
  if (d.x != 0.0 && d.y != 0.0) {
    float turns = atan(d.y, d.x) / (PI * 0.5);
    if (d.x > 0.0 && d.y < 0.0) return sw + (turns + 1.0) * arc;
    if (d.x > 0.0) return sw + arc + sh + turns * arc;
    if (d.y > 0.0) return 2.0 * sw + 2.0 * arc + sh + (turns - 1.0) * arc;
    return 2.0 * sw + 3.0 * arc + 2.0 * sh + (turns + 2.0) * arc;
  }
  if (d.y < 0.0) return top;
  if (d.x > 0.0) return right;
  if (d.y > 0.0) return bottom;
  if (d.x < 0.0) return left;
  float nearest = min(min(p.y, box.x - p.x), min(box.y - p.y, p.x));
  if (nearest == p.y) return top;
  if (nearest == box.x - p.x) return right;
  if (nearest == box.y - p.y) return bottom;
  return left;
}

vec2 rimPlace(vec2 p, out float total) {
  float bend = min(size.x, size.y) * 0.2;
  float depth = depthInside(p, size, CORNER);
  float s = rimDistance(p, size, bend, total);
  return vec2(depth, s);
}

float body(float along, float head, float span, float taper) {
  float t = fract(head - along) / span;
  if (t >= 1.0) return 0.0;
  return sstep(0.0, 0.12, t) * pow(1.0 - t, taper) * 1.2;
}

vec2 pointOf(vec4 fragCoord) {
  return vec2(fragCoord.x, uResolution.y - fragCoord.y) / uScale;
}

vec2 litBy(float along) {
  int look = int(uLook + 0.5);
  if (look == LOOK_SNAKE) {
    return vec2(body(along, uHeadA, uSpan, uTaper), body(along, uHeadB, uSpan, uTaper));
  }
  if (look == LOOK_TWIN) {
    return vec2(body(along, uHeadA, uSpan, uTaper), body(-along, -uHeadB, uSpan, uTaper));
  }
  float b = 0.5 - 0.5 * cos(along * 2.0 * PI);
  return vec2(1.0 - b, b);
}

float hash(vec2 id, uint stream) {
  uvec3 v = uvec3(uint(int(id.x)), uint(int(id.y)), stream) * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> 16u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return float(v.x) * (1.0 / 4294967296.0);
}

float placeMask(vec2 p) {
  int place = int(uPlace + 0.5);
  if (place == 1) return sstep(size.y * 0.35, size.y * 0.75, p.y);
  if (place == 2) return 1.0 - sstep(size.y * 0.25, size.y * 0.65, p.y);
  if (place == 3) {
    float corner = length(vec2(min(p.x, size.x - p.x), min(p.y, size.y - p.y)));
    return 1.0 - sstep(170.0, 420.0, corner);
  }
  return 1.0;
}

vec2 rimPoint(float along, float depth, vec2 box, float bend) {
  float sw = box.x - 2.0 * bend;
  float sh = box.y - 2.0 * bend;
  float arc = bend * PI * 0.5;
  float s = fract(along) * (2.0 * (sw + sh) + 4.0 * arc);
  vec2 centre;
  float turns;
  if (s < sw) return vec2(bend + s, depth);
  s -= sw;
  if (s < arc) {
    centre = vec2(box.x - bend, bend);
    turns = s / arc - 1.0;
  } else if ((s -= arc) < sh) {
    return vec2(box.x - depth, bend + s);
  } else if ((s -= sh) < arc) {
    centre = box - bend;
    turns = s / arc;
  } else if ((s -= arc) < sw) {
    return vec2(box.x - bend - s, box.y - depth);
  } else if ((s -= sw) < arc) {
    centre = vec2(bend, box.y - bend);
    turns = 1.0 + s / arc;
  } else if ((s -= arc) < sh) {
    return vec2(depth, box.y - bend - s);
  } else {
    s -= sh;
    centre = vec2(bend, bend);
    turns = s / arc - 2.0;
  }
  vec2 dir = vec2(cos(turns * PI * 0.5), sin(turns * PI * 0.5));
  return centre + dir * (bend - depth) / max(abs(dir.x), abs(dir.y));
}
