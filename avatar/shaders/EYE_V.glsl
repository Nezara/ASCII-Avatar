//#include RIG

uniform float uEyeK, uEyeB; uniform vec3 uKeyF; attribute float eye; varying vec3 vQ, vW, vN; varying float vS, vZ, vSun;
void main(){ vec3 q=position; vQ=q; vS=eye; vSun=mix(.50,1.,smoothstep(-.12,.72,dot(mat3(modelMatrix)*mat3(uHead)*vec3(eye*.55,0.,.83),uKeyF))); q.z-=uEyeB*smoothstep(1.05,1.6,abs(q.x)); vec3 c=uEyeC*vec3(eye,1.,1.); vec3 p=rotY(q*uEyeK*uWide,uEyeYaw*eye)+c; vec3 n=rotY(normalize(q*vec3(.5,1.,1.)),uEyeYaw*eye);
  p=(uHead*vec4(mix(vec3(0.,-6.2,-5.6),p,uHS),1.)).xyz; n=mat3(uHead)*n; vec4 w=modelMatrix*vec4(p,1.); vW=w.xyz; vN=mat3(modelMatrix)*n; vec4 v=viewMatrix*w; vZ=v.z; gl_Position=projectionMatrix*v; }