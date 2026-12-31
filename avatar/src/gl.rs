//! A hidden OpenGL 3.3 context and thin helpers. Nothing is ever shown from here: every frame is drawn off screen and read back.
use std::{collections::HashMap, ffi::{c_void, CString}, mem::transmute, ptr::null_mut};
use windows_sys::Win32::{Foundation::*, Graphics::{Gdi::*, OpenGL::*}, System::LibraryLoader::*, UI::WindowsAndMessaging::*};

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

macro_rules! gl_fns { ($($n:ident($($a:ident: $t:ty),*) $(-> $r:ty)?;)*) => {
    #[allow(non_snake_case)] pub struct Gl { $($n: unsafe extern "system" fn($($t),*) $(-> $r)?),* }
    #[allow(non_snake_case, clippy::too_many_arguments)] impl Gl {
        unsafe fn load(lib: HMODULE) -> Result<Gl, String> { Ok(Gl { $($n: transmute::<*const c_void, unsafe extern "system" fn($($t),*) $(-> $r)?>(address(lib, concat!("gl", stringify!($n), "\0"))?)),* }) }
        $(pub fn $n(&self, $($a: $t),*) $(-> $r)? { unsafe { (self.$n)($($a),*) } })*
    }
} }
type P = *const c_void;
gl_fns! {
    ActiveTexture(u: u32); AttachShader(p: u32, s: u32); BindAttribLocation(p: u32, i: u32, n: *const u8); BindBuffer(t: u32, b: u32); BindFramebuffer(t: u32, f: u32); BindRenderbuffer(t: u32, r: u32); BindTexture(t: u32, x: u32); BindVertexArray(v: u32);
    BlendFunc(s: u32, d: u32); BlitFramebuffer(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32, m: u32, i: u32); BufferData(t: u32, n: isize, p: P, u: u32); BufferSubData(t: u32, o: isize, n: isize, p: P);
    CheckFramebufferStatus(t: u32) -> u32; Clear(m: u32); ClearColor(r: f32, g: f32, b: f32, a: f32); CompileShader(s: u32); CreateProgram() -> u32; CreateShader(t: u32) -> u32; CullFace(m: u32);
    DeleteFramebuffers(n: i32, p: *const u32); DeleteRenderbuffers(n: i32, p: *const u32); DeleteTextures(n: i32, p: *const u32); DepthMask(b: u8); Disable(c: u32); DrawArrays(m: u32, f: i32, n: i32); DrawElements(m: u32, n: i32, t: u32, o: P);
    Enable(c: u32); EnableVertexAttribArray(i: u32); FramebufferRenderbuffer(t: u32, a: u32, r: u32, b: u32); FramebufferTexture2D(t: u32, a: u32, x: u32, i: u32, l: i32);
    GenBuffers(n: i32, p: *mut u32); GenFramebuffers(n: i32, p: *mut u32); GenRenderbuffers(n: i32, p: *mut u32); GenTextures(n: i32, p: *mut u32); GenVertexArrays(n: i32, p: *mut u32); GenerateMipmap(t: u32);
    GetActiveUniform(p: u32, i: u32, n: i32, l: *mut i32, s: *mut i32, t: *mut u32, c: *mut u8); GetAttribLocation(p: u32, n: *const u8) -> i32; GetError() -> u32; GetProgramInfoLog(p: u32, n: i32, l: *mut i32, c: *mut u8); GetProgramiv(p: u32, e: u32, v: *mut i32);
    GetShaderInfoLog(s: u32, n: i32, l: *mut i32, c: *mut u8); GetShaderiv(s: u32, e: u32, v: *mut i32); GetString(e: u32) -> *const u8; GetUniformLocation(p: u32, n: *const u8) -> i32; LinkProgram(p: u32);
    MapBufferRange(t: u32, o: isize, n: isize, a: u32) -> *mut c_void; PixelStorei(e: u32, v: i32); ReadPixels(x: i32, y: i32, w: i32, h: i32, f: u32, t: u32, p: *mut c_void); RenderbufferStorageMultisample(t: u32, s: i32, f: u32, w: i32, h: i32);
    ShaderSource(s: u32, n: i32, p: *const *const u8, l: *const i32); TexImage2D(t: u32, l: i32, i: i32, w: i32, h: i32, b: i32, f: u32, y: u32, p: P); TexImage3D(t: u32, l: i32, i: i32, w: i32, h: i32, d: i32, b: i32, f: u32, y: u32, p: P);
    TexParameteri(t: u32, n: u32, v: i32); TexSubImage2D(t: u32, l: i32, x: i32, y: i32, w: i32, h: i32, f: u32, y2: u32, p: P);
    Uniform1fv(l: i32, n: i32, v: *const f32); Uniform2fv(l: i32, n: i32, v: *const f32); Uniform3fv(l: i32, n: i32, v: *const f32); Uniform4fv(l: i32, n: i32, v: *const f32); UniformMatrix4fv(l: i32, n: i32, t: u8, v: *const f32); Uniform1i(l: i32, v: i32);
    UnmapBuffer(t: u32) -> u8; UseProgram(p: u32); VertexAttribPointer(i: u32, n: i32, t: u32, z: u8, s: i32, o: P); Viewport(x: i32, y: i32, w: i32, h: i32);
}
pub const TEX2: u32 = 0x0DE1; pub const TEX3: u32 = 0x806F; pub const FLOAT: u32 = 0x1406; pub const UBYTE: u32 = 0x1401; pub const RGBA: u32 = 0x1908; pub const BGRA: u32 = 0x80E1; pub const RED: u32 = 0x1903; pub const RGB: u32 = 0x1907;
pub const RGBA8: u32 = 0x8058; pub const RGB8: u32 = 0x8051; pub const R8: u32 = 0x8229; pub const RGBA32F: u32 = 0x8814; pub const DEPTH24: u32 = 0x81A6; pub const NEAREST: i32 = 0x2600; pub const LINEAR: i32 = 0x2601; pub const MIPS: i32 = 0x2703; pub const CLAMP: i32 = 0x812F; pub const REPEAT: i32 = 0x2901;
pub const FB: u32 = 0x8D40; pub const FB_READ: u32 = 0x8CA8; pub const FB_DRAW: u32 = 0x8CA9; pub const COLOR0: u32 = 0x8CE0; pub const DEPTH_AT: u32 = 0x8D00; pub const RB: u32 = 0x8D41; pub const COLOR_BIT: u32 = 0x4000; pub const DEPTH_BIT: u32 = 0x100;
pub const DEPTH: u32 = 0x0B71; pub const CULL: u32 = 0x0B44; pub const BLEND: u32 = 0x0BE2; pub const TRIS: u32 = 4; pub const POINTS: u32 = 0; pub const ARRAY: u32 = 0x8892; pub const ELEMENTS: u32 = 0x8893; pub const PACK: u32 = 0x88EB; pub const STATIC: u32 = 0x88E4; pub const STREAM: u32 = 0x88E0; pub const STREAM_READ: u32 = 0x88E1;

unsafe fn address(lib: HMODULE, name: &str) -> Result<*const c_void, String> {
    if let Some(p) = wglGetProcAddress(name.as_ptr()) { let a = p as usize; if a > 3 && a != usize::MAX { return Ok(a as *const c_void); } }
    GetProcAddress(lib, name.as_ptr()).map(|p| p as *const c_void).ok_or_else(|| format!("the graphics driver has no {}", name.trim_end_matches('\0')))
}

/// opens the hidden context on this thread
pub fn open() -> Result<Gl, String> {
    unsafe {
        let hi = GetModuleHandleW(null_mut()); let class = wide("AsciiAvatarGl");
        RegisterClassW(&WNDCLASSW { style: CS_OWNDC, lpfnWndProc: Some(DefWindowProcW), hInstance: hi, lpszClassName: class.as_ptr(), ..std::mem::zeroed() });
        let w = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), WS_OVERLAPPED, 0, 0, 8, 8, null_mut(), null_mut(), hi, null_mut()); if w.is_null() { return Err("no window for graphics".into()); }
        let dc = GetDC(w); let pfd = PIXELFORMATDESCRIPTOR { nSize: std::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16, nVersion: 1, dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL, iPixelType: PFD_TYPE_RGBA, cColorBits: 32, ..std::mem::zeroed() };
        if SetPixelFormat(dc, ChoosePixelFormat(dc, &pfd), &pfd) == 0 { return Err("no OpenGL pixel format".into()); }
        let first = wglCreateContext(dc); if first.is_null() || wglMakeCurrent(dc, first) == 0 { return Err("OpenGL would not start".into()); }
        let lib = LoadLibraryW(wide("opengl32.dll").as_ptr());
        type Make = unsafe extern "system" fn(HDC, HGLRC, *const i32) -> HGLRC;
        let make: Make = transmute(address(lib, "wglCreateContextAttribsARB\0")?);
        let c = make(dc, null_mut(), [0x2091, 3, 0x2092, 3, 0x9126, 1, 0].as_ptr()); if c.is_null() { return Err("this PC's graphics driver has no OpenGL 3.3".into()); }
        wglMakeCurrent(dc, c); wglDeleteContext(first); Gl::load(lib)
    }
}

/* ---- shared values: one table for every shader, as in the studio version ---- */
pub enum Val { N(Vec<f32>), T(u32, u32) }
#[derive(Default)] pub struct Vals(pub HashMap<&'static str, Val>);
impl Vals {
    pub fn set(&mut self, k: &'static str, v: &[f32]) { if let Some(Val::N(a)) = self.0.get_mut(k) { a.clear(); a.extend_from_slice(v); } else { self.0.insert(k, Val::N(v.to_vec())); } }
    pub fn f(&mut self, k: &'static str, v: f64) { self.set(k, &[v as f32]); }
    pub fn tex(&mut self, k: &'static str, target: u32, id: u32) { self.0.insert(k, Val::T(target, id)); }
}

pub struct Prog { pub id: u32, uni: Vec<(String, i32, i32, u32)> }
impl Prog {
    pub fn new(g: &Gl, name: &str, vs: &str, fs: &str) -> Result<Prog, String> {
        let make = |kind: u32, head: &str, body: &str| -> Result<u32, String> {
            let s = g.CreateShader(kind); let src = format!("#version 330 core\n#define texture2D texture\n{head}\n{body}"); let p = src.as_ptr(); let n = src.len() as i32; g.ShaderSource(s, 1, &p, &n); g.CompileShader(s);
            let mut ok = 0; g.GetShaderiv(s, 0x8B81, &mut ok); if ok == 0 { let mut b = vec![0u8; 4096]; let mut l = 0; g.GetShaderInfoLog(s, 4096, &mut l, b.as_mut_ptr()); return Err(format!("{name}: {}", String::from_utf8_lossy(&b[..l as usize]))); } Ok(s)
        };
        let v = make(0x8B31, "#define attribute in\n#define varying out\nin vec3 position, normal; in vec2 uv; uniform mat4 modelMatrix, viewMatrix, projectionMatrix;", vs)?;
        let f = make(0x8B30, "#define varying in\nout vec4 outColour;\n#define gl_FragColor outColour\nuniform vec3 cameraPosition;", fs)?;
        let id = g.CreateProgram(); g.AttachShader(id, v); g.AttachShader(id, f); g.BindAttribLocation(id, 0, "position\0".as_ptr()); g.BindAttribLocation(id, 1, "uv\0".as_ptr()); g.LinkProgram(id); let mut ok = 0; g.GetProgramiv(id, 0x8B82, &mut ok);
        if ok == 0 { let mut b = vec![0u8; 4096]; let mut l = 0; g.GetProgramInfoLog(id, 4096, &mut l, b.as_mut_ptr()); return Err(format!("{name}: {}", String::from_utf8_lossy(&b[..l as usize]))); }
        let mut n = 0; g.GetProgramiv(id, 0x8B86, &mut n); let mut uni = vec![];
        for i in 0..n as u32 { let (mut l, mut size, mut t, mut b) = (0, 0, 0, [0u8; 64]); g.GetActiveUniform(id, i, 64, &mut l, &mut size, &mut t, b.as_mut_ptr()); let loc = g.GetUniformLocation(id, b.as_ptr()); uni.push((String::from_utf8_lossy(&b[..l as usize]).trim_end_matches("[0]").to_string(), loc, size, t)); }
        Ok(Prog { id, uni })
    }
    /// use this program and hand it every value it knows by name
    pub fn go(&self, g: &Gl, vals: &Vals) {
        g.UseProgram(self.id); let mut unit = 0;
        for (name, loc, size, t) in &self.uni {
            match vals.0.get(name.as_str()) {
                Some(Val::T(target, id)) => { g.ActiveTexture(0x84C0 + unit); g.BindTexture(*target, *id); g.Uniform1i(*loc, unit as i32); unit += 1; }
                Some(Val::N(v)) => {
                    let k = match *t { 0x1406 => 1, 0x8B50 => 2, 0x8B51 => 3, 0x8B52 => 4, 0x8B5C => 16, _ => continue }; let n = (*size).min((v.len() / k) as i32); let p = v.as_ptr();
                    match k { 1 => g.Uniform1fv(*loc, n, p), 2 => g.Uniform2fv(*loc, n, p), 3 => g.Uniform3fv(*loc, n, p), 4 => g.Uniform4fv(*loc, n, p), _ => g.UniformMatrix4fv(*loc, n, 0, p) }
                }
                None => {}
            }
        }
    }
    pub fn unknown(&self, vals: &Vals) -> Vec<&str> { self.uni.iter().filter(|u| u.1 >= 0 && !vals.0.contains_key(u.0.as_str())).map(|u| u.0.as_str()).collect() }
}

/* ---- meshes, textures, targets ---- */
pub struct Mesh { pub vao: u32, pub n: i32, pub vbo: Vec<u32> }
pub fn mesh(g: &Gl, p: &Prog, parts: &[(&str, usize, &[f32])], index: &[u32]) -> Mesh {
    let mut vao = 0; g.GenVertexArrays(1, &mut vao); g.BindVertexArray(vao); let mut vbo = vec![];
    for (name, k, data) in parts {
        let mut b = 0; g.GenBuffers(1, &mut b); g.BindBuffer(ARRAY, b); g.BufferData(ARRAY, (data.len() * 4) as isize, data.as_ptr().cast(), STATIC); vbo.push(b);
        let c = CString::new(*name).unwrap(); let at = g.GetAttribLocation(p.id, c.as_ptr().cast()); if at >= 0 { g.EnableVertexAttribArray(at as u32); g.VertexAttribPointer(at as u32, *k as i32, FLOAT, 0, 0, null_mut()); }
    }
    if !index.is_empty() { let mut b = 0; g.GenBuffers(1, &mut b); g.BindBuffer(ELEMENTS, b); g.BufferData(ELEMENTS, (index.len() * 4) as isize, index.as_ptr().cast(), STATIC); }
    g.BindVertexArray(0); Mesh { vao, n: index.len() as i32, vbo }
}
impl Mesh { pub fn draw(&self, g: &Gl, n: i32) { g.BindVertexArray(self.vao); g.DrawElements(TRIS, n, 0x1405, null_mut()); } }

#[allow(clippy::too_many_arguments)]
pub fn texture(g: &Gl, w: i32, h: i32, inner: u32, format: u32, kind: u32, data: *const c_void, min: i32, mag: i32, wrap: i32) -> u32 {
    let mut t = 0; g.GenTextures(1, &mut t); g.BindTexture(TEX2, t); g.PixelStorei(0x0CF5, 1); g.TexImage2D(TEX2, 0, inner as i32, w, h, 0, format, kind, data);
    for (k, v) in [(0x2801, min), (0x2800, mag), (0x2802, wrap), (0x2803, wrap)] { g.TexParameteri(TEX2, k, v); } if min == MIPS { g.GenerateMipmap(TEX2); } t
}
#[derive(Default, Clone, Copy)] pub struct Target { pub fb: u32, pub tex: u32, pub w: i32, pub h: i32 }
impl Target {
    pub fn new(g: &Gl, w: i32, h: i32, filter: i32) -> Target { let tex = texture(g, w, h, RGBA8, RGBA, UBYTE, null_mut(), filter, filter, CLAMP); let mut fb = 0; g.GenFramebuffers(1, &mut fb); g.BindFramebuffer(FB, fb); g.FramebufferTexture2D(FB, COLOR0, TEX2, tex, 0); g.ClearColor(0., 0., 0., 0.); g.Clear(COLOR_BIT); Target { fb, tex, w, h } }
    pub fn drop(&self, g: &Gl) { if self.fb != 0 { g.DeleteFramebuffers(1, &self.fb); g.DeleteTextures(1, &self.tex); } }
    pub fn on(&self, g: &Gl) { g.BindFramebuffer(FB, self.fb); g.Viewport(0, 0, self.w, self.h); }
}
