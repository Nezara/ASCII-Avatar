//#include LIGHT

uniform sampler2D tHair; uniform vec3 uKeyF; uniform vec2 uCut; varying vec2 vUv; varying vec3 vT, vN, vW; varying vec4 vC; varying vec2 vL; varying float vZ, vLen, vRow; uniform float uFine, uPlum, uRoot, uLoose, uInk, uSheen;
float lobe(vec3 T, vec3 H, float e){ float d=dot(T,H), s=sqrt(max(1.-d*d,0.)); return smoothstep(-1.,0.,d)*pow(s,e); }
void main(){ vec4 tx=texture2D(tHair,vUv); float u=vC.w, al=tx.a*smoothstep(0.,uRoot,u)*(vC.z>.5?.95:1.); if(al<=uCut.x*.0+.04) discard; if(uCut.y>1.5){ if(al<uCut.x) discard; } else if(al>=uCut.x) discard;
  vec3 T=normalize(vT), N=normalize(vN), V=normalize(cameraPosition-vW); if(dot(N,V)<0.) N=normalize(N-1.4*dot(N,V)*V);
  float tone_=tx.r-.5, hgt=tx.g;
  float q=u*vLen; vec3 c=mix(vec3(.108,.070,.058),vec3(.082,.046,.048),smoothstep(.05,.36,q)); c=mix(c,vec3(.052,.026,.052),smoothstep(.30,.72,q)); c=mix(vec3(.015,.0125,.013),c,uPlum); c*=exp(tone_*.95+vC.x*.24); c=mix(c,c*vec3(1.25,.95,.80),clamp(vC.x,0.,1.)*.5);
  if(uMode>1.5) c=vec3(.40,.35,.33)*exp(tone_*.5);
  float ao=mix(.10,1.,pow(clamp(vL.x*2.1,0.,1.),.85)), kt=mix(.07,1.,smoothstep(.02,.60,vL.y)); ao*=mix(.50,1.,hgt)*mix(.70,1.,smoothstep(0.,.10,u)); kt*=mix(.45,1.1,hgt);
  float sh=tone_*.42;
  vec3 H=normalize(uKey+V), T1=normalize(T-N*(.10+sh)), T2=normalize(T+N*(.16-sh));
  float kd=clamp(mix(.18,1.,dot(N,uKey)),0.,1.), kj=sqrt(max(1.-pow(dot(T,uKey),2.),0.)); float df=mix(kd,kj*kd,.5);
  vec3 col=c*(uKeyC*df*kt*1.25+uFillC*clamp(dot(N,uFill)*.6+.4,0.,1.)*ao*1.6+mix(uGround,uSky,N.y*.5+.5)*ao*1.9+vec3(.42,.36,.42)*pow(clamp(dot(N,V),0.,1.),1.5)*mix(.25,1.,hgt)*smoothstep(.0,.16,vL.x));
  float s1=lobe(T1,H,70.), s2=lobe(T2,H,16.);
  col+=uKeyC*kt*clamp(dot(N,uKey)+.35,0.,1.)*(vec3(.115,.105,.098)*s1*(.35+1.1*tx.r)+c*1.7*s2*(.3+1.2*hgt));
  vec3 Hr=normalize(uRim+V); float edge=pow(1.-abs(dot(N,V)),1.6), rl=clamp(dot(N,uRim)+.45,0.,1.);
  col+=uRimC*rl*ao*(c*.55+vec3(.10)*lobe(T,Hr,26.)+vec3(.075)*edge*(.4+tx.r))*(.35+.65*smoothstep(.02,.4,vL.x*2.));
  if(uFine<.5&&uMode<1.5){ float ink=mix(uInk,max(uInk,.92),smoothstep(190.,430.,-vZ)), ed=pow(1.-abs(dot(N,V)),1.6), fine=step(.5,vC.z)*step(vC.z,2.5), lock=vC.z>2.5?vC.x*.5+.5:mix(noise(vec2(vRow*1.6,3.7)),.34*(vC.x*.5+.5)+.80*noise(vec2(vRow*3.3+vC.x,3.7)),uLoose), st=mix(.36+1.85*smoothstep(.26,.80,lock*.72+vC.x*.08+tx.r*.14+hgt*.12),1.,fine*.75), nk=clamp(dot(N,uKeyF)*.75+.25,0.,1.);
    float g=(.20+.10*ed)*mix(mix(.74,1.,smoothstep(.0,.10,vL.x)),mix(.22,1.30,pow(smoothstep(.02,.42,vL.x),1.3)),uLoose)*ink+(.46*lobe(T1,normalize(uKeyF+V),26.)+.12*ink)*nk*nk*kt+uSheen*lobe(T1,normalize(vec3(-.30,.80,.35)+V),46.)*smoothstep(.06,.30,vL.x); if(fine>.5) g=max(g,vC.z>1.5?.34:.22); gl_FragColor=vec4(vec3(min(g*st,.66))*vec3(.92,1.,1.12),.5); return; }
  gl_FragColor=finish(col,vZ,N); if(uCut.y<1.5) gl_FragColor.a=al/uCut.x; }