precision highp float; uniform sampler2D tGlyph; uniform float uAmt; varying float vA, vG, vB; 
//#include MASK
 void main(){ vec2 g=vec2(mod(vG,8.),floor(vG/8.)), q=gl_PointCoord; float a=texture2D(tGlyph,vec2((g.x+q.x)/8.,1.-(g.y+q.y)/4.)).r*vA*uAmt*clear(vB); gl_FragColor=ink(vec3(.42,.80,1.),a,0.); }