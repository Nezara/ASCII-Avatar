precision highp float; uniform sampler2D tCode, tLabel; varying vec4 vC; varying vec2 vUv, vK; 
//#include MASK

float box(vec2 p, float b){ vec2 q=abs(p)-b; return length(max(q,0.))+min(max(q.x,q.y),0.); }
void main(){ float k=vK.x, a=0.; vec2 p=vUv*2.-1.;
  if(k<.5) a=exp(-p.y*p.y*5.)*.75+exp(-p.y*p.y*60.)*.7; else if(k<1.5) a=texture2D(tCode,vUv).r; else if(k<2.5) a=texture2D(tLabel,vUv).r;
  else if(k>5.5&&k<6.5) a=exp(-dot(p,p)*4.5)*step(dot(p,p),1.); else { float w=fwidth(p.x)*1.2, d=box(p,k>6.5?.86:.62), e=abs(d)-(k>6.5?.02:.07); a=1.-smoothstep(0.,w,e); float c=box(p,.24); if(k>3.5&&k<4.5) a=max(a,1.-smoothstep(0.,w,c)); else if(k>4.5&&k<5.5) a=max(a,(1.-smoothstep(0.,w,min(abs(p.x-p.y),abs(p.x+p.y))-.12))*step(d,0.)); }
  gl_FragColor=ink(vC.rgb,vC.a*a*clear(vK.y),step(5.5,k)*step(k,6.5)); }