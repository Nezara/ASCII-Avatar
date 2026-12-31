
attribute vec4 rig; attribute vec4 misc;
#ifdef FACES
uniform highp sampler2D tFace; uniform vec2 uFace[FACES]; uniform float uFaceS[FACES];      // 18 expressions, each side on its own: how the skin moves, and how its shading turns with it
#endif
uniform mat4 uHead; uniform vec3 uCarry; uniform vec2 uLid; uniform float uLow, uJaw, uBreath; uniform vec3 uEyeC, uJawC; uniform float uEyeYaw, uWide, uHS;
vec3 rotX(vec3 p, float a){ float c=cos(a), s=sin(a); return vec3(p.x, c*p.y-s*p.z, s*p.y+c*p.z); }
vec3 rotY(vec3 p, float a){ float c=cos(a), s=sin(a); return vec3(c*p.x+s*p.z, p.y, -s*p.x+c*p.z); }
void breathe(inout vec3 p){ float w=smoothstep(-22.,-28.,p.y); p.y+=uBreath*.16*w; p.z+=uBreath*.26*w*smoothstep(-9.,0.,p.z); p.x*=1.+uBreath*.004*w; }
void pose(inout vec3 p, inout vec3 n){
  float s=smoothstep(-.5,.5,p.x), sg=p.x<0.?-1.:1.;
  float lid=mix(uLid.x,uLid.y,step(0.,p.x)); lid=(rig.z<0.?min(1.,lid+uLow*(1.-lid)):lid)*rig.z;      // the lower lids can tighten by themselves
 
  if(abs(rig.z)>.002){ vec3 c=uEyeC*vec3(sg,1.,1.); vec3 q=rotY(p-c,-uEyeYaw*sg); q=rotX(q,lid); p=rotY(q,uEyeYaw*sg)+c; n=rotY(rotX(rotY(n,-uEyeYaw*sg),lid),uEyeYaw*sg); }
  { vec3 c=uEyeC*vec3(sg,1.,1.), q=p-c; p+=q*(uWide-1.)*smoothstep(3.4,1.8,length(q)); }      // a little more eye, fading out before the nose and temple
#ifdef FACES
  { ivec2 at=ivec2(gl_VertexID&511,gl_VertexID>>9); vec3 dn=vec3(0.);
    for(int k=0;k<FACES;k++){ float w=mix(uFace[k].x,uFace[k].y,s); if(abs(w)>.004){ ivec2 t=at+ivec2(0,k*FACEH*2); p+=(texelFetch(tFace,t,0).xyz*255.-128.)*(w*uFaceS[k]); dn+=(texelFetch(tFace,t+ivec2(0,FACEH),0).xyz*255.-128.)*(w/127.); } }
    vec3 q=n+dn; n=dot(q,q)>.05?normalize(q):n; }
#endif
  float j=uJaw*rig.y; p=rotX(p-uJawC,j)+uJawC; n=rotX(n,j);
  breathe(p);
  vec3 h=(uHead*vec4(mix(vec3(0.,-6.2,-5.6),p,uHS),1.)).xyz-uCarry*(1.-clamp((p.y+19.)/11.,0.,1.)), hn=mat3(uHead)*n; p=mix(p,h,rig.x); n=normalize(mix(n,hn,rig.x));
}