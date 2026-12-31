"""Turns a video of somebody walking on the spot into a recording that `fit` can read.

    python from_video.py <video> <pose_landmarker_heavy.task> <out.bvh>

She may turn while she walks; the more sides the camera sees, the better. Every joint is taken to be one curve that
repeats with each stride, in her own frame, and the curves are the ones that explain all the frames at once. So depth is
never guessed: it is measured when she shows another side. Left and right are the same curve, half a stride apart.
Needs numpy, opencv-python and mediapipe. The model: https://ai.google.dev/edge/mediapipe/solutions/vision/pose_landmarker
"""
import sys
import numpy as np

SIDES = {"sh": (11, 12), "el": (13, 14), "wr": (15, 16), "ha": (19, 20), "hi": (23, 24), "kn": (25, 26), "an": (27, 28), "he": (29, 30), "to": (31, 32)}
WAVES = {"sh": 2, "el": 3, "wr": 3, "ha": 3, "hi": 2, "kn": 5, "an": 5, "he": 5, "to": 5}      # while looking for the moment and the facing
FINE = {"kn": 7, "an": 8, "he": 8, "to": 8, "el": 4, "wr": 4, "ha": 4}                          # once those are known
# her joints, as in body3.json: middle, then right (-x), then left
HER = np.array([[0, -61.5, -8.1], [0, -48.3, -9], [0, -36.2, -9], [-16, -22.1, -10.1], [-18, -50.1, -9.9], [-21.3, -75.2, -8], [16, -22.1, -10.1], [18, -50.1, -9.9], [21.3, -75.2, -8], [-9.4, -70.8, -7], [-10.8, -115.1, -6.1], [-11.3, -160.1, -7.5], [9.4, -70.8, -7], [10.8, -115.1, -6.1], [11.3, -160.1, -7.5], [-11.3, -166.5, 6.5], [11.3, -166.5, 6.5]], float)
FLOOR, HEEL = -168.199, -4.4
TWIST = .6      # the tracker's hips and shoulders turn too far: they are drawn along by the thighs and the arms


def track(video, model):
    import cv2, mediapipe as mp
    from mediapipe.tasks.python import BaseOptions, vision as v
    with open(model, "rb") as f: base = BaseOptions(model_asset_buffer=f.read())
    d = v.PoseLandmarker.create_from_options(v.PoseLandmarkerOptions(base_options=base, running_mode=v.RunningMode.VIDEO))
    c = cv2.VideoCapture(video); fps = c.get(cv2.CAP_PROP_FPS); P, W, V, top = [], [], [], []
    while True:
        ok, f = c.read()
        if not ok: break
        edge = np.median(np.concatenate([f[:, :12], f[:, -12:]], 1), 1).astype(int); top.append(np.where((abs(f.astype(int) - edge[:, None]).sum(2) > 150).sum(1) > f.shape[1] * .012)[0][0])      # the top of the head, against a plain wall
        r = d.detect_for_video(mp.Image(image_format=mp.ImageFormat.SRGB, data=cv2.cvtColor(f, cv2.COLOR_BGR2RGB)), int(len(P) * 1000 / fps))
        if not r.pose_landmarks: sys.exit(f"nobody found in frame {len(P)}")
        P.append([[p.x * f.shape[1], p.y * f.shape[0]] for p in r.pose_landmarks[0]]); W.append([[p.x, p.y, p.z] for p in r.pose_world_landmarks[0]]); V.append([p.visibility for p in r.pose_landmarks[0]])
    return np.array(P), np.array(W), np.array(V), fps, np.array(top, float)


def soft(a, n):
    k = np.hanning(n + 2)[1:-1]; return np.convolve(np.pad(a, n // 2, mode="reflect", reflect_type="odd"), k / k.sum(), "valid")
def basis(p, k): return np.stack([np.ones_like(p)] + [f(2 * np.pi * h * p) for h in range(1, k + 1) for f in (np.cos, np.sin)], 1)


class Stride:
    """the search: facing (th) and moment (ph) of every frame, and the curves, in turns"""
    def __init__(s, P, W, V, fps, top):
        s.P, s.V, s.T, s.top = P, V, len(P), top; s.mid = (P[:, 23] + P[:, 24]) / 2; s.big = np.ptp(P[:, :, 1], 1).mean() / 1700; fr = np.arange(s.T)
        across = lambda a, b: np.exp(1j * np.arctan2(W[:, a, 2] - W[:, b, 2], W[:, a, 0] - W[:, b, 0])); s.th = soft(np.unwrap(np.angle(across(23, 24) + across(11, 12))), 25)
        ahead = lambda j: W[:, j, 0] * np.sin(s.th) - W[:, j, 2] * np.cos(s.th); gap = soft(ahead(27) - ahead(28), 5)
        meet = np.array([i + gap[i] / (gap[i] - gap[i + 1]) for i in range(s.T - 1) if gap[i] < 0 <= gap[i + 1]])[1:]; n = np.arange(len(meet)); rate = np.polyfit(meet, n, 1); s.secs = 1 / rate[0] / fps
        s.ph = soft(np.where((fr >= meet[0]) & (fr <= meet[-1]), np.interp(fr, meet, n), np.polyval(rate, fr)), 31); s.use = (fr > meet[0]) & (fr < meet[-1]); s.tilt = 0.
        for _ in range(8): s.tilt = min((s.solve(WAVES, x, 4), x) for x in np.radians(np.arange(-10, 10.1, 1)))[1]; s.solve(WAVES, s.tilt, 8); s.settle()
        s.off = s.solve({**WAVES, **FINE}, s.tilt, 12)

    def solve(s, waves, tilt, rounds):
        c, sn, ct, st = np.cos(s.th)[:, None], np.sin(s.th)[:, None], np.cos(tilt), np.sin(tilt); s.waves, s.co, off = waves, {}, []
        for n, pair in SIDES.items():
            A, b, w = [], [], []
            for j, half, m in zip(pair, (0., .5), (1., -1.)):
                B = basis(s.ph + half, waves[n]); O = np.zeros_like(B); q = np.clip(s.V[:, j], .05, 1) ** 2 * s.use
                A += [np.hstack([m * B * c, O, B * sn]), np.hstack([m * B * sn * st, B * ct, -B * c * st])]; b += [s.P[:, j, 0] - s.mid[:, 0], s.mid[:, 1] - s.P[:, j, 1]]; w += [q, q]
            A, b, w = np.vstack(A), np.hstack(b) / s.big, np.hstack(w); q = w
            for _ in range(rounds): x = np.linalg.solve((A * q[:, None]).T @ A + np.eye(A.shape[1]) * .3, (A * q[:, None]).T @ b); r = b - A @ x; q = w / (1 + (r / 18) ** 2)      # a joint the tracker lost for a while counts for little
            s.co[n] = x.reshape(3, -1); off.append((w * np.minimum(abs(r), 40)).sum() / w.sum())
        return float(np.mean(off))

    def body(s):
        """how the whole of her rises (twice a stride) and shifts from foot to foot (once): [cos, sin], in parts of her height.
        Not from the tracked trunk: hip and shoulder points wander with the thighs, the arms and whatever is soft. The head does not"""
        c, sn = np.cos(s.th)[:, None], np.sin(s.th)[:, None]; t = np.linspace(-1, 1, s.T); slow = np.stack([t ** i for i in range(9)], 1)
        def fit(A, y):
            w = s.use.astype(float)
            for _ in range(12): x = np.linalg.lstsq(A * np.sqrt(w)[:, None], y * np.sqrt(w), rcond=None)[0]; w = s.use / (1 + ((y - A @ x) / 6) ** 2)
            return x
        B = basis(s.ph, 3)[:, 1:]; O = basis(s.ph, 2)[:, 1:]
        return fit(np.hstack([B, slow, c, sn]), -s.top / s.big)[2:4], fit(np.hstack([O * c, O * sn, slow, c, sn]), s.mid[:, 0] / s.big)[:2]

    def at(s, n, p, left=True):
        B = basis(p + (0 if left else .5), s.waves[n]); q = B @ s.co[n].T; q[:, 0] *= 1 if left else -1; return q

    def settle(s):
        best, bt, bp = np.full(s.T, 1e9), s.th, s.ph
        for dt in np.radians(np.arange(-16, 16.1, 2)):
            for dp in np.arange(-.08, .081, .01):
                a, p, e, sw = s.th + dt, s.ph + dp, 0, 0
                for n, pair in SIDES.items():
                    if n == "ha": continue
                    for j, left in zip(pair, (True, False)):
                        X, Y, Z = s.at(n, p, left).T; u = X * np.cos(a) + Z * np.sin(a); v = Y * np.cos(s.tilt) - (Z * np.cos(a) - X * np.sin(a)) * np.sin(s.tilt); w = np.clip(s.V[:, j], .05, 1) ** 2
                        e = e + w * (np.minimum(abs(u - (s.P[:, j, 0] - s.mid[:, 0]) / s.big), 45) + np.minimum(abs(v + (s.P[:, j, 1] - s.mid[:, 1]) / s.big), 45)); sw = sw + 2 * w
                e = e / sw + (dt / .5) ** 2 * 2 + (dp / .1) ** 2; m = e < best; best, bt, bp = np.where(m, e, best), np.where(m, a, bt), np.where(m, p, bp)
        s.th, s.ph = soft(bt, 21), soft(bp, 31)


unit = lambda v: v / np.linalg.norm(v)
def euler(x, y, z):      # as M4::euler: Ry Rx Rz
    (a, b), (c, d), (e, f) = [(np.cos(q), np.sin(q)) for q in (x, y, z)]; return np.array([[c * e + d * f * b, d * e * b - c * f, a * d], [a * f, a * e, -b], [c * f * b - d * e, d * f + c * e * b, a * c]])
def angles(m): return np.arcsin(np.clip(-m[1, 2], -1, 1)), np.arctan2(m[0, 2], m[2, 2]), np.arctan2(m[1, 0], m[1, 1])
def frame(d, z): y = unit(d); q = unit(z - y * (z @ y)); return np.stack([np.cross(y, q), y, q], 1)
def turn(rest, now, z): return frame(now, z) @ frame(rest, np.array([0, 0, 1.])).T      # takes a bone from her rest pose to here, its front towards z


def pace(z, flat, n):      # the ground's speed is the ankle's while the sole lies flat; the longest such stretch, by its ends
    best = (0, 0)
    for a in range(n):
        k = 0
        while k < n and flat[(a + k) % n]: k += 1
        best = max(best, (k, a))
    k, a = best; i = np.arange(k); return -np.polyfit(i, z[(a + i) % n], 1)[0] * n


def record(s, out, fps=120, strides=8):
    """her own skeleton, moved the way the video moves: only directions are taken over, never lengths"""
    n = round(s.secs * fps); g = np.arange(n) / n; Q = {(k, q): s.at(k, g, q == 1) for k in SIDES for q in (0, 1)}      # 0 right, 1 left
    line = lambda k: Q[k, 1] - Q[k, 0]; yaw = lambda v: np.arctan2(-v[:, 2], v[:, 0]); roll = lambda v: np.arctan2(v[:, 1], v[:, 0]); trunk = (Q["sh", 0] + Q["sh", 1]) - (Q["hi", 0] + Q["hi", 1]); tip = -np.arctan2(trunk[:, 0], trunk[:, 1])
    soles = {q: Q["to", q] - Q["he", q] for q in (0, 1)}; level = np.median(np.concatenate([np.arcsin(-v[:, 1] / np.linalg.norm(v, axis=1))[Q["he", q][:, 1] < np.percentile(Q["he", q][:, 1], 45)] for q, v in soles.items()]))
    G, up, low, foot = [], np.array([0, 1., 0]), np.zeros(n), np.zeros((n, 2, 3)); ankle, flat = np.zeros((n, 2)), np.zeros((n, 2), bool); drop = HER[11, 1] - FLOOR; ball = HER[15, 2] - HER[11, 2]
    for i in range(n):
        m = [None] * 17; m[0] = euler(0, TWIST * yaw(line("hi"))[i], roll(line("hi"))[i]); m[2] = euler(0, TWIST * yaw(line("sh"))[i], tip[i] * .5 + roll(line("sh"))[i] * .5); a = np.array(angles(m[0])), np.array(angles(m[2])); m[1] = euler(*((a[0] + a[1]) / 2))
        for q in (0, 1):
            a, h = 3 + 3 * q, 9 + 3 * q; p = {k: Q[k, q][i] for k in SIDES}; fwd = np.array([0, 0, 1.])
            m[a] = turn(HER[a + 1] - HER[a], p["el"] - p["sh"], fwd); m[a + 1] = turn(HER[a + 2] - HER[a + 1], p["wr"] - p["el"], fwd); m[a + 2] = m[a + 1]
            d = soles[q][i]; heading = np.arctan2(d[0], d[2]); pitch = np.arcsin(np.clip(-d[1] / np.linalg.norm(d), -1, 1)) - level; m[h + 2] = m[15 + q] = euler(pitch, heading, 0)
            leg = unit(p["an"] - p["hi"]); knee = p["kn"] - p["hi"]; knee = knee - leg * (knee @ leg); bent = np.clip((np.linalg.norm(knee) / 819 - .05) / .12, 0, 1); ahead = np.array([np.sin(heading), 0, np.cos(heading)]); front = ahead * (1 - bent) + unit(knee) * bent if knee[2] > 0 else ahead
            m[h] = turn(HER[h + 1] - HER[h], p["kn"] - p["hi"], front); m[h + 1] = turn(HER[h + 2] - HER[h + 1], p["an"] - p["kn"], front)
            at = m[0] @ (HER[h] - HER[0]) + m[h] @ (HER[h + 1] - HER[h]) + m[h + 1] @ (HER[h + 2] - HER[h + 1]); sole = [at + m[h + 2] @ np.array([0, -drop, z]) for z in (HEEL, ball)]; ankle[i, q] = at[2]; flat[i, q] = abs(pitch) < .10; foot[i, q] = sole[0] if sole[0][1] < sole[1][1] else sole[1]
        G.append(m); low[i] = foot[i, :, 1].min()
    rise, shift = s.body(); cm = 180 / 1700 * .94; once, twice = (np.stack([np.cos(2 * np.pi * h * g), np.sin(2 * np.pi * h * g)], 1) for h in (1, 2)); high = -low.mean() + twice @ rise * cm; aside = once @ shift * cm; stride = float(np.mean([pace(ankle[:, q], flat[:, q], n) for q in (0, 1)]))
    print(f"she rises and falls {2 * np.hypot(*rise) * cm:.1f} cm and shifts {2 * np.hypot(*shift) * cm:.1f} cm from side to side"); print(f"a stride takes {s.secs:.2f} s and covers {stride:.0f} cm: {stride / s.secs:.0f} cm/s. The curves miss the tracked joints by {s.off:.1f} parts in 1700 of her height; camera tilt {np.degrees(s.tilt):.0f}")
    names = ["Hips", "Chest", "Chest4", "RightShoulder", "RightElbow", "RightWrist", "LeftShoulder", "LeftElbow", "LeftWrist", "RightHip", "RightKnee", "RightAnkle", "LeftHip", "LeftKnee", "LeftAnkle", "RightToe", "LeftToe"]; parent = [-1, 0, 1, 2, 3, 4, 2, 6, 7, 0, 9, 10, 0, 12, 13, 11, 14]; order = []; text = []
    def write(j, pad):
        o = HER[j] - (HER[parent[j]] if parent[j] >= 0 else HER[j]); order.append(j); text.append(f"{pad}{'JOINT' if j else 'ROOT'} {names[j]}\n{pad}{{\n{pad} OFFSET {o[0]:.4f} {o[1]:.4f} {o[2]:.4f}\n{pad} CHANNELS {'3' if j else '6 Xposition Yposition Zposition'} Yrotation Xrotation Zrotation"); kids = [k for k in range(17) if parent[k] == j]
        for k in kids: write(k, pad + " ")
        if not kids: text.append(f"{pad} End Site\n{pad} {{\n{pad}  OFFSET 0 0 {5 if 'Toe' in names[j] else 0}\n{pad} }}")
        text.append(pad + "}")
    write(0, ""); rows = []
    for f in range(n * strides):
        i = f % n; row = [aside[i], high[i], stride * f / n]
        for j in order: m = G[i][j] if j == 0 else G[i][parent[j]].T @ G[i][j]; x, y, z = np.degrees(angles(m)); row += [y, x, z]
        rows.append(" ".join(f"{v:.5f}" for v in row))
    with open(out, "w", newline="\n") as f: f.write("HIERARCHY\n" + "\n".join(text) + f"\nMOTION\nFrames: {len(rows)}\nFrame Time: {1 / fps:.8f}\n" + "\n".join(rows) + "\n")


if __name__ == "__main__":
    if len(sys.argv) != 4: sys.exit(__doc__)
    record(Stride(*track(sys.argv[1], sys.argv[2])), sys.argv[3])
