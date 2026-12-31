//#include HASH
uniform sampler2D tScene; void main(){ ivec2 b=ivec2(gl_FragCoord.xy)*ivec2(2,3); vec4 s=vec4(0.); for(int i=0;i<6;i++) s+=texelFetch(tScene,b+ivec2(i%2,i/2),0); gl_FragColor=s/6.; }