
precision highp float; precision highp sampler2D; precision highp sampler3D;
attribute vec4 card, link, info; uniform sampler2D tG, tO, tL; uniform sampler3D tSdf; uniform vec3 uSdfO; uniform vec4 uSdfN; uniform float uDrag; uniform mat4 uHead, uHeadInv; uniform vec3 uKnot; uniform float uNodes;
varying vec2 vUv; varying vec3 vT, vN, vW; varying vec4 vC; varying vec2 vL; varying float vZ, vLen, vRow;
void cr(sampler2D s, int row, float t, out vec3 p, out vec3 d){ int n=int(uNodes)-1, a=min(int(t),n-1); float f=t-float(a);
  vec3 p0=texelFetch(s,ivec2(max(a-1,0),row),0).xyz, p1=texelFetch(s,ivec2(a,row),0).xyz, p2=texelFetch(s,ivec2(a+1,row),0).xyz, p3=texelFetch(s,ivec2(min(a+2,n),row),0).xyz;
  vec3 c1=p2-p0, c2=2.*p0-5.*p1+4.*p2-p3, c3=-p0+3.*p1-3.*p2+p3; p=.5*(2.*p1+f*(c1+f*(c2+f*c3))); d=.5*(c1+f*(2.*c2+3.*f*c3)); }
float body(vec3 q){ vec3 c=(vec3(abs(q.x),q.yz)-uSdfO)/uSdfN.w; if(c.y<0.||c.z<0.||c.x>uSdfN.x-1.||c.y>uSdfN.y-1.||c.z>uSdfN.z-1.) return 9.; return (texture(tSdf,(c.zyx+.5)/uSdfN.zyx).r*255.-128.)/10.; }
void main(){ vec3 a,b,o,da,db,dd; int id=int(card.x+.5); float t=card.y, u=t/(uNodes-1.); mat3 H=mat3(uHead);
  cr(tG,int(link.x+.5),t,a,da); cr(tG,int(link.y+.5),t,b,db); cr(tO,id,t,o,dd);
  float dg=uDrag*info.w*smoothstep(.35,.85,u); vec3 p=mix(a,b,link.z)+mix(H*o,o,dg), T=normalize(mix(da,db,link.z)+mix(H*dd,dd,dg)+vec3(1e-5));
  if(p.y<-6.){ float m=.16+.10*info.y, d=body(p); if(d<m) p+=normalize(vec3(body(p+vec3(.9,0.,0.))-d,body(p+vec3(0.,.9,0.))-d,body(p+vec3(0.,0.,.9))-d)+1e-5)*(m-d); }      // every strip rests on the body, not just the guides
  vec3 q=(uHeadInv*vec4(p,1.)).xyz; vec3 n=info.z>2.5?normalize(q-uKnot):normalize(vec3(q.x,(q.y-5.2)*mix(.16,1.,smoothstep(3.1,7.5,q.y)),q.z+5.2)); n=H*n;
  vec3 B=normalize(cross(T,n)); n=cross(B,T);
  float w=info.x*mix(.62,1.,smoothstep(0.,.16,u))*mix(1.,info.z>.5?.35:.62,smoothstep(.55,1.,u));
  p+=B*card.z*w*.5-n*card.z*card.z*w*.08; vT=T; vN=normalize(n+B*card.z*.26);
  int i0=min(int(t),int(uNodes)-2); vL=mix(texelFetch(tL,ivec2(i0,id),0).xy,texelFetch(tL,ivec2(i0+1,id),0).xy,t-float(i0));
  vUv=vec2((card.w+.5+card.z*.485)/8.,u); vC=vec4(link.w,info.y,info.z,u); vLen=info.w; vRow=link.x+link.z;
  mat3 M=mat3(modelMatrix); vT=M*vT; vN=M*vN; vec4 W=modelMatrix*vec4(p,1.); vW=W.xyz; vec4 v=viewMatrix*W; vZ=v.z; gl_Position=projectionMatrix*v; }