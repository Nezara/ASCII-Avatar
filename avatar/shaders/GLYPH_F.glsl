//#include HASH

uniform sampler2D tAvg, tPrev, tMean; uniform vec2 uCells, uFade; uniform float uLocal, uTime, uRain, uRoute, uGain, uHot; float keep(vec2 c){ return step(h1(c+91.)*.98+.01, smoothstep(uFade.x,uFade.y,(c.y+.5)/uCells.y)); }
float at(ivec2 c){ if(any(lessThan(c,ivec2(0)))||any(greaterThanEqual(c,ivec2(uCells)))) return 0.; vec4 t=texelFetch(tAvg,c,0), M=texelFetch(tMean,c,0); float l=lum(t.rgb), m=lum(M.rgb); if(t.a>.1) m/=clamp(M.a/t.a,.2,1.); float x=clamp(l*uGain+uLocal*max(l-m,-l*.42)-.015,0.,1.2); return (.60*pow(x,1.45)+.62*smoothstep(.60,.98,x))*keep(vec2(c)); }      // one curve for skin, suit, hair and eyes alike
float wire(float a, float b, float along, float across, vec2 id){ float m=min(a,b)*.6+(a+b)*.2, an=(abs(across)-abs(along))/(abs(across)+abs(along)+.025), st=smoothstep(.015,.13,abs(across)+abs(along));
  float seed=floor(uRoute+h1(id+7.)*53.); return step(h1(id+seed*17.3),smoothstep(.015,.12,m)*(.47+.50*an*st)); }
void main(){
  ivec2 c=ivec2(gl_FragCoord.xy); vec2 C=vec2(c); float n[9]; for(int i=0;i<9;i++) n[i]=at(c+ivec2(i%3-1,i/3-1));
  float L=n[4], gx=(n[5]-n[3])*.5, gy=(n[7]-n[1])*.5;
  float r=wire(L,n[5],n[5]-L,.25*(n[7]-n[1]+n[8]-n[2]),C*2.+vec2(1.,0.)), l=wire(L,n[3],L-n[3],.25*(n[7]-n[1]+n[6]-n[0]),C*2.-vec2(1.,0.));
  float u=wire(L,n[7],n[7]-L,.25*(n[5]-n[3]+n[8]-n[6]),C*2.+vec2(0.,1.)), d=wire(L,n[1],L-n[1],.25*(n[5]-n[3]+n[2]-n[0]),C*2.-vec2(0.,1.));
  float code=0., cnt=r+l+u+d, j=h1(C+31.), j2=h1(C+57.);
  if(L>.022){ if(cnt<1.5){ bool flat_=abs(gx)+abs(gy)<.03; bool hz=flat_?(r+l>.5||(cnt<.5&&j<.5)):abs(gy)>=abs(gx); if(cnt>.5||L>.05||j2<L*16.) code=hz?5.:10.; } else code=r+u*2.+l*4.+d*8.; }
  float e=L+(j-.5)*.64+(h1(floor(C*.5)+71.)-.5)*.34; if(L>.24){ if(e>.50) code=17.; if(e>.58) code=18.; if(e>.96) code=19.; } if(L>uHot) code=j<.55?19.:18.;
  float p=mod(floor(texelFetch(tPrev,c,0).a*255.+.5),32.); if(p>16.5&&code>16.5&&abs(p-code)<1.5&&abs(e-(p+code>36.5?.96:.58))<.03) code=p;   // stop dots flickering on the boundary
  float lv=L>.20?1.:0.;
  // one steel-blue ramp, a little teal or azure per character; saturation falls as it brightens
  float b=.13+1.05*pow(clamp(L,0.,1.),.60); if(code>16.5) b=mix(.62,1.,smoothstep(.25,.75,L+(j2-.5)*.25));
  vec3 col=mix(vec3(.10,.27,.46),vec3(.22,.50,.70),smoothstep(.02,.20,L)); col=mix(col,j2<.33?vec3(.18,.56,.66):j2<.62?vec3(.26,.48,.80):col,.55);
  col=mix(col,vec3(.50,.78,.93),smoothstep(.20,.55,L)); col=mix(col,vec3(.62,.86,.98),step(16.5,code)*.7); col=mix(col,vec3(.86,.96,1.),step(16.5,code)*smoothstep(.45,.85,L+(j2-.5)*.3));
  if(L<.022){ code=0.; b=0.; lv=0.; if(uRain>.01){ float x=C.x, sp=5.+11.*h1(vec2(x,1.)), len=7.+15.*h1(vec2(x,2.)), y=mod(C.y+uTime*sp+h1(vec2(x,3.))*400.,uCells.y+len*2.), f=step(h1(vec2(x,4.)),.17*uRain)*smoothstep(len,0.,y)*step(.5,y); if(f>.05&&texelFetch(tAvg,c,0).a<.3){ float k=h1(vec2(x,C.y+floor(uTime*2.+x))); code=y<1.6?18.:k<.72?10.:k<.80?17.:5.; b=f*.62; col=vec3(.18,.50,.72); } }
    if(code<.5&&j<.0035){ code=17.; b=.10+.10*sin(uTime*(.6+j2)+j2*40.); col=vec3(.25,.50,.70); } }
  gl_FragColor=vec4(col*b,(code+32.*lv)/255.); }