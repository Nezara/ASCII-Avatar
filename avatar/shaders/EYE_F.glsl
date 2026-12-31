//#include LIGHT

uniform vec4 uGaze; uniform vec3 uEye; uniform float uFine; uniform vec2 uLid; uniform float uLow; uniform vec3 uIris; uniform vec4 uUp, uLo, uGlint, uEyeX; uniform float uPupil, uEyeR; varying vec3 vQ, vW, vN; varying float vS, vZ, vSun;
float poly(vec4 c,float x){ return c.x+x*(c.y+x*(c.z+x*c.w)); }
void main(){
  vec3 N=normalize(vN), V=normalize(cameraPosition-vW); vec2 g=vS<0.?uGaze.xy:uGaze.zw;
  float x=vQ.x*vS, a=atan(vQ.y,vQ.z); if(x>uEyeX.y||x<uEyeX.x) discard; float xc=abs(x*uEyeX.z+uEyeX.w); float up=poly(uUp,x), lo=poly(uLo,x), b=vS<0.?uLid.x:uLid.y; float shut=lo+.24*(up-lo); up=mix(up,shut,b); lo=mix(lo,shut,uLow*(1.-b));
  vec2 at=vec2(vS*uIris.y,uIris.z), d=vQ.xy-g*uEyeR-at; float r=length(d)/uIris.x, th=atan(d.y,d.x);
  vec3 scl=mix(vec3(.60,.585,.57),vec3(.36,.20,.18),smoothstep(.95,1.60,xc)*.8);
  float fib=noise(vec2(th*9.,r*2.5))*.55+noise(vec2(th*23.,r*4.))*.45;
  vec3 iris=mix(vec3(.016,.011,.009),vec3(.062,.038,.028),fib*smoothstep(1.,.30,r)); iris=mix(iris,vec3(.066,.038,.022),smoothstep(.62,.36,r)*.5); iris*=mix(1.,.16,smoothstep(.74,1.0,r)); iris*=.75+.75*smoothstep(.25,-.9,d.y/.565);
  iris=mix(iris,vec3(.006),smoothstep(uPupil+.05,uPupil-.03,r));
  vec3 alb=mix(scl,iris,smoothstep(1.04,.95,r)); if(uMode>1.5) alb=mix(vec3(.52,.47,.44),vec3(.22),smoothstep(1.04,.95,r)*.8);
  float sh=smoothstep(-.02,.30,up-a), sl=smoothstep(-.10,.14,a-lo); float occ=mix(.30,1.,sh)*mix(.62,1.,sl);
  float k=clamp(dot(N,uKey)*.75+.25,0.,1.);
  vec3 col=alb*(uKeyC*k*.95+uFillC*.5+mix(uGround,uSky,.6)*1.1)*occ;
  if(uFine<.5&&uMode<1.5){ float ir=smoothstep(1.06,.98,r), edge=mix(.80,1.,smoothstep(1.72,1.25,xc)), rim=1.-.90*smoothstep(.80,.94,r), body=(mix(.10,.25,smoothstep(.45,-.65,d.y/uIris.x))+.05*(fib-.5))*uEye.x;      // for the print: bright whites, a mid-tone iris inside a dark rim, a black pupil
    col=mix(vec3(.92*mix(1.04,uEye.y,1.-smoothstep(190.,430.,-vZ)))*edge*mix(.86,1.,vSun)*mix(.74,1.,smoothstep(.0,.26,up-a)),vec3(body*rim*smoothstep(uPupil,uPupil+.10,r)),ir)*smoothstep(-.03,.05,up-a)*mix(.86,1.,sl)*(1.-smoothstep(.84,.98,b)); }
  // catchlights stay put while the eye turns, which is what makes it look wet
  float cl=1.-smoothstep(190.,430.,-vZ), z=mix(mix(1.75,1.55,cl)*uEye.z,1.,uFine);
  float hx=g.x*.62+at.x+uGlint.x, hu=poly(uUp,hx*vS), hl=poly(uLo,hx*vS), hy=min(g.y*.62+at.y+uGlint.y,max(sin(mix(hu,hl+.24*(hu-hl),b))*uEyeR-.115*z,g.y*.62+at.y-.12));      // and it stays in sight under a lowered lid
  vec2 h=(vQ.xy-vec2(hx,hy))/uGlint.zw/z; vec2 h2=(vQ.xy-g*.8-at-vec2(.22,-.26))/vec2(.16,.10); float near=smoothstep(1.25,.95,r);
  col+=(vec3(1.5)*mix(.62*mix(.75,1.,vSun),1.,uFine)*smoothstep(1.,.55,length(h))+vec3(.16,.22,.22)*smoothstep(1.,.2,length(h2)))*(.35+.65*near)*step(uMode,1.5)*smoothstep(.0,.10,up-a);
  gl_FragColor=finish(col,vZ,N); if(uFine<.5&&uMode<1.5) gl_FragColor.a=.5;
}