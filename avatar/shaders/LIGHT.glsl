
uniform vec3 uKey, uKeyC, uRim, uRimC, uFill, uFillC, uSky, uGround; uniform float uMode;
vec3 toLin(vec3 c){ return pow(c,vec3(2.2)); }
vec3 tone(vec3 c){ c*=vec3(1.08,1.13,1.13); c=c*(2.51*c+.03)/(c*(2.43*c+.59)+.14); return pow(clamp(c,0.,1.),vec3(1./2.2)); }
float hash(vec2 p){ return fract(sin(dot(p,vec2(41.3,289.1)))*43758.5453); }
float noise(vec2 p){ vec2 i=floor(p), f=fract(p); f=f*f*(3.-2.*f); return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
vec4 finish(vec3 c, float viewZ, vec3 n){
  if(uMode>2.5) { float d=smoothstep(-118.,-74.,viewZ); return vec4(vec3(d*d),1.); }
  return vec4(tone(c),1.);
}