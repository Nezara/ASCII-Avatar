//#include LIGHT

varying float vNk; uniform sampler2D tSkin; uniform vec3 uKeyF; uniform vec3 uKeyB; uniform float uFine, uShadow, uLips, uOne, uLashK; uniform vec3 uKnee; varying vec3 vN, vW, vRest; varying vec2 vUv; varying vec4 vRig; varying vec4 vMisc; varying float vZ, vSide, vTurn, vShut; varying vec3 vFwd;
uniform float uHush; uniform vec3 uHushA, uHushB; float ggx(vec3 n, vec3 l, vec3 v, float r){ vec3 h=normalize(l+v); float a=r*r, nh=max(dot(n,h),0.), d=nh*nh*(a*a-1.)+1.; float nl=max(dot(n,l),0.); return a*a/(3.1416*d*d)*nl/(4.*max(dot(l,h),.1)*max(dot(l,h),.1)*(r+.5)); }
void main(){
  vec3 N=normalize(vN), V=normalize(cameraPosition-vW); if(!gl_FrontFacing){ if(vRest.y>-6.){ gl_FragColor=vec4(.045,.026,.026,.5); return; } N=-N; }          // the inside of her head, seen past the teeth
  float ao=vMisc.x*mix(.22,1.,pow(clamp(vMisc.z*1.35,0.,1.),.9)), keyT=mix(.22,1.,smoothstep(.12,.72,vMisc.w)), mouth=smoothstep(.0,.26,vRig.w*step(vRest.y,-1.)), lidIn=clamp(vRig.w,0.,1.)*step(-1.,vRest.y); ao*=1.-.9*mouth;
  vec3 alb=toLin(texture2D(tSkin,vUv).rgb);
  float rough=.47, spec=.030; float lip=smoothstep(.55,1.,vMisc.y);
  rough=mix(rough,.40,lip); spec=mix(spec,.034,lip);
  float lum=dot(alb,vec3(.33)), lp=smoothstep(.40,.95,vMisc.y); alb=mix(alb,vec3(.40,.135,.125)*(.55+1.15*lum)*mix(.80,1.12,smoothstep(-4.0,-4.6,vRest.y)),lp*.25);
  float cloth=0., under=0., scalp=clamp(-vMisc.y*1.15-.22*noise(vRest.xz*vec2(7.,3.)+vRest.y*2.),0.,1.)*step(uMode,1.5);      // hair roots, feathered
  alb=mix(alb,vec3(.040,.026,.024),scalp); spec*=1.-scalp;
  if(uMode>1.5){ alb=vec3(.52,.47,.44); rough=.5; spec=.035; cloth=0.; under=0.; }
  else {
    alb=mix(alb,vRig.z>0.?vec3(.020,.010,.011):vec3(.30,.13,.12),clamp(lidIn*(vRig.z>0.?2.6:1.1),0.,.96));
    alb=mix(alb,vec3(.10,.018,.016),mouth);
    
  }
  if(uFine>.5 && cloth<.5){ float p1=noise(vRest.xy*9.)+noise(vRest.yz*9.+7.), p2=noise(vRest.xy*31.+3.); alb*=1.+(p1-1.)*.075+(p2-.5)*.07; alb*=mix(vec3(1.),vec3(1.03,.985,.98),p1-1.); N=normalize(N+(vec3(noise(vRest.xy*26.),noise(vRest.yx*26.+9.),.5)-.5)*.055); }
  // skin scatters: red light wraps further round into shadow than blue
  vec3 wrap=mix(vec3(.42,.20,.14),vec3(.12),cloth); float k=dot(N,uKey);
  vec3 kd=pow(clamp((vec3(k)+wrap)/(1.+wrap),0.,1.),vec3(1.25));
  vec3 fd=vec3(clamp((dot(N,uFill)+.35)/1.35,0.,1.)); float rd=clamp(dot(N,uRim)*.9+.1,0.,1.);
  float aoS=pow(ao,1.15); vec3 aoC=pow(vec3(ao),mix(vec3(.75,1.05,1.12),vec3(1.),cloth));
  vec3 amb=mix(uGround,uSky,N.y*.5+.5);
  vec3 col=alb*(uKeyC*kd*mix(1.,aoS,.55)*keyT+uFillC*fd*aoC+uRimC*rd*.55*aoS+amb*aoC)*(1.-.55*under);
  float fr=pow(1.-max(dot(N,V),0.),4.);
  col+=uKeyC*(ggx(N,uKey,V,rough)*spec*9.+ggx(N,uKey,V,.26)*spec*lip*1.2)*aoS*keyT;
  col+=uRimC*(ggx(N,uRim,V,.5)*spec*10.+fr*.16*max(dot(N,uRim)+.35,0.))*aoS+uFillC*fr*.05*aoS;
  if(uFine<.5&&uMode<1.5){                       // for the print: the same lamp, the same ramp and the same floor and ceiling as the suit, so face, neck and suit read as one body
    float close=1.-smoothstep(190.,430.,-vZ), mk=1.-smoothstep(360.,800.,-vZ), lid=smoothstep(.01,.07,abs(vRig.z))*step(-1.,vRest.y), a=mix(clamp(vMisc.x*mix(.66,1.,clamp(vMisc.z*1.6,0.,1.))*1.05,0.,1.),1.,.50*lid), sun=max(smoothstep(.10,.80,vMisc.w),.35*lid), nv=max(dot(N,V),0.), ax=abs(vRest.x), yy=vRest.y;
    float neck=vNk>-.5?vNk:smoothstep(2.6,1.0,vRest.z)*smoothstep(-5.0,-6.4,yy), nose=close*smoothstep(2.3,1.0,ax)*smoothstep(-2.9,-1.7,yy)*smoothstep(4.4,2.6,yy)*smoothstep(3.4,4.6,vRest.z), sock=close*exp(-pow((ax-3.1)/2.5,2.)-pow((yy-3.5)/1.5,2.))*step(1.,vRest.z);      // the nose is lit softly, and her eyes are not deep set
    vec3 K=normalize(mix(uKeyF,uKeyB,max(neck,uOne))); float nk=dot(normalize(mix(N,normalize(vFwd),.52*nose)),K); a=mix(a,1.,max(.70*sock,.88*neck)); sun=mix(sun,1.,max(max(.75*sock,.70*nose),neck));
    float al=close*exp(-pow((ax-2.05)/.50,2.)-pow((yy+1.25)/1.0,2.))*step(2.,vRest.z), co=mk*exp(-pow((ax-2.75)/.40,2.)-pow((yy+4.45)/.40,2.))*step(2.,vRest.z); a=mix(a,1.,max(.80*al,.30*co)); sun=mix(sun,1.,.60*al);      // no hard line round the wing of her nose, no dots at the corners of her mouth
    a=mix(a,smoothstep(.04,.62,a),.70*close); sun=mix(sun,1.,close*clamp(.22+2.8*vTurn,0.,.85));      // up close: open hollows, and thrown shadows that fade as she turns
    float lp0=lp; { float E=-3.46-.22*exp(-pow(vRest.x/.32,2.))-.21*ax*ax; lp*=mix(1.,smoothstep(.09,-.07,yy-E)*smoothstep(2.32,1.80,ax),mk*(1.-smoothstep(0.,.05,vRig.w))); } float bare=lp0-lp;      // the upper lip dips in the middle and thins out before the corners
    float lit=smoothstep(.28,.94,nk)*sun*mix(.35,1.,a)*(1.-.30*lp); { vec3 q=(vec3(abs(vRest.x),vRest.yz)-vec3(7.0,4.9,.9))/vec3(1.7,1.9,2.9); lit*=1.-.52*exp(-dot(q,q)); }      // the hollow of the temple
    float lidUp=close*smoothstep(.02,.30,vRig.z)*step(-1.,vRest.y), shutK=lidUp*vShut; a=mix(a,1.,max(.65*lidUp,.95*shutK)); sun=mix(sun,1.,.7*shutK); lit=max(lit,lidUp*mix(.55,.70,vShut)*smoothstep(mix(.05,-.10,vShut),mix(.62,.55,vShut),nk));
    float ue=exp(-pow((ax-2.75)/1.75,2.)-pow((yy-1.80)/1.0,2.))*smoothstep(2.95,2.78,yy)*step(1.,vRest.z); a=mix(a,1.,.9*ue); lit=max(lit,.45*min(1.,ue*1.25)*smoothstep(.36,.54,nk)*smoothstep(-.1,.7,vSide)*sun); { float ck=mk*step(1.,vRest.z)*exp(-pow((ax-4.25)/1.75,2.)-pow((yy-.15)/1.75,2.)); lit*=1.-.72*mk*smoothstep(.2,-.5,vSide)*exp(-pow((ax-2.35)/1.0,2.)-pow((yy-1.45)/1.25,2.)); lit=max(lit,.62*ck*smoothstep(-.10,.40,nk)); }      // no hard shade under the eyes, and a soft patch of light on the far cheek
    float g=(.35+.19*pow(nv,.7))*mix(mix(.50,1.,a),mix(.13,1.,smoothstep(.03,.46,a)),lp)*mix(.84,1.,sun)+.46*lit, tone_=clamp(dot(alb,vec3(.30,.45,.25))/.455,0.,1.12); tone_=mix(tone_,1.02,.85*ue); tone_=mix(tone_,1.02,shutK); tone_=mix(tone_,1.,max(.72*bare,max(.85*al,.35*co))); { float inn=mk*smoothstep(2.5,1.1,ax)*smoothstep(3.6,4.0,yy)*smoothstep(6.4,5.9,yy)*step(3.,vRest.z); tone_=mix(tone_,1.,.75*inn); }
    g*=mix(1.,tone_,.56*(1.-.62*lp))*(1.-mix(.86,.60,mk)*smoothstep(.42,.06,tone_)); g=mix(g,.17+.09*nv,scalp); g*=1.-.95*mouth; g*=1.-.55*lidIn;
    { float lk=mk*lp, un=mk*(1.-lp)*exp(-pow(vRest.x/2.3,2.)-pow((yy+5.75)/.55,2.))*step(2.,vRest.z); g=mix(g,min(g,.62)*(1.-uLips*mix(1.05,.74,smoothstep(-3.8,-4.3,yy))),lk); g+=lk*.46*exp(-pow((vRest.x+.25)/1.15,2.)-pow((yy+4.72)/.27,2.)); g=max(g,un*mix(.52,.72,smoothstep(2.,-2.,vSide))); }      // lips a clear shade deeper than the skin, one small gloss, no heavy shade under them
    { float jaw=smoothstep(4.3,6.9,ax)*smoothstep(.6,-3.4,yy)*(1.-neck), ear=smoothstep(7.2,8.2,ax)*smoothstep(-.5,-2.,vRest.z)*smoothstep(-3.4,-2.6,yy)*smoothstep(5.2,4.4,yy); g*=1.-mk*(.40*neck*smoothstep(-9.6,-6.6,yy)+.18*jaw+.30*ear); }      // the shade of her jaw at the top of her neck, a little along its edge, and her ears further back than her cheeks
    { float arch=3.72-.055*(ax-3.5)*(ax-3.5), up=smoothstep(1.55,.05,yy-arch)*smoothstep(-.9,-.1,yy-arch+.35)*smoothstep(1.7,2.9,ax)*smoothstep(6.3,5.0,ax-.35*(yy-3.6)), wing=exp(-pow((ax-5.35)/.70,2.)-pow((yy-3.50)/.48,2.)), dl=2.42+.20*(ax-3.3)*(ax-3.3)-yy, low=smoothstep(-.20,-.02,dl)*smoothstep(.62,.08,dl)*smoothstep(1.9,3.5,ax)*smoothstep(6.0,4.9,ax); g*=1.-mk*mix(.45,1.,close)*(1.-.62*vShut)*uShadow*clamp(mix(.55,1.,smoothstep(2.4,4.8,ax))*up+.58*wing+.66*low,0.,1.); g*=1.-mk*(.08*exp(-pow(vRest.x/1.9,2.)-pow((yy+7.1)/1.0,2.))+.15*exp(-pow((ax-3.6)/1.1,2.)-pow((yy+5.0)/1.0,2.))+.10*exp(-pow((vRest.x-.35)/.8,2.)-pow((yy+2.7)/.55,2.))); }      // slight eye shadow: lid and outer corner, and a thin smudge tight under the lower lashes
    if(close>.3&&yy>-1.&&step(mix(.88,.74,smoothstep(2.4,4.1,ax))+uLashK,vRig.z)>.5&&vRig.w<.9) g=.03;      // the lash line
    g*=1.-.52*mk*smoothstep(4.7,6.3,yy)*step(1.,vRest.z);      // her forehead lies in the shade of the fringe
    g*=1.-uKnee.z*smoothstep(5.2,6.6,yy); { float top=mix(uKnee.x,mix(.95,.87,smoothstep(-12.2,-14.6,yy)*smoothstep(-4.,2.,vRest.x+3.)),neck); g=min(g,top)+max(g-top,0.)*uKnee.y; }      // her brightest skin stops where the suit's brightest does
    if(uHush>.01){ vec2 q=vW.xy-uHushA.xy-vec2(.5,-.2), b=uHushB.xy-uHushA.xy; g*=1.-.5*uHush*smoothstep(2.4,.9,length(q-b*clamp(dot(q,b)/dot(b,b),0.,1.))); }      // the shadow of the finger on her face
    gl_FragColor=vec4(vec3(min(g,.95)),.5); return; }
  gl_FragColor=finish(col,vZ,N);
}