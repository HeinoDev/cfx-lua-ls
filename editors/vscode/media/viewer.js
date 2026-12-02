// The asset viewer page. It has no parser: every fact comes from the language
// server (`cfx-lua-ls/assetView`) through the extension, one part at a time.
// Outside VS Code (no acquireVsCodeApi) it shows a cube, a checker texture and
// a clip list with a waving arm built here, so the page can be tried in a browser.
"use strict";

const vscode = typeof acquireVsCodeApi === "function" ? acquireVsCodeApi() : null;

// ---- talking to the server ---------------------------------------------------

let nextId = 1;
const waiting = new Map();

window.addEventListener("message", (e) => {
  const m = e.data;
  if (!m || typeof m.id !== "number" || !waiting.has(m.id)) return;
  const { resolve, reject } = waiting.get(m.id);
  waiting.delete(m.id);
  if (m.error) reject(new Error(m.error));
  else resolve(m.result);
});

function ask(params) {
  if (!vscode) return Promise.resolve(fixture(params));
  const id = nextId++;
  return new Promise((resolve, reject) => {
    waiting.set(id, { resolve, reject });
    vscode.postMessage({ id, params });
  });
}

function bytesOf(base64) {
  const s = atob(base64);
  const out = new Uint8Array(s.length);
  for (let i = 0; i < s.length; i++) out[i] = s.charCodeAt(i);
  return out;
}

function base64Of(bytes) {
  let s = "";
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(s);
}

// ---- the page outside VS Code --------------------------------------------------

function fixture(p) {
  const params = p || {};
  const file = new URLSearchParams(location.search).get("kind") || "model";
  if (params.part === "mesh") {
    // A unit cube: 8 corners, 12 triangles.
    const pos = new Float32Array([-1, -1, -1, 1, -1, -1, 1, 1, -1, -1, 1, -1, -1, -1, 1, 1, -1, 1, 1, 1, 1, -1, 1, 1]);
    const idx = new Uint32Array([0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 2, 3, 7, 2, 7, 6, 1, 2, 6, 1, 6, 5, 3, 0, 4, 3, 4, 7]);
    return { positions: base64Of(new Uint8Array(pos.buffer)), indices: base64Of(new Uint8Array(idx.buffer)), skipped: 0 };
  }
  if (params.part === "pose") {
    // A body, a shoulder and an arm of two bones waving for 2 s.
    const frames = 61, joints = 4, pos = new Float32Array(frames * joints * 3);
    for (let f = 0; f < frames; f++) {
      const a = Math.sin((f / (frames - 1)) * Math.PI * 4) * 0.8;
      const pts = [[0, 0, 0], [0, 0, 0.6], [0.3 * Math.cos(a), 0, 0.6 + 0.3 * Math.sin(a)], [0.3 * Math.cos(a) + 0.3 * Math.cos(2 * a), 0, 0.6 + 0.3 * Math.sin(a) + 0.3 * Math.sin(2 * a)]];
      pts.forEach((q, j) => pos.set(q, (f * joints + j) * 3));
    }
    if (params.clip === 1) return { kind: "notPed", matched: 0, total: 12 };
    return { kind: "pose", seconds: 2, frames, joints, lines: [[0, 1], [1, 2], [2, 3]], positions: base64Of(new Uint8Array(pos.buffer)), matched: 40, total: 42, skipped: 3 };
  }
  if (params.part === "texture") {
    const w = 64, h = 64, px = new Uint8Array(w * h * 4);
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        const on = ((x >> 3) + (y >> 3)) & 1, i = (y * w + x) * 4;
        px.set(on ? [230, 120, 40, 255] : [40, 40, 48, 128], i);
      }
    return { width: w, height: h, level: 0, format: "RGBA8", data: base64Of(px) };
  }
  const checker = { name: "checker", width: 64, height: 64, format: "A8R8G8B8", levels: 1 };
  if (file === "encrypted") return { kind: "encrypted" };
  if (file === "textures") return { kind: "textures", textures: [checker] };
  if (file === "clips")
    return { kind: "clips", clips: [{ name: "selfie", hash: 1, seconds: 2.4, parts: 1 }, { name: "idle_c", hash: 2, seconds: 15, parts: 2 }] };
  return {
    kind: "model",
    drawables: [{ name: "cube", shaders: 1, bounds: [[-1, -1, -1], [1, 1, 1]], textures: [checker],
      lods: [{ models: 1, geometries: 1, vertices: 8, triangles: 12 }, null, null, null] }],
  };
}

// ---- small DOM helpers (text only: names come from files) ---------------------

function el(tag, attrs, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (k === "class") e.className = v;
    else if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else e.setAttribute(k, v);
  }
  for (const c of children) if (c != null) e.append(c);
  return e;
}

const side = document.getElementById("side");
const status = document.getElementById("status");
const canvas = document.getElementById("view");

function say(text) {
  status.textContent = text;
}

// ---- WebGL -----------------------------------------------------------------------

const gl = canvas.getContext("webgl2", { antialias: true, premultipliedAlpha: false });
const ext = gl && {
  s3tc: gl.getExtension("WEBGL_compressed_texture_s3tc"),
  rgtc: gl.getExtension("EXT_texture_compression_rgtc"),
  bptc: gl.getExtension("EXT_texture_compression_bptc"),
};

function program(vs, fs) {
  const make = (type, src) => {
    const s = gl.createShader(type);
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s));
    return s;
  };
  const p = gl.createProgram();
  gl.attachShader(p, make(gl.VERTEX_SHADER, vs));
  gl.attachShader(p, make(gl.FRAGMENT_SHADER, fs));
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
  return p;
}

// Flat shading from screen-space derivatives: no normals needed.
const meshProgram = gl && program(
  `#version 300 es
  in vec3 pos; uniform mat4 mvp; uniform mat4 view; out vec3 viewPos;
  void main() { viewPos = (view * vec4(pos, 1.0)).xyz; gl_Position = mvp * vec4(pos, 1.0); }`,
  `#version 300 es
  precision highp float; in vec3 viewPos; out vec4 color;
  void main() {
    vec3 n = normalize(cross(dFdx(viewPos), dFdy(viewPos)));
    float light = 0.35 + 0.65 * abs(dot(n, normalize(vec3(0.3, 0.5, 1.0))));
    color = vec4(vec3(0.82, 0.84, 0.88) * light, 1.0);
  }`,
);

// A texture on a quad over a checker board (for alpha). mode 0 rgba, 1 red
// as gray (BC4), 2 red-green with blue 1 (BC5 normal maps).
const quadProgram = gl && program(
  `#version 300 es
  in vec2 corner; uniform vec2 scale; out vec2 uv;
  void main() { uv = corner * 0.5 + 0.5; uv.y = 1.0 - uv.y; gl_Position = vec4(corner * scale, 0.0, 1.0); }`,
  `#version 300 es
  precision highp float; in vec2 uv; uniform sampler2D tex; uniform int mode; uniform vec2 size; out vec4 color;
  void main() {
    vec4 t = texture(tex, uv);
    if (mode == 1) t = vec4(t.rrr, 1.0);
    if (mode == 2) t = vec4(t.rg, 1.0, 1.0);
    vec2 cell = floor(uv * size / 8.0);
    float board = mod(cell.x + cell.y, 2.0) < 1.0 ? 0.32 : 0.22;
    color = vec4(mix(vec3(board), t.rgb, t.a), 1.0);
  }`,
);

// A stick figure: joints as points, bones as lines, one frame's positions at a time.
const lineProgram = gl && program(
  `#version 300 es
  in vec3 pos; uniform mat4 mvp;
  void main() { gl_Position = mvp * vec4(pos, 1.0); gl_PointSize = 5.0; }`,
  `#version 300 es
  precision highp float; uniform vec3 tint; out vec4 color;
  void main() { color = vec4(tint, 1.0); }`,
);

let scene = null; // { kind: "mesh", vao, count, center, radius } | { kind: "texture", tex, w, h, mode } | { kind: "pose", ... }
const camera = { yaw: 0.7, pitch: 0.45, zoom: 1 };

function resize() {
  const r = canvas.getBoundingClientRect();
  canvas.width = Math.max(1, Math.round(r.width * devicePixelRatio));
  canvas.height = Math.max(1, Math.round(r.height * devicePixelRatio));
  draw();
}

if (gl) {
  const ro = new ResizeObserver(([entry]) => {
    const box = entry.devicePixelContentBoxSize;
    if (box) {
      canvas.width = box[0].inlineSize;
      canvas.height = box[0].blockSize;
      draw();
    } else resize();
  });
  try {
    ro.observe(canvas, { box: "device-pixel-content-box" });
  } catch {
    ro.observe(canvas);
  }
}

function perspective(fovy, aspect, near, far) {
  const f = 1 / Math.tan(fovy / 2), nf = 1 / (near - far);
  return [f / aspect, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) * nf, -1, 0, 0, 2 * far * near * nf, 0];
}

function multiply(a, b) {
  const o = new Array(16).fill(0);
  for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k];
  return o;
}

// GTA is Z up: the eye orbits the model's centre.
function lookAt(eye, at) {
  const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const norm = (v) => { const l = Math.hypot(...v) || 1; return v.map((x) => x / l); };
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const z = norm(sub(eye, at)), x = norm(cross([0, 0, 1], z)), y = cross(z, x);
  return [x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, eye), -dot(y, eye), -dot(z, eye), 1];
}

function draw() {
  if (!gl || !scene) return;
  gl.viewport(0, 0, canvas.width, canvas.height);
  gl.clearColor(0, 0, 0, 0);
  gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  const aspect = canvas.width / canvas.height;
  if (scene.kind === "mesh" || scene.kind === "pose") {
    // A stick figure is a person, not a model to see whole from afar.
    const d = scene.radius * (scene.kind === "pose" ? 2.4 : 3.4) * camera.zoom;
    const c = scene.center;
    const eye = [c[0] + d * Math.cos(camera.pitch) * Math.cos(camera.yaw), c[1] + d * Math.cos(camera.pitch) * Math.sin(camera.yaw), c[2] + d * Math.sin(camera.pitch)];
    const view = lookAt(eye, c);
    const proj = perspective(Math.PI / 4, aspect, Math.max(d / 1000, 0.001), d * 10);
    gl.enable(gl.DEPTH_TEST);
    if (scene.kind === "pose") {
      gl.useProgram(lineProgram);
      gl.uniformMatrix4fv(gl.getUniformLocation(lineProgram, "mvp"), false, multiply(proj, view));
      gl.bindVertexArray(scene.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, scene.buffers[0]);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, scene.positions, scene.frame * scene.joints * 3, scene.joints * 3);
      const tint = gl.getUniformLocation(lineProgram, "tint");
      gl.uniform3f(tint, 0.82, 0.84, 0.88);
      gl.drawElements(gl.LINES, scene.count, gl.UNSIGNED_SHORT, 0);
      gl.uniform3f(tint, 0.95, 0.6, 0.25);
      gl.drawArrays(gl.POINTS, 0, scene.joints);
      return;
    }
    gl.useProgram(meshProgram);
    gl.uniformMatrix4fv(gl.getUniformLocation(meshProgram, "mvp"), false, multiply(proj, view));
    gl.uniformMatrix4fv(gl.getUniformLocation(meshProgram, "view"), false, view);
    gl.bindVertexArray(scene.vao);
    gl.drawElements(gl.TRIANGLES, scene.count, gl.UNSIGNED_INT, 0);
  } else {
    gl.disable(gl.DEPTH_TEST);
    gl.useProgram(quadProgram);
    // Fit the area; small textures grow (nearest filter keeps the pixels sharp).
    const fit = Math.min(canvas.width / scene.w, canvas.height / scene.h) * 0.95;
    gl.uniform2f(gl.getUniformLocation(quadProgram, "scale"), (scene.w * fit) / canvas.width, (scene.h * fit) / canvas.height);
    gl.uniform2f(gl.getUniformLocation(quadProgram, "size"), scene.w, scene.h);
    gl.uniform1i(gl.getUniformLocation(quadProgram, "mode"), scene.mode);
    gl.bindTexture(gl.TEXTURE_2D, scene.tex);
    gl.bindVertexArray(quadVao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }
}

const quadVao = gl && (() => {
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  const at = gl.getAttribLocation(quadProgram, "corner");
  gl.enableVertexAttribArray(at);
  gl.vertexAttribPointer(at, 2, gl.FLOAT, false, 0, 0);
  return vao;
})();

function freeScene() {
  if (!scene) return;
  if (scene.kind === "pose") cancelAnimationFrame(scene.timer);
  if (scene.kind === "mesh" || scene.kind === "pose") {
    gl.deleteVertexArray(scene.vao);
    scene.buffers.forEach((b) => gl.deleteBuffer(b));
  } else gl.deleteTexture(scene.tex);
  scene = null;
}

function showMesh(m) {
  const positions = new Float32Array(bytesOf(m.positions).buffer);
  const indices = new Uint32Array(bytesOf(m.indices).buffer);
  freeScene();
  if (!indices.length) {
    say("This LOD has no triangles to show.");
    draw();
    return;
  }
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < positions.length; i += 3)
    for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k], positions[i + k]);
      hi[k] = Math.max(hi[k], positions[i + k]);
    }
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  const vb = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, vb);
  gl.bufferData(gl.ARRAY_BUFFER, positions, gl.STATIC_DRAW);
  const at = gl.getAttribLocation(meshProgram, "pos");
  gl.enableVertexAttribArray(at);
  gl.vertexAttribPointer(at, 3, gl.FLOAT, false, 0, 0);
  const ib = gl.createBuffer();
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib);
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices, gl.STATIC_DRAW);
  const center = [0, 1, 2].map((k) => (lo[k] + hi[k]) / 2);
  const radius = Math.max(Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) / 2, 0.01);
  scene = { kind: "mesh", vao, buffers: [vb, ib], count: indices.length, center, radius };
  const n = (x) => x.toLocaleString();
  const skipped = m.skipped ? `, ${m.skipped} ${m.skipped === 1 ? "geometry" : "geometries"} not shown` : "";
  say(`${n(indices.length / 3)} triangles, ${n(positions.length / 3)} vertices${skipped}. Drag to turn, wheel to zoom.`);
  draw();
}

const COMPRESSED = {
  DXT1: ["s3tc", "COMPRESSED_RGBA_S3TC_DXT1_EXT", 0],
  DXT3: ["s3tc", "COMPRESSED_RGBA_S3TC_DXT3_EXT", 0],
  DXT5: ["s3tc", "COMPRESSED_RGBA_S3TC_DXT5_EXT", 0],
  BC4: ["rgtc", "COMPRESSED_RED_RGTC1_EXT", 1],
  BC5: ["rgtc", "COMPRESSED_RED_GREEN_RGTC2_EXT", 2],
  BC7: ["bptc", "COMPRESSED_RGBA_BPTC_UNORM_EXT", 0],
};

function showTexture(t, name) {
  freeScene();
  const tex = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  const data = bytesOf(t.data);
  let mode = 0;
  if (t.format === "RGBA8") {
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, t.width, t.height, 0, gl.RGBA, gl.UNSIGNED_BYTE, data);
  } else {
    const [which, constant, m] = COMPRESSED[t.format] || [];
    const e = which && ext[which];
    if (!e) {
      gl.deleteTexture(tex);
      say(`${name}: ${t.format} has no preview on this GPU.`);
      draw();
      return;
    }
    mode = m;
    gl.compressedTexImage2D(gl.TEXTURE_2D, 0, e[constant], t.width, t.height, 0, data);
    if (gl.getError() !== gl.NO_ERROR) {
      gl.deleteTexture(tex);
      say(`${name}: the GPU did not take this ${t.format} level (${t.width}x${t.height}).`);
      return;
    }
  }
  scene = { kind: "texture", tex, w: t.width, h: t.height, mode };
  say(`${name}: shown at ${t.width}x${t.height}` + (t.level ? ` (mip level ${t.level})` : "") + `, ${t.format}.`);
  draw();
}

// Turning and zooming the model.
let drag = null;
canvas.addEventListener("pointerdown", (e) => {
  if (scene?.kind !== "mesh" && scene?.kind !== "pose") return;
  drag = { x: e.clientX, y: e.clientY };
  canvas.setPointerCapture(e.pointerId);
});
canvas.addEventListener("pointermove", (e) => {
  if (!drag) return;
  camera.yaw -= (e.clientX - drag.x) * 0.01;
  camera.pitch = Math.max(-1.5, Math.min(1.5, camera.pitch + (e.clientY - drag.y) * 0.01));
  drag = { x: e.clientX, y: e.clientY };
  requestAnimationFrame(draw);
});
canvas.addEventListener("pointerup", () => (drag = null));
canvas.addEventListener("wheel", (e) => {
  if (scene?.kind !== "mesh" && scene?.kind !== "pose") return;
  e.preventDefault();
  camera.zoom = Math.max(0.05, Math.min(20, camera.zoom * Math.exp(e.deltaY * 0.001)));
  requestAnimationFrame(draw);
}, { passive: false });

// ---- the side panel --------------------------------------------------------------

const LOD_NAMES = ["High", "Medium", "Low", "Very low"];

function pick(list, button) {
  list.querySelectorAll("[aria-pressed]").forEach((b) => b.setAttribute("aria-pressed", "false"));
  button.setAttribute("aria-pressed", "true");
}

function textureList(textures, drawable, title) {
  if (!textures.length) return null;
  const list = el("ul", { class: "list" });
  textures.forEach((t, i) => {
    const b = el("button", { type: "button", "aria-pressed": "false" }, el("span", {}, t.name || "(no name)"), el("small", {}, `${t.width}x${t.height} ${t.format} · ${t.levels} mips`));
    b.addEventListener("click", async () => {
      pick(side, b);
      say(`Loading ${t.name}…`);
      try {
        showTexture(await ask({ part: "texture", drawable, texture: i }), t.name || "texture");
      } catch (err) {
        say(`${t.name}: ${err.message}`);
      }
    });
    list.append(el("li", {}, b));
  });
  return el("section", {}, el("h2", {}, title), list);
}

async function showModel(info) {
  const select = el("select", { "aria-label": "Drawable" });
  info.drawables.forEach((d, i) => select.append(el("option", { value: String(i) }, d.name || `drawable ${i + 1}`)));
  const body = el("div");
  const render = async () => {
    const i = Number(select.value);
    const d = info.drawables[i];
    body.replaceChildren();
    const lods = el("ul", { class: "list" });
    let first = null;
    d.lods.forEach((l, lod) => {
      if (!l) return;
      const b = el("button", { type: "button", "aria-pressed": "false" }, el("span", {}, LOD_NAMES[lod]), el("small", {}, `${l.triangles.toLocaleString()} triangles · ${l.geometries} geometries`));
      b.addEventListener("click", async () => {
        pick(side, b);
        say(`Loading ${LOD_NAMES[lod]} LOD…`);
        try {
          showMesh(await ask({ part: "mesh", drawable: i, lod }));
        } catch (err) {
          say(err.message);
        }
      });
      lods.append(el("li", {}, b));
      first ??= b;
    });
    body.append(el("section", {}, el("h2", {}, "LODs"), lods));
    const tex = textureList(d.textures, i, `Embedded textures (${d.textures.length})`);
    if (tex) body.append(tex);
    body.append(el("p", { class: "note" }, `${d.shaders} shaders`));
    if (first) first.click();
    else say("This drawable has no LODs.");
  };
  select.addEventListener("change", render);
  side.replaceChildren(info.drawables.length > 1 ? select : el("p", { class: "note" }, info.drawables[0]?.name || "Model"), body);
  if (info.drawables.length) await render();
  else say("No drawable could be read from this file.");
}

function showTextures(info) {
  const section = textureList(info.textures, null, `Textures (${info.textures.length})`);
  side.replaceChildren(section || el("p", { class: "note" }, "No textures."));
  side.querySelector("button")?.click();
}

// Playback controls under the clip list, bound to the pose on screen.
const player = {
  play: el("button", { type: "button", disabled: "" }, "Pause"),
  scrub: el("input", { type: "range", min: "0", max: "0", value: "0", "aria-label": "Frame", disabled: "" }),
  time: el("output", {}, ""),
};

function showFrame(f) {
  scene.frame = f;
  player.scrub.value = String(f);
  player.time.textContent = `${((f / Math.max(scene.frames - 1, 1)) * scene.seconds).toFixed(2)} / ${scene.seconds.toFixed(2)} s`;
  draw();
}

function playing(on) {
  cancelAnimationFrame(scene.timer);
  scene.playing = on;
  player.play.textContent = on ? "Pause" : "Play";
  if (!on) return;
  // Frames are spread evenly over the clip: the clock picks the frame.
  const start = performance.now() - (scene.frame / Math.max(scene.frames - 1, 1)) * scene.seconds * 1000;
  const tick = (now) => {
    const t = scene.seconds > 0 ? (((now - start) / 1000) % scene.seconds) / scene.seconds : 0;
    showFrame(Math.round(t * (scene.frames - 1)));
    scene.timer = requestAnimationFrame(tick);
  };
  scene.timer = requestAnimationFrame(tick);
}

player.play.addEventListener("click", () => scene?.kind === "pose" && playing(!scene.playing));
player.scrub.addEventListener("input", () => {
  if (scene?.kind !== "pose") return;
  playing(false);
  showFrame(Number(player.scrub.value));
});

function showPose(p, name) {
  freeScene();
  player.play.disabled = player.scrub.disabled = true;
  player.time.textContent = "";
  if (p.kind === "notPed") {
    say(p.total === 0
      ? `${name}: moves no body bone (face, camera or other tracks only), so there is nothing to show on the stick figure.`
      : `${name}: ${p.matched} of ${p.total} bone tracks are on the freemode ped, so it is not played (a clip for an object or another skeleton).`);
    draw();
    return;
  }
  const positions = new Float32Array(bytesOf(p.positions).buffer);
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < positions.length; i += 3)
    for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k], positions[i + k]);
      hi[k] = Math.max(hi[k], positions[i + k]);
    }
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  const vb = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, vb);
  gl.bufferData(gl.ARRAY_BUFFER, p.joints * 12, gl.DYNAMIC_DRAW);
  const at = gl.getAttribLocation(lineProgram, "pos");
  gl.enableVertexAttribArray(at);
  gl.vertexAttribPointer(at, 3, gl.FLOAT, false, 0, 0);
  const ib = gl.createBuffer();
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib);
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(p.lines.flat()), gl.STATIC_DRAW);
  const center = [0, 1, 2].map((k) => (lo[k] + hi[k]) / 2);
  const radius = Math.max(Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) / 2, 0.3);
  scene = { kind: "pose", vao, buffers: [vb, ib], count: p.lines.length * 2, center, radius, positions, joints: p.joints, frames: p.frames, seconds: p.seconds, frame: 0, playing: false, timer: 0 };
  player.scrub.max = String(p.frames - 1);
  player.play.disabled = player.scrub.disabled = false;
  const notes = [];
  if (p.matched < p.total) notes.push(`${p.total - p.matched} of ${p.total} bone tracks are not on the freemode ped`);
  if (p.skipped) notes.push(`${p.skipped} ${p.skipped === 1 ? "value uses" : "values use"} a packing not decoded yet and ${p.skipped === 1 ? "stays" : "stay"} at rest`);
  say(`${name} on mp_m_freemode_01, ${p.frames} frames.` + (notes.length ? ` ${notes.join("; ")}.` : "") + " Drag to turn, wheel to zoom.");
  showFrame(0);
  playing(true);
}

function showClips(info) {
  const list = el("ul", { class: "list" });
  let first = null;
  info.clips.forEach((c, i) => {
    const name = c.name ?? `(hash ${c.hash})`;
    const parts = c.parts > 1 ? ` · ${c.parts} parts` : "";
    const b = el("button", { type: "button", "aria-pressed": "false" }, el("span", {}, name), el("small", {}, (c.seconds == null ? "?" : `${c.seconds.toFixed(2)} s`) + parts));
    b.addEventListener("click", async () => {
      pick(side, b);
      say(`Loading ${name}…`);
      try {
        showPose(await ask({ part: "pose", clip: i }), name);
      } catch (err) {
        freeScene();
        draw();
        say(`${name}: ${err.message}`);
      }
    });
    list.append(el("li", {}, b));
    first ??= b;
  });
  const controls = el("div", { class: "player" }, player.play, player.scrub, player.time);
  side.replaceChildren(el("section", {}, el("h2", {}, `Clips (${info.clips.length})`), list), controls);
  say("Names as scripts use them (TaskPlayAnim, PlayEntityAnim).");
  if (gl) first?.click();
}

async function main() {
  if (!gl) {
    say("WebGL 2 is not available here.");
  }
  let info;
  try {
    info = await ask({ part: "info" });
  } catch (err) {
    say(err.message);
    return;
  }
  switch (info.kind) {
    case "encrypted":
      canvas.hidden = true;
      say("Encrypted (FiveM Asset Escrow): no preview. The file is not read past its first bytes.");
      break;
    case "unreadable":
      canvas.hidden = true;
      say(`Not readable: ${info.reason}.`);
      break;
    case "model":
      if (gl) await showModel(info);
      break;
    case "textures":
      if (gl) showTextures(info);
      break;
    case "clips":
      showClips(info);
      break;
    default:
      canvas.hidden = true;
      say("This file type has no preview yet.");
  }
}

main();
