//! Her: the sculpt, its bones, and the passes that turn it into linked circuit-like characters.
//! The shaders are the studio version's own files; only a shadow under a hushing finger and the colours of the dome were added. Only the paths the character print needs are kept alive.
use crate::{gl::*, hair::*, math::*};
use base64::Engine;
use serde_json::Value;
use std::ptr::null_mut;

macro_rules! sh { ($n:literal) => { include_str!(concat!("../shaders/", $n, ".glsl")) } }
fn b64(v: &Value) -> Vec<u8> { base64::engine::general_purpose::STANDARD.decode(v.as_str().unwrap_or("")).expect("model data") }
fn i16s(v: &Value, k: f64) -> Vec<f32> { b64(v).chunks_exact(2).map(|b| (i16::from_le_bytes([b[0], b[1]]) as f64 / k) as f32).collect() }
fn i8s(v: &Value, k: f64) -> Vec<f32> { b64(v).iter().map(|&b| (b as i8 as f64 / k) as f32).collect() }
fn u8s(v: &Value, k: f32) -> Vec<f32> { b64(v).iter().map(|&b| b as f32 / k).collect() }
fn u16s(v: &Value) -> Vec<u32> { b64(v).chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]) as u32).collect() }
fn num(v: &Value) -> f64 { v.as_f64().unwrap_or(0.) }
fn list(v: &Value) -> Vec<f64> { v.as_array().map(|a| a.iter().map(num).collect()).unwrap_or_default() }
fn vec3(v: &Value) -> V3 { v3(num(&v[0]), num(&v[1]), num(&v[2])) }
fn five(v: &Value) -> [f64; 5] { let l = list(v); [l[0], l[1], l[2], l[3], l[4]] }
fn parse(b: &[u8]) -> Value { serde_json::from_slice(b).expect("model file") }

/// where one foot is to be: set by the walk, reached by the leg
#[derive(Clone, Copy, Default)] pub struct Foot { pub at: V3, pub pitch: f64, pub toe: f64, pub yaw: f64, pub knee: f64 }

#[derive(Default)] pub struct Camera { pub pos: V3, pub fov: f64, pub aspect: f64 }

pub struct Avatar {
    pub g: Gl, pub u: Vals, p: Vec<Prog>, skin: Mesh, eyes: Mesh, lashes: Mesh, liner: Mesh, body: Mesh, hair: Mesh, quad: u32,
    pub joints: Vec<V3>, parents: Vec<i32>, pub floor: f64, pub bones: Vec<M4>, pub rot: Vec<V3>, pub ball: f64, pub heel: f64, pub toe_h: f64, pub shrug: f64,
    pub strands: Strands, guides: Vec<f32>, guide_tex: u32, pub head: M4, back: V3, tilt: f64, pub faces: Vec<String>, pub smile: [f64; 2], pub pupil: f64, pub eye_lids: [f64; 4],
    pub root: V3, pub root_yaw: f64, pub cam: Camera, pub near: f64,
    pub cols: i32, pub rows: i32, pub w: i32, pub h: i32, ms: [u32; 3], scene: Target, pub avg: Target, cell: [Target; 2], glow: [Target; 2], mean: [Target; 2], flip: usize, pub out: Target, pbo: [u32; 2], pbo_n: usize, frames: u64,
    pub glitch: f64, pub pulse: f64, pub dis: f64, pub rain: f64, pub route: f64, pub time: f64, pub backing: f64, pub glow_amt: f64,
}

/// how far her head goes back and up at full length, cm, and how far her chin comes down
const CARRY: [f64; 3] = [3., 0.4, 0.];
impl Avatar {
    pub fn new() -> Result<Avatar, String> {
        let g = open()?; let mut u = Vals::default(); let d = parse(include_bytes!("../assets/head3.json")); let b = parse(include_bytes!("../assets/body3.json")); let h = parse(include_bytes!("../assets/hair-tied3.json"));
        let faces = d["faces"].as_array().unwrap(); let count = num(&d["count"]) as usize; let (nf, fh) = (faces.len(), count.div_ceil(512));
        // the print never uses the smooth-shaded path, so it is compiled out
        let fixed = |s: &str| -> String { let mut s = s.replace("//#include LIGHT", sh!("LIGHT")).replace("//#include RIG", sh!("RIG")).replace("//#include HASH", sh!("HASH")).replace("//#include MASK", sh!("MASK")); let mut head = String::new(); for (k, v) in [("uFine", "0."), ("uMode", "1.")] { if s.contains(k) { s = s.replacen(k, &format!("{k}Was"), 1); head += &format!("#define {k} {v}\n"); } } head + &s };
        let face_def = format!("#define FACES {nf}\n#define FACEH {fh}\n");
        let print = fixed(sh!("PRINT_F")).replace("uniform sampler2D tCell", "uniform sampler2D tMask; uniform float uBack; uniform sampler2D tCell").replace("clamp(max(col.g,col.b)*1.1,0.,1.)", "max(clamp(max(col.g,col.b)*1.1,0.,1.),uBack*smoothstep(.06,.40,texture(tMask,vUv).a)*(1.-uDis))");      // a dark backing behind her, so she reads on a bright desktop
        let mut p = vec![];
        for (n, v, f) in [("skin", face_def + &fixed(sh!("SKIN_V")), fixed(sh!("SKIN_F"))), ("eyes", fixed(sh!("EYE_V")), fixed(sh!("EYE_F"))), ("lashes", fixed(sh!("LASH_V")), fixed(sh!("LASH_F"))), ("body", fixed(sh!("BODY_V")), fixed(sh!("BODY_F"))), ("hair", fixed(sh!("HAIR_V")), fixed(sh!("HAIR_F"))),
            ("average", quad_v(), fixed(sh!("AVG_F"))), ("glyphs", quad_v(), fixed(sh!("GLYPH_F"))), ("blur", quad_v(), fixed(sh!("BLUR_F"))), ("print", quad_v(), print)] { p.push(Prog::new(&g, n, &v, &f)?); }

        /* head */
        let e = &d["eye"]; let r = num(&e["R"]); let (up, lo) = (list(&e["up"]), list(&e["lo"])); let f32s = |v: &[f64]| v.iter().map(|&x| x as f32).collect::<Vec<_>>();
        for (k, v) in [("uHS", 1.), ("uWide", 1.), ("uEyeB", 0.), ("uEyeR", r), ("uLashK", 9.), ("uEyeK", 1.), ("uOne", 0.1), ("uShadow", 0.5), ("uLips", 0.4), ("uEar", 0.), ("uSeam", num(&b["seam"])), ("uEyeYaw", num(&e["yaw"]).to_radians()), ("uPlum", 0.), ("uRoot", num(&h["root"])), ("uLoose", 1.), ("uInk", num(&h["ink"])), ("uSheen", num(&h["sheen"])), ("uDrag", 1.), ("uNodes", num(&h["nodes"])), ("uGain", 0.8), ("uLocal", 0.45), ("uHot", 0.86)] { u.f(k, v); }
        for (k, v) in [("uGlint", &[-0.37f32, 0.16, 0.135, 0.145][..]), ("uEyeX", &[-2., 2., 0.93, 0.]), ("uJawL", &[-6.6, -0.5, 1.]), ("uEye", &[0.20, 0.74, 1.25]), ("uKnee", &[0.82, 0.6, 0.08]), ("uKnot", &[0., 6., -18.]), ("uCut", &[0.30, 2.]), ("uFade", &[-2., -1.])] { u.set(k, v); }
        // the lamps, set harder for the print than for the sculpt view
        for (k, v, m) in [("uKeyC", v3(0.88, 0.95, 0.92), 0.98), ("uRimC", v3(0.26, 0.92, 0.84), 1.25), ("uFillC", v3(0.115, 0.070, 0.125), 0.85), ("uSky", v3(0.105, 0.155, 0.165), 0.62), ("uGround", v3(0.085, 0.050, 0.072), 0.55), ("uRim", v3(-0.70, 0.52, -0.62).norm(), 1.), ("uFill", v3(0.85, -0.05, 0.45).norm(), 1.)] { u.set(k, &(v * m).f()); }
        u.set("uEyeC", &vec3(&e["c"]).f()); u.set("uJawC", &vec3(&d["jaw"]).f()); u.set("uUp", &f32s(&up)); u.set("uLo", &f32s(&lo)); let iris = [num(&e["iris"]), num(&e["aim"]), num(&e["aimy"])]; u.set("uIris", &f32s(&iris));
        let poly = |c: &[f64], x: f64| c[0] + x * (c[1] + x * (c[2] + x * c[3])); let (pu, pl) = (poly(&up, iris[1]), poly(&lo, iris[1])); let eye_lids = [pu, 0.76 * (pu - pl), (iris[0] / r).asin(), iris[2] / r];
        let mut fd = vec![128u8; 512 * fh * 2 * nf * 4]; let mut names = vec![]; let mut fs = vec![];
        for (k, f) in faces.iter().enumerate() { let id = u16s(&f["i"]); let dv = b64(&f["d"]); names.push(f["n"].as_str().unwrap().to_string()); fs.push((1. / num(&f["s"])) as f32); for (j, v) in id.iter().enumerate() { for c in 0..6 { fd[(k * 2 * fh * 512 + if c > 2 { fh * 512 } else { 0 } + *v as usize) * 4 + c % 3] = (dv[j * 6 + c] as i8 as i32 + 128) as u8; } } }
        u.set("uFaceS", &fs); let t = texture(&g, 512, (fh * 2 * nf) as i32, RGBA8, RGBA, UBYTE, fd.as_ptr().cast(), NEAREST, NEAREST, CLAMP); u.tex("tFace", TEX2, t);
        { let mut j = zune_jpeg::JpegDecoder::new(&include_bytes!("../assets/skin3.jpg")[..]); let px = j.decode().map_err(|e| format!("skin: {e:?}"))?; let i = j.info().unwrap(); let (w, hh) = (i.width as usize, i.height as usize); let flip: Vec<u8> = px.chunks_exact(w * 3).rev().flatten().copied().collect(); let t = texture(&g, w as i32, hh as i32, RGB8, RGB, UBYTE, flip.as_ptr().cast(), MIPS, LINEAR, CLAMP); u.tex("tSkin", TEX2, t); u.tex("tSuit", TEX2, t); }
        let mut misc = i8s(&d["misc"], num(&d["miscScale"])); { let l = i16s(&h["skinLight"], 30000.); let n = l.len() / 2; let like = num(&d["like"]) as usize; for i in 0..count { let j = if i < n { i } else { like }; misc[i * 4 + 2] = l[j * 2]; misc[i * 4 + 3] = l[j * 2 + 1]; } }
        let skin = mesh(&g, &p[0], &[("position", 3, &i16s(&d["pos"], num(&d["posScale"]))), ("uv", 2, &i16s(&d["uv"], num(&d["uvScale"]))), ("rig", 4, &i8s(&d["rig"], num(&d["rigScale"]))), ("misc", 4, &misc), ("was", 3, &i8s(&d["was"], num(&d["wasScale"]))), ("normal", 3, &i16s(&d["nor"], 30000.))], &u16s(&d["indexLow"]));
        let (mut ep, mut es, mut ei) = (vec![], vec![], vec![]); let (nx, na) = (28u32, 22u32); let ea = num(&e["A"]);
        for s in [-1f32, 1.] { let o = es.len() as u32; for j in 0..=na { for i in 0..=nx { let x = lerp(-1.74, 1.74, i as f64 / nx as f64); let a = lerp(-1.05, 1.05, j as f64 / na as f64); let q = r * (1. - (x / ea).powi(2)).max(0.03).sqrt(); ep.extend([x as f32, (q * a.sin()) as f32, (q * a.cos()) as f32]); es.push(s); if i < nx && j < na { let k = o + j * (nx + 1) + i; ei.extend([k, k + 1, k + nx + 1, k + 1, k + nx + 2, k + nx + 1]); } } } }
        let eyes = mesh(&g, &p[1], &[("position", 3, &ep), ("eye", 1, &es)], &ei);
        let lash: Vec<Vec<f64>> = d["lash"].as_array().unwrap().iter().map(|l| l.as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(if v.as_bool() == Some(true) { 1. } else { 0. })).collect()).collect();
        let (mut lp, mut lr, mut lt, mut li) = (vec![], vec![], vec![], vec![]); let fract = |x: f64| x.rem_euclid(1.);
        for l in &lash {
            let (x, y, z, la, k, up, s) = (l[0], l[1], l[2], l[3], l[7], l[8] != 0., l[9]); let out = v3(l[4], 0., l[6]).norm(); let half = fract(y * 57.3 + x * 13.1) - 0.5; let fan = if up { (k - 0.30) * 1.05 } else { (k - 0.4) * 0.7 } + half * if up { 0.42 } else { 0.3 };
            let o = lt.len() as u32; let w = if up { 0.032 } else { 0.014 }; let dir = (out * 0.8 + v3(s * fan, 0., 0.)).norm(); let sd = v3(dir.z, 0., -dir.x); let curl = &d["curl"][if up { "up" } else { "lo" }]; let q0 = (k * 8.).min(7.999); let qi = q0 as usize; let f = q0 - qi as f64; let len = 0.86 * (0.74 + 0.36 * fract(x * 91.7));
            for i in 0..=4u32 { let t = i as f64 / 4.; let (a, b) = (vec3(&curl[qi][i as usize]), vec3(&curl[qi + 1][i as usize])); let c = (a + (b - a) * f) * len; let q = v3(x + s * (c.x + half * 0.16 * t), y + c.y, z + c.z); let ww = w * (1. - t * 0.85); let e = v3(q.x - sd.x * ww, q.y + if up { ww } else { 0. }, q.z - sd.z * ww); lp.extend((q + sd * ww).f()); lp.extend(e.f()); for _ in 0..2 { lr.extend([1., 0., la as f32, 0.]); lt.push(t as f32); } if i < 4 { let q = o + i * 2; li.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]); } }
        }
        let lashes = mesh(&g, &p[2], &[("position", 3, &lp), ("rig", 4, &lr), ("t", 1, &lt)], &li);
        let (mut rp, mut rr, mut rt, mut ri) = (vec![], vec![], vec![], vec![]);
        for sd in [-1., 1.] { let mut a: Vec<_> = lash.iter().filter(|q| q[8] != 0. && q[0].signum() == sd).collect(); a.sort_by(|a, b| a[7].total_cmp(&b[7])); for (i, q) in a.iter().enumerate() { let out = v3(q[4], 0., q[6]).norm(); let th = 0.09 + 0.09 * ss(0.30, 1., q[7]); let n = rt.len() as u32; for (o, y) in [(0.03, -0.05), (0.12, th)] { rp.extend([(q[0] + out.x * o) as f32, (q[1] + y) as f32, (q[2] + out.z * o) as f32]); rr.extend([1., 0., q[3] as f32, 0.]); rt.push(if y > 0. { 2f32 } else { 0. }); } if i > 0 { ri.extend([n - 2, n - 1, n, n - 1, n + 1, n]); } } }
        let liner = mesh(&g, &p[2], &[("position", 3, &rp), ("rig", 4, &rr), ("t", 1, &rt)], &ri);

        /* body */
        let bn = num(&b["count"]) as usize; let mut nk = vec![0f32; bn]; for (q, w) in u16s(&b["neck"]["i"]).iter().zip(b64(&b["neck"]["w"])) { nk[*q as usize] = w as f32 / 255.; }
        let body = mesh(&g, &p[3], &[("position", 3, &i16s(&b["pos"], num(&b["posScale"]))), ("normal", 3, &i16s(&b["nor"], 30000.)), ("uv", 2, &i16s(&b["uv"], 30000.)), ("ao", 1, &i16s(&b["ao"], 30000.)), ("bi", 4, &u8s(&b["bi"], 1.)), ("bw", 4, &u8s(&b["bw"], 255.)), ("fg", 4, &u8s(&b["fg"], 1.)), ("nk", 1, &nk)], &u16s(&b["index"]));
        let (mut fj, mut fa) = (vec![], vec![]); for (f, a) in b["fingers"]["j"].as_array().unwrap().iter().zip(b["fingers"]["a"].as_array().unwrap()) { fa.extend(vec3(a).f()); for j in f.as_array().unwrap() { fj.extend(vec3(j).f()); } } u.set("uFj", &fj); u.set("uFa", &fa);
        let joints: Vec<V3> = b["joints"].as_array().unwrap().iter().map(vec3).collect(); let parents = list(&b["parents"]).iter().map(|&p| p as i32).collect(); let floor = num(&b["floor"]);
        let q = &b["sdf"]; let n = list(&q["n"]); let sdf = Sdf { o: vec3(&q["o"]).a(), n: [n[0] as usize, n[1] as usize, n[2] as usize], s: num(&q["s"]), k: num(&q["k"]), d: b64(&q["d"]).iter().map(|&x| x as i8).collect() };
        { let td: Vec<u8> = sdf.d.iter().map(|&v| (v as i32 + 128) as u8).collect(); let mut t = 0; g.GenTextures(1, &mut t); g.BindTexture(TEX3, t); g.PixelStorei(0x0CF5, 1); g.TexImage3D(TEX3, 0, R8 as i32, n[2] as i32, n[1] as i32, n[0] as i32, 0, RED, UBYTE, td.as_ptr().cast()); for (k, v) in [(0x2801, LINEAR), (0x2800, LINEAR), (0x2802, CLAMP), (0x2803, CLAMP), (0x8072, CLAMP)] { g.TexParameteri(TEX3, k, v); } u.tex("tSdf", TEX3, t); u.set("uSdfO", &[sdf.o[0] as f32, sdf.o[1] as f32, sdf.o[2] as f32]); u.set("uSdfN", &[n[0] as f32, n[1] as f32, n[2] as f32, sdf.s as f32]); }

        /* hair */
        let (hn, hg, hc) = (num(&h["nodes"]) as usize, num(&h["guides"]) as usize, num(&h["cards"]) as usize); let hs = num(&h["scale"]); let f64s = |v: Vec<f32>| v.into_iter().map(|x| x as f64).collect::<Vec<_>>();
        let strands = Strands::new(hn, hg, f64s(i16s(&h["guidePos"], hs)), &list(&h["guideStiff"]), list(&h["guideDrag"]), sdf, five(&d["skull"]), five(&d["face"])); let (cp, lt) = (i16s(&h["cardPos"], hs), i16s(&h["light"], num(&h["lightScale"])));
        let info: Vec<Vec<f64>> = h["info"].as_array().unwrap().iter().map(list).collect(); let (mut co, mut cl) = (vec![0f32; hc * hn * 4], vec![0f32; hc * hn * 4]);
        for (c, i) in info.iter().enumerate() { let (ga, gb, w) = (i[0] as usize, i[1] as usize, i[2]); for j in 0..hn { let q = (c * hn + j) * 4; for k in 0..3 { co[q + k] = cp[(c * hn + j) * 3 + k] - lerp(strands.rest[(ga * hn + j) * 3 + k], strands.rest[(gb * hn + j) * 3 + k], w) as f32; } cl[q] = lt[(c * hn + j) * 2]; cl[q + 1] = lt[(c * hn + j) * 2 + 1]; } }
        let float = |d: &[f32], w: usize, h: usize| texture(&g, w as i32, h as i32, RGBA32F, RGBA, FLOAT, d.as_ptr().cast(), NEAREST, NEAREST, CLAMP); let guides = vec![0f32; hg * hn * 4]; let guide_tex = float(&guides, hn, hg); u.tex("tG", TEX2, guide_tex); let t = float(&co, hn, hc); u.tex("tO", TEX2, t); let t = float(&cl, hn, hc); u.tex("tL", TEX2, t);
        let t = texture(&g, 1024, 512, RGBA8, RGBA, UBYTE, painted(1024, 512).as_ptr().cast(), MIPS, LINEAR, CLAMP); u.tex("tHair", TEX2, t);
        let rows = (hn - 1) * 2; let step = num(&h["step"]).max(1.) as usize; let (mut ca, mut ck, mut ci, mut cx) = (vec![], vec![], vec![], vec![]); let mut v = 0u32;
        for (c, i) in info.iter().enumerate() { let i: Vec<f32> = i.iter().map(|&x| x as f32).collect(); let mut r = 0; loop { for s in [-1f32, 1.] { ca.extend([c as f32, r as f32 / 2., s, i[4]]); ck.extend([i[0], i[1], i[2], i[5]]); ci.extend([i[3], i[6], i[7], i[8]]); } if r > 0 { cx.extend([v - 2, v - 1, v, v - 1, v + 1, v]); } v += 2; if r == rows { break; } r = (r + step).min(rows); } }
        let hair = mesh(&g, &p[4], &[("card", 4, &ca), ("link", 4, &ck), ("info", 4, &ci)], &cx);
        let quad = mesh(&g, &p[8], &[("position", 3, &[-1., -1., 0., 3., -1., 0., -1., 3., 0.]), ("uv", 2, &[0., 0., 2., 0., 0., 2.])], &[]).vao;

        let ball = joints[15].z - joints[11].z; let toe_h = joints[15].y - floor; let nj = joints.len();
        let mut a = Avatar { g, u, p, skin, eyes, lashes, liner, body, hair, quad, joints, parents, floor, bones: vec![M4::id(); nj], rot: vec![V3::default(); nj], ball, heel: -4.4, toe_h, shrug: 0., strands, guides, guide_tex, head: M4::id(), back: V3::default(), tilt: 0.12, faces: names, smile: { let s = list(&d["smile"]); [s[0], s[1]] }, pupil: 0.93, eye_lids,
            root: V3::default(), root_yaw: 0., cam: Camera { pos: v3(0., 0., 500.), fov: 22., aspect: 1. }, near: 1., cols: 0, rows: 0, w: 0, h: 0, ms: [0; 3], scene: Target::default(), avg: Target::default(), cell: Default::default(), glow: Default::default(), mean: Default::default(), flip: 0, out: Target::default(), pbo: [0; 2], pbo_n: 0, frames: 0,
            glitch: 0., pulse: 0.5, dis: 0., rain: 0., route: 0.12, time: 0., backing: 0., glow_amt: 1. };
        a.g.GenFramebuffers(1, &mut a.ms[0]); a.g.GenBuffers(2, a.pbo.as_mut_ptr()); a.pose(V3::default(), None); a.set_head(0., 0., 0.); Ok(a)
    }

    /// spine and arms from joint angles; each leg is solved to reach a foot that has already been placed
    pub fn pose(&mut self, mut hip: V3, feet: Option<&[Foot; 2]>) {
        if let Some(feet) = feet {
            self.turn(0, hip); let mut drop = -9f64;      // settle the hips if a leg can't quite reach
            for (i, b) in [9usize, 12].into_iter().enumerate() { let j = &self.joints; let l = ((j[b] - j[b + 1]).len() + (j[b + 1] - j[b + 2]).len()) * 0.998; let h = self.bones[0].point(j[b]); let a = feet[i].at; let r = l * l - (h.x - a.x).powi(2) - (h.z - a.z).powi(2); drop = drop.max(h.y - a.y - r.max(0.).sqrt()); }
            drop = 0.45 * (1. + (drop / 0.45).exp()).ln(); hip.y -= drop.min(6.);
        }
        for i in 0..9 { self.turn(i, hip); }
        let Some(feet) = feet else { for i in 9..17 { self.turn(i, hip); } return; };
        let frame = |d: V3, z: V3| { let y = d.norm(); let q = (z + y * -z.dot(y)).norm(); M4::basis(y.cross(q), y, q) }; let f = v3(0., 0., 1.); let bone = |from: V3, to: V3, r: M4| { let v = r.dir(from); r.at(to - v) };
        for (i, b) in [9usize, 12].into_iter().enumerate() {
            let q = feet[i]; let (h0, k0, a0) = (self.joints[b], self.joints[b + 1], self.joints[b + 2]); let h = self.bones[0].point(h0); let (l1, l2) = ((h0 - k0).len(), (k0 - a0).len()); let u = q.at - h; let d = u.len().min((l1 + l2) * 0.9985); let u = u.norm(); let a = h + u * d;
            let py = q.yaw + q.knee; let pole = v3(py.sin(), 0., py.cos()); let pole = (pole + u * -pole.dot(u)).norm(); let x = (l1 * l1 - l2 * l2 + d * d) / (2. * d); let k = h + u * x + pole * (l1 * l1 - x * x).max(0.).sqrt();
            self.bones[b] = bone(h0, h, frame(k - h, pole).mul(&frame(k0 - h0, f).transpose())); self.bones[b + 1] = bone(k0, k, frame(a - k, pole).mul(&frame(a0 - k0, f).transpose())); self.bones[b + 2] = bone(a0, a, M4::euler(q.pitch, q.yaw, 0.)); self.rot[15 + i] = v3(q.toe, 0., 0.); self.turn(15 + i, hip);
        }
    }
    fn turn(&mut self, i: usize, hip: V3) { let m = self.local(i, self.rot[i], hip); let p = self.parents[i]; self.bones[i] = if p < 0 { m } else { self.bones[p as usize].mul(&m) }; }
    /// one joint against the bone it hangs from
    fn local(&self, i: usize, r: V3, hip: V3) -> M4 {
        let m = M4::euler(r.x, r.y, r.z); let j = self.joints[i]; let mut to = j - m.dir(j); if i == 0 { to = to + hip; }
        if i == 3 || i == 6 { let a = self.joints[i + 1] - j; let d = m.dir(a).norm(); let t = ss(0.45, 1.95, (d.dot(a) / a.len()).min(1.).acos()); to = to + v3(-j.x.signum() * 0.55 * t, 1.6 * t + 2.4 * self.shrug, 0.8 * t * d.z); }      // the shoulder goes up, in and a little along with a raised arm; both rise in a shrug
        m.at(to)
    }
    /// bends the shoulder and elbow of an arm (b: its first joint) a little further, until a point on its hand is where it should be. Both points in the chest frame; the hand's as sculpted, arm hanging.
    /// amount: 0 leaves the arm alone. Far from the mark it does nothing: the pose brings the hand near, this only makes it exact
    pub fn touch(&self, r: &mut [V3], b: usize, tip: V3, to: V3, amount: f64) {
        let at = |q: [f64; 4]| { let o = V3::default(); self.local(b, v3(q[0], q[1], q[2]), o).mul(&self.local(b + 1, v3(q[3], r[b + 1].y, r[b + 1].z), o)).mul(&self.local(b + 2, r[b + 2], o)).point(tip) };
        let mut q = [r[b].x, r[b].y, r[b].z, r[b + 1].x]; let from = at(q); let to = from + (to - from) * (amount * (1. - smooth(((to - from).len() - 4.) / 7.))); const D: f64 = 1e-3; const SOFT: f64 = 1.;
        for _ in 0..4 {      // damped least squares: the smallest turn of the four that closes the gap
            let p = at(q); let e = to - p; let j: [V3; 4] = std::array::from_fn(|i| { let mut w = q; w[i] += D; (at(w) - p) * (1. / D) }); let mut m = [V3::default(); 3]; for k in j { m[0] = m[0] + k * k.x; m[1] = m[1] + k * k.y; m[2] = m[2] + k * k.z; } m[0].x += SOFT; m[1].y += SOFT; m[2].z += SOFT;
            let (a, b, c) = (m[1].cross(m[2]), m[2].cross(m[0]), m[0].cross(m[1])); let y = (a * e.x + b * e.y + c * e.z) * (1. / m[0].dot(a)); for i in 0..4 { q[i] += j[i].dot(y); }
        }
        r[b] = v3(q[0], q[1], q[2]); r[b + 1].x = q[3];
    }
    pub fn set_head(&mut self, yaw: f64, pitch: f64, roll: f64) { let piv = v3(0., -6.2, -5.6); let m = M4::euler(pitch + self.tilt * (1. - 0.7 * ss(0.05, 0.35, pitch)), yaw, roll); let far = 1. - self.near as f64; let [back, up, tuck] = CARRY; let m = m.mul(&M4::euler(tuck * far, 0., 0.)); self.back = v3(0., up, -back) * far; self.head = m.at(piv - m.dir(piv) + self.back); }      // at full length her head sits back over her shoulders: the portrait was sculpted to be seen from the front

    /// w, h: the picture in pixels. cols, rows: the grid of characters in it
    pub fn size(&mut self, w: i32, h: i32, cols: i32, rows: i32) {
        if (w, h, cols, rows) == (self.w, self.h, self.cols, self.rows) { return; } let g = &self.g; self.w = w; self.h = h; self.cols = cols; self.rows = rows;
        for t in [self.scene, self.avg, self.cell[0], self.cell[1], self.glow[0], self.glow[1], self.mean[0], self.mean[1], self.out] { t.drop(g); }
        self.scene = Target::new(g, cols * 2, rows * 3, NEAREST); self.avg = Target::new(g, cols, rows, NEAREST); for i in 0..2 { self.cell[i] = Target::new(g, cols, rows, NEAREST); self.glow[i] = Target::new(g, cols, rows, LINEAR); self.mean[i] = Target::new(g, cols, rows, LINEAR); } self.out = Target::new(g, w, h, NEAREST);
        g.DeleteRenderbuffers(2, self.ms[1..].as_ptr()); g.GenRenderbuffers(2, self.ms[1..].as_mut_ptr()); g.BindFramebuffer(FB, self.ms[0]);
        for (i, (f, at)) in [(RGBA8, COLOR0), (DEPTH24, DEPTH_AT)].into_iter().enumerate() { g.BindRenderbuffer(RB, self.ms[i + 1]); g.RenderbufferStorageMultisample(RB, 4, f, cols * 2, rows * 3); g.FramebufferRenderbuffer(FB, at, RB, self.ms[i + 1]); }
        for b in self.pbo { g.BindBuffer(PACK, b); g.BufferData(PACK, (w.max(cols) * h.max(rows) * 4) as isize, null_mut(), STREAM_READ); } g.BindBuffer(PACK, 0); self.frames = 0;
        self.cam.aspect = w as f64 / h as f64; self.u.set("uCells", &[cols as f32, rows as f32]); self.u.set("uRes", &[w as f32, h as f32]);
    }
    pub fn view_matrices(&self) -> (M4, M4) { let c = &self.cam; (M4::id().at(c.pos * -1.), M4::perspective(c.fov, c.aspect, 20., 2600.)) }
    pub fn root_matrix(&self) -> M4 { M4::euler(0., self.root_yaw, 0.).at(self.root) }

    /// draws one frame. print: also draw the characters themselves, for the widget; a terminal only needs the grid
    pub fn render(&mut self, print: bool) {
        for (i, p) in self.strands.p.chunks_exact(3).enumerate() { for k in 0..3 { self.guides[i * 4 + k] = p[k] as f32; } }
        let g = &self.g; let u = &mut self.u; let e = self.head.0; g.BindTexture(TEX2, self.guide_tex); g.TexSubImage2D(TEX2, 0, 0, 0, self.strands.nodes as i32, self.strands.guides as i32, RGBA, FLOAT, self.guides.as_ptr().cast());
        // the lamp swings round a little when she turns away from it, so her face never goes dark
        let side = 0.9 * self.root_yaw.sin().max(0.).powi(2); u.set("uKey", &v3(-0.74, 0.46, 0.60).norm().around_y(side).f()); u.set("uKeyB", &v3(-0.64, 0.60, 0.48).norm().around_y(side).f()); let mut key = v3(-0.74, 0.20, 0.64).norm().around_y(side); key = (key + (v3(-0.40, 0.30, 0.87).around_y(side) - key) * (0.72 * self.near)).norm(); let y = e[8].atan2(e[10]) + self.root_yaw.sin(); if y < 0. { key = key.around_y(0.85 * self.near * (-y).min(0.9)); } u.set("uKeyF", &key.f());
        let root = M4::euler(0., self.root_yaw, 0.).at(self.root); let bust = root.mul(&self.bones[2]); self.near = clamp((430. - (bust.point(self.head.pos()) - self.cam.pos).len()) / 240., 0., 1.);
        u.set("uCarry", &self.back.f()); u.set("uHead", &self.head.f()); u.set("uHeadInv", &self.head.rigid_inverse().f()); let mut b = Vec::with_capacity(17 * 16); for m in &self.bones { b.extend(m.f()); } u.set("uBones", &b);
        let c = &self.cam; u.set("viewMatrix", &M4::id().at(c.pos * -1.).f()); u.set("projectionMatrix", &M4::perspective(c.fov, c.aspect, 20., 2600.).f()); u.set("cameraPosition", &c.pos.f());
        for (k, v) in [("uTime", self.time), ("uRain", self.rain), ("uRoute", self.route), ("uGlitch", self.glitch), ("uPulse", self.pulse), ("uDis", self.dis), ("uBack", self.backing), ("uGlow", self.glow_amt)] { u.f(k, v); }

        g.BindFramebuffer(FB, self.ms[0]); g.Viewport(0, 0, self.scene.w, self.scene.h); g.Disable(BLEND); g.Enable(DEPTH); g.DepthMask(1); g.ClearColor(0., 0., 0., 0.); g.Clear(COLOR_BIT | DEPTH_BIT);
        u.set("modelMatrix", &root.f()); g.Enable(CULL); g.CullFace(0x0405); self.p[3].go(g, u); self.body.draw(g, self.body.n); u.set("modelMatrix", &bust.f()); self.p[1].go(g, u); self.eyes.draw(g, self.eyes.n); g.Disable(CULL);
        self.p[0].go(g, u); self.skin.draw(g, self.skin.n); self.p[2].go(g, u); self.lashes.draw(g, self.lashes.n); if self.near > 0.15 { self.liner.draw(g, self.liner.n); } self.p[4].go(g, u); self.hair.draw(g, self.hair.n);
        g.BindFramebuffer(FB_READ, self.ms[0]); g.BindFramebuffer(FB_DRAW, self.scene.fb); let (w, h) = (self.scene.w, self.scene.h); g.BlitFramebuffer(0, 0, w, h, 0, 0, w, h, COLOR_BIT, 0x2600); g.Disable(DEPTH);

        g.BindVertexArray(self.quad); let pass = |p: &Prog, u: &Vals, to: Target| { to.on(g); p.go(g, u); g.DrawArrays(TRIS, 0, 3); };
        let (a, b) = (self.cell[self.flip], self.cell[self.flip ^ 1]); self.flip ^= 1; u.tex("tScene", TEX2, self.scene.tex); pass(&self.p[5], u, self.avg);
        let blur = |u: &mut Vals, from: u32, to: [Target; 2], k: f32, first: f32| { u.tex("tIn", TEX2, from); u.set("uFirst", &[first]); u.set("uStep", &[k / self.cols as f32, 0.]); pass(&self.p[7], u, to[0]); u.tex("tIn", TEX2, to[0].tex); u.set("uFirst", &[0.]); u.set("uStep", &[0., k * 0.75 / self.rows as f32]); pass(&self.p[7], u, to[1]); };
        u.tex("tAvg", TEX2, self.avg.tex); blur(u, self.avg.tex, self.mean, 2.4, 0.); u.tex("tMean", TEX2, self.mean[1].tex); u.tex("tMask", TEX2, self.mean[1].tex); u.tex("tPrev", TEX2, a.tex); pass(&self.p[6], u, b); u.tex("tCell", TEX2, b.tex);
        if print { blur(u, b.tex, self.glow, 1., 1.); u.tex("tGlow", TEX2, self.glow[1].tex); pass(&self.p[8], u, self.out); }
    }
    /// hands over the frame before this one, so the processor never waits for the graphics chip
    pub fn read(&mut self, print: bool, mut to: impl FnMut(&[u8])) {
        let g = &self.g; let t = if print { self.out } else { self.cell[self.flip] }; let bytes = (t.w * t.h * 4) as usize; g.BindFramebuffer(FB, t.fb); g.PixelStorei(0x0D05, 1); g.BindBuffer(PACK, self.pbo[self.pbo_n]); g.ReadPixels(0, 0, t.w, t.h, if print { BGRA } else { RGBA }, UBYTE, null_mut()); self.pbo_n ^= 1; self.frames += 1;
        if self.frames > 1 { g.BindBuffer(PACK, self.pbo[self.pbo_n]); let p = g.MapBufferRange(PACK, 0, bytes as isize, 1); if !p.is_null() { to(unsafe { std::slice::from_raw_parts(p.cast(), bytes) }); g.UnmapBuffer(PACK); } }
        g.BindBuffer(PACK, 0);
    }
    /// the shaded picture underneath the characters, for checking by eye
    pub fn scene_pixels(&self) -> (i32, i32, Vec<u8>) { let t = self.scene; let mut b = vec![0u8; (t.w * t.h * 4) as usize]; self.g.BindFramebuffer(FB, t.fb); self.g.ReadPixels(0, 0, t.w, t.h, BGRA, UBYTE, b.as_mut_ptr().cast()); (t.w, t.h, b) }
    pub fn missing(&self) -> Vec<String> { self.p.iter().flat_map(|p| p.unknown(&self.u)).map(String::from).collect() }
}
fn quad_v() -> String { sh!("QUAD_V").to_string() }
