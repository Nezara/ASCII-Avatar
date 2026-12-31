//#include HASH

uniform sampler2D tCell, tGlow; uniform vec2 uCells, uRes; uniform float uDis, uTime, uGlitch, uGlow, uPulse; varying vec2 vUv;
float seg(vec2 p, vec2 b){ float h=clamp(dot(p,b)/dot(b,b),0.,1.); return length(p-b*h); }
float box(vec2 p, vec2 b){ vec2 q=abs(p)-b; return abs(length(max(q,0.))+min(max(q.x,q.y),0.)); }
void main(){
  vec2 g=vUv*uCells, c=floor(g), f=g-c; float r=h1(c), r2=h1(c+17.); vec2 q=c; float on=1.;
  float bar=0.; if(uGlitch>.01){ float tk=floor(uTime*12.), band=floor(c.y/2.)+tk*7.; if(h1(vec2(band,3.))<uGlitch*.16) q.x+=floor((h1(vec2(band,5.))-.5)*uCells.x*.22*uGlitch); float br=c.y+tk*13.; if(h1(vec2(br,8.))<uGlitch*.030){ float x0=h1(vec2(br,2.))*uCells.x, w0=6.+16.*h1(vec2(br,4.)); bar=step(x0,c.x)*step(c.x,x0+w0); } }
  if(uDis>.001){ on=step(uDis*1.25,r+.12); vec2 fl=vec2(sin(c.y*.21+uTime*2.)+(r-.5)*2.4,-1.2-3.*r2); q=floor(q+fl*uDis*uDis*8.); }
  vec4 t=texelFetch(tCell,ivec2(clamp(q,vec2(0.),uCells-1.)),0); float cd=floor(t.a*255.+.5), id=mod(cd,32.), lv=floor(cd/32.), wt=max(0.,(lv-1.)/6.); vec3 glow=texture2D(tGlow,vUv).rgb*uGlow*.55*(1.-uDis);
  if(uDis>.02&&r2<uDis&&id>.5) id=1.+floor(h1(c+floor(uTime*18.))*18.); if(on<.5) id=0.; if(bar>.5){ id=5.; t.rgb=h1(vec2(c.y,floor(uTime*12.)))<.5?vec3(.16,.62,.74):vec3(.62,.86,1.); }
  float asp=uCells.x/uCells.y*uRes.y/uRes.x;
  vec2 p=(f-.5)*vec2(1.,asp); float aa=uCells.x/uRes.x*.75, w=max(.048,aa*.62)*(1.+1.25*wt), D=9.;
  if(id>.5&&id<16.5){ int b=int(id); float X=.385, Y=.5*asp-.115; if((b&1)>0) D=min(D,seg(p,vec2(X,0.))); if((b&2)>0) D=min(D,seg(p,vec2(0.,Y))); if((b&4)>0) D=min(D,seg(p,vec2(-X,0.))); if((b&8)>0) D=min(D,seg(p,vec2(0.,-Y))); D-=w; }
  else if(id>19.5){ vec2 q=abs(p)-vec2(.36+.07*wt,.5*asp-.14+.05*wt); D=length(max(q,0.))+min(max(q.x,q.y),0.)-.03; }
  else if(id>18.5) D=min(box(p,vec2(.37,.5*asp-.10)),box(p,vec2(.085,.21)))-w*.95;
  else if(id>17.5) D=length(p)-(lv>1.5?.25+.215*wt:.345);
  else if(id>16.5) D=abs(length(p)-.29-.06*wt)-w*1.15;
  float ink=id>.5?1.-smoothstep(-aa,aa,D):0., halo=id>.5?exp(-max(D,0.)*7.)*.10:0.;
  // signals run along the lines
  float run=0.; if(uPulse>.01&&id>.5&&id<16.5){ float a=fract(c.x*.031-uTime*.55*(.6+r2*0.)+h1(vec2(c.y,2.))*7.), v=fract(c.y*.043+uTime*.6+h1(vec2(c.x,9.))*7.); int b=int(id); run=((b&5)>0?smoothstep(.93,1.,a):0.)+((b&10)>0?smoothstep(.93,1.,v):0.); }
  vec3 col=t.rgb*(ink*(1.+run*1.3*uPulse)+halo)+vec3(.45,.88,1.)*run*ink*.30*uPulse+glow; gl_FragColor=vec4(min(col,vec3(1.)),clamp(max(col.g,col.b)*1.1,0.,1.)); }