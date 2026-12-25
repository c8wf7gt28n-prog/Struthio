
struct Ink { shadow: vec3f, mid: vec3f, light: vec3f, highlight: vec3f, body: vec3f, bodyMix: f32, horn: vec3f, hornMix: f32, hornRamp: i32, plume: vec3f, rim: vec3f }
fn birdInkFor(classId:i32) -> Ink {
  var k = Ink(vec3f(6.0,34.0,48.0)/255.0,vec3f(14.0,132.0,166.0)/255.0,vec3f(60.0,216.0,238.0)/255.0,vec3f(214.0,250.0,255.0)/255.0,vec3f(238.0,244.0,250.0)/255.0,0.70,vec3f(246.0,206.0,92.0)/255.0,1.00,0,vec3f(150.0,206.0,226.0)/255.0,vec3f(120.0,246.0,255.0)/255.0);
  if(classId==1) { k = Ink(vec3f(28.0,14.0,9.0)/255.0,vec3f(104.0,62.0,32.0)/255.0,vec3f(158.0,96.0,44.0)/255.0,vec3f(214.0,162.0,110.0)/255.0,vec3f(164.0,134.0,104.0)/255.0,0.62,vec3f(192.0,54.0,40.0)/255.0,0.95,0,vec3f(150.0,106.0,66.0)/255.0,vec3f(255.0,146.0,56.0)/255.0); }
  if(classId==2) { k = Ink(vec3f(52.0,12.0,10.0)/255.0,vec3f(188.0,28.0,28.0)/255.0,vec3f(232.0,70.0,44.0)/255.0,vec3f(252.0,168.0,140.0)/255.0,vec3f(154.0,112.0,96.0)/255.0,0.62,vec3f(240.0,142.0,40.0)/255.0,0.95,0,vec3f(170.0,40.0,44.0)/255.0,vec3f(255.0,86.0,70.0)/255.0); }
  if(classId==3) { k = Ink(vec3f(68.0,14.0,10.0)/255.0,vec3f(224.0,104.0,16.0)/255.0,vec3f(255.0,162.0,40.0)/255.0,vec3f(255.0,220.0,156.0)/255.0,vec3f(182.0,144.0,108.0)/255.0,0.62,vec3f(120.0,78.0,44.0)/255.0,0.95,0,vec3f(112.0,66.0,172.0)/255.0,vec3f(224.0,128.0,255.0)/255.0); }
  if(classId==4) { k = Ink(vec3f(58.0,22.0,10.0)/255.0,vec3f(192.0,148.0,26.0)/255.0,vec3f(252.0,216.0,74.0)/255.0,vec3f(255.0,246.0,196.0)/255.0,vec3f(232.0,206.0,146.0)/255.0,0.84,vec3f(214.0,74.0,34.0)/255.0,0.90,0,vec3f(190.0,136.0,36.0)/255.0,vec3f(255.0,226.0,120.0)/255.0); }
  if(classId==5) { k = Ink(vec3f(96.0,44.0,12.0)/255.0,vec3f(230.0,168.0,52.0)/255.0,vec3f(255.0,226.0,110.0)/255.0,vec3f(255.0,252.0,224.0)/255.0,vec3f(255.0,240.0,190.0)/255.0,0.92,vec3f(236.0,110.0,40.0)/255.0,0.95,0,vec3f(190.0,136.0,36.0)/255.0,vec3f(255.0,226.0,120.0)/255.0); }
  if(classId==6) { k = Ink(vec3f(70.0,8.0,12.0)/255.0,vec3f(196.0,30.0,40.0)/255.0,vec3f(255.0,96.0,80.0)/255.0,vec3f(255.0,230.0,220.0)/255.0,vec3f(240.0,246.0,255.0)/255.0,0.92,vec3f(247.0,200.0,58.0)/255.0,1.00,0,vec3f(52.0,120.0,255.0)/255.0,vec3f(95.0,176.0,255.0)/255.0); }
  return k;
}
// Three stops on a seamless loop. Rendering only: the phase comes from the
// render tick, which no simulation reads.
fn cycle3(a:vec3f, b:vec3f, c:vec3f, phase:f32) -> vec3f {
  let u = fract(phase) * 3.0;
  let i = floor(u);
  let f = smoothstep(0.0, 1.0, u - i);
  var p = a; var q = b;
  if (i > 1.5) { p = c; q = a; }
  else if (i > 0.5) { p = b; q = c; }
  return mix(p, q, f);
}
fn birdRamp(k:Ink, t:f32) -> vec3f {
  let lowc = mix(k.shadow, k.mid, smoothstep(0.06, 0.5, t));
  let highc = mix(k.mid, k.light, smoothstep(0.5, 0.95, t));
  return select(highc, lowc, t < 0.5);
}
fn birdInk(c:vec3f, classId:i32, phase:f32, jouster:f32) -> vec3f {
  var k = birdInkFor(classId);
  if (classId == 0) {
    k.mid = cycle3(vec3f(14.0,132.0,166.0)/255.0,vec3f(22.0,96.0,190.0)/255.0,vec3f(58.0,74.0,196.0)/255.0, phase);
    k.light = cycle3(vec3f(60.0,216.0,238.0)/255.0,vec3f(86.0,170.0,255.0)/255.0,vec3f(130.0,146.0,255.0)/255.0, phase);
  }
  let mx = max(c.r, max(c.g, c.b));
  let d = mx - min(c.r, min(c.g, c.b));
  let sat = select(0.0, d / max(mx, 0.0001), mx > 0.0001);
  let dd = max(d, 0.00001);
  var h = ((c.r - c.g) / dd + 4.0) * 60.0;
  if (mx == c.g) { h = ((c.b - c.r) / dd + 2.0) * 60.0; }
  if (mx == c.r) { h = ((c.g - c.b) / dd) * 60.0; }
  if (h > 180.0) { h = h - 360.0; }
  let wF = (1.0 - smoothstep(14.0, 26.0, abs(h))) * smoothstep(0.30, 0.55, sat);
  let hornHue = smoothstep(16.0, 24.0, h) * (1.0 - smoothstep(58.0, 70.0, h));
  let wH = hornHue * max(smoothstep(0.40, 0.55, c.r - c.b), smoothstep(0.24, 0.34, c.g - c.b)) * (1.0 - wF);
  let bodyHue = smoothstep(12.0, 20.0, h) * (1.0 - smoothstep(62.0, 72.0, h));
  let wB = smoothstep(0.06, 0.14, sat) * smoothstep(0.08, 0.16, mx) * bodyHue * (1.0 - wF) * (1.0 - wH);
  let L = dot(c, vec3f(0.2126, 0.7152, 0.0722));
  var o = c;
  if (k.bodyMix > 0.0) { o = mix(o, clamp(k.body * (L / 0.80), vec3f(0.0), vec3f(1.0)), wB * k.bodyMix); }
  if (k.hornRamp == 1) { o = mix(o, birdRamp(k, mx), wH); }
  else if (k.hornMix > 0.0) { o = mix(o, clamp(k.horn * (L / 0.55) * 0.85, vec3f(0.0), vec3f(1.0)), wH * k.hornMix); }
  let feather = mix(birdRamp(k, mx), k.highlight, smoothstep(0.2, 0.6, 1.0 - sat) * smoothstep(0.6, 1.0, mx));
  var res = mix(o, feather, wF);
  if (classId == 6) { res = mix(res, vec3f(220.0,240.0,255.0)/255.0, wF * smoothstep(0.985, 0.998, mx) * smoothstep(0.72, 0.80, sat)); }
  // 3.4 jouster marks (markJousterRims): plumage (0,0,v) takes the class
  // plume at shade v, the outer outline (0,1,0) the class rim.
  let pl = jouster * step(c.r + c.g, 0.002) * step(0.1, c.b);
  let rm = jouster * step(0.9, c.g) * step(c.r, 0.1) * step(c.b, 0.1);
  res = mix(mix(res, k.plume * (0.40 + 0.95 * c.b), pl), k.rim, rm);
  return clamp(res, vec3f(0.0), vec3f(1.0));
}
