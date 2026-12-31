//#include LIGHT
uniform sampler2D tSuit; uniform vec3 uKeyB; uniform float uFine, uSeam; varying vec3 vN, vW, vR, vNr; varying vec2 vUv; varying float vAo, vZ;
float ggx(vec3 n, vec3 l, vec3 v, float r){ vec3 h=normalize(l+v); float a=r*r, nh=max(dot(n,h),0.), d=nh*nh*(a*a-1.)+1.; return a*a/(3.1416*d*d)*max(dot(n,l),0.)/(4.*max(dot(l,h),.1)*max(dot(l,h),.1)*(r+.5)); }
void main(){ vec3 N=normalize(vN), V=normalize(cameraPosition-vW); float back=step(vR.z,-8.0);
  float skin=step(vUv.y,-.5), d=mix(uSeam>.5?vUv.x*2.6:(texture2D(tSuit,vec2((clamp(vUv.x,.01,.99)+back)*.5,vUv.y)).r-.5)*5.2,-2.6,skin), px=min(fwidth(d),1.2), pw=max(.07,px*.7), w=smoothstep(-pw,pw,d), seam=exp(-pow(d/.17,2.));      // distance to the nearest seam
  vec3 alb=mix(mix(vec3(.018,.085,.46),vec3(.66,.69,.73),w)*(1.-.55*seam),vec3(.62,.52,.48),skin); if(uMode>1.5) alb=vec3(.45);
  float k=clamp((dot(N,uKey)+.12)/1.12,0.,1.), f=clamp((dot(N,uFill)+.35)/1.35,0.,1.), r=clamp(dot(N,uRim)*.9+.1,0.,1.), a=vAo;
  vec3 col=alb*(uKeyC*k*mix(1.,a,.6)+uFillC*f*a+uRimC*r*.5*a+mix(uGround,uSky,N.y*.5+.5)*a); float fr=pow(1.-max(dot(N,V),0.),4.);
  col+=uKeyC*(ggx(N,uKey,V,.34)*.30+ggx(N,uKey,V,.17)*.10)*a+uRimC*(ggx(N,uRim,V,.4)*.30+fr*.30*max(dot(N,uRim)+.4,0.))*a;
  if(uFine<.5&&uMode<1.5){                       // for the print: one light high on her right, an even low tone everywhere else, so form reads first and the suit second
    vec3 K=uKeyB; float nk=dot(N,K), nv=max(dot(N,V),0.), lit=smoothstep(.28,.94,nk)*mix(.35,1.,a), sp=ggx(N,K,V,.32)*.03, lw=max(.20,px*.85), line=smoothstep(lw*1.7,lw*.4,abs(d));
    float g=(.35+.19*pow(nv,.7))*mix(.50,1.,a)*mix(.62,1.,w)+mix(.63,.46,w)*lit+(sp*a+.10*pow(1.-nv,2.5))*(1.-w); g=mix(min(g,.95)*(1.-.78*line),min((.42+.20*pow(nv,.7))*mix(.30,1.,a)+.40*lit,.95),skin)*(gl_FrontFacing||skin>.5?1.:.12); gl_FragColor=vec4(vec3(g),.5); return; }
  gl_FragColor=finish(col,vZ,N); }