#!/usr/bin/env python3
"""Procedural glTF 2.0 (.glb) mesh generator for VIper Black Ops Zombies.

Generates compact, valid, Cook-Torrance PBR glTF 2.0 binary meshes in GTA Z-up
coordinates (1 unit = 1 metre) with normals and PBR materials:
  - assets/perk_juggernog.glb   : Red Juggernog Perk-a-Cola machine
  - assets/perk_speedcola.glb   : Green Speed Cola Perk-a-Cola machine
  - assets/perk_doubletap.glb   : Amber Double Tap Perk-a-Cola machine
  - assets/perk_quickrevive.glb : Cyan Quick Revive Perk-a-Cola machine
  - assets/perk_staminup.glb    : Yellow Stamin-Up Perk-a-Cola machine
  - assets/mystery_box.glb      : Mystery Gun Box wooden/gold chest
  - assets/mystery_beam.glb     : Tall translucent vertical sky beam
  - assets/barricade_frame.glb  : Side posts for perimeter barricade window/fence
  - assets/barricade_plank.glb  : Single wooden barricade board (stacked 0..6)
  - assets/powerup_orb.glb      : Glowing rotating power-up pickup crystal
  - assets/perimeter_pylon.glb  : Arena boundary glowing perimeter pillar
  - assets/hellhound_aura.glb   : Fiery crimson Hellhound glow ring
  - assets/boss_crown.glb       : Mini-Boss crimson/gold overhead indicator
"""

import json
import math
import os
import struct


def build_glb(positions, normals, indices, base_color, metallic=0.35, roughness=0.45,
              emissive=(0.0, 0.0, 0.0), alpha_mode="OPAQUE", double_sided=False):
    pos_bytes = struct.pack(f"<{len(positions) * 3}f", *[c for p in positions for c in p])
    nrm_bytes = struct.pack(f"<{len(normals) * 3}f", *[c for n in normals for c in n])
    idx_bytes = struct.pack(f"<{len(indices)}H", *indices)

    def pad4(b):
        rem = len(b) % 4
        return b if rem == 0 else b + b"\x00" * (4 - rem)

    pos_off = 0
    pos_len = len(pos_bytes)
    nrm_off = len(pad4(pos_bytes))
    nrm_len = len(nrm_bytes)
    bin_body = pad4(pos_bytes) + pad4(nrm_bytes)
    idx_off = len(bin_body)
    idx_len = len(idx_bytes)
    bin_body = pad4(bin_body + idx_bytes)

    xs = [p[0] for p in positions]
    ys = [p[1] for p in positions]
    zs = [p[2] for p in positions]

    mat = {
        "pbrMetallicRoughness": {
            "baseColorFactor": list(base_color),
            "metallicFactor": metallic,
            "roughnessFactor": roughness,
        },
        "emissiveFactor": list(emissive),
        "doubleSided": double_sided,
    }
    if alpha_mode != "OPAQUE":
        mat["alphaMode"] = alpha_mode

    gltf = {
        "asset": {"version": "2.0", "generator": "viper-black-ops-zombies"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0}],
        "meshes": [{
            "primitives": [{
                "attributes": {"POSITION": 0, "NORMAL": 1},
                "indices": 2,
                "material": 0,
            }]
        }],
        "materials": [mat],
        "buffers": [{"byteLength": len(bin_body)}],
        "bufferViews": [
            {"buffer": 0, "byteOffset": pos_off, "byteLength": pos_len, "target": 34962},
            {"buffer": 0, "byteOffset": nrm_off, "byteLength": nrm_len, "target": 34962},
            {"buffer": 0, "byteOffset": idx_off, "byteLength": idx_len, "target": 34963},
        ],
        "accessors": [
            {
                "bufferView": 0,
                "componentType": 5126,
                "count": len(positions),
                "type": "VEC3",
                "min": [min(xs), min(ys), min(zs)],
                "max": [max(xs), max(ys), max(zs)],
            },
            {
                "bufferView": 1,
                "componentType": 5126,
                "count": len(normals),
                "type": "VEC3",
            },
            {
                "bufferView": 2,
                "componentType": 5123,
                "count": len(indices),
                "type": "SCALAR",
            },
        ],
    }

    json_bytes = json.dumps(gltf, separators=(",", ":")).encode("utf-8")
    while len(json_bytes) % 4 != 0:
        json_bytes += b" "

    total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_body)
    header = struct.pack("<4sII", b"glTF", 2, total_len)
    json_chunk = struct.pack("<I4s", len(json_bytes), b"JSON") + json_bytes
    bin_chunk = struct.pack("<I4s", len(bin_body), b"BIN\x00") + bin_body
    return header + json_chunk + bin_chunk


def add_box(pos, nrm, idx, cx, cy, cz, sx, sy, sz):
    hx, hy, hz = sx * 0.5, sy * 0.5, sz * 0.5
    faces = [
        # +X
        ((1, 0, 0), [(cx + hx, cy - hy, cz - hz), (cx + hx, cy + hy, cz - hz),
                     (cx + hx, cy + hy, cz + hz), (cx + hx, cy - hy, cz + hz)]),
        # -X
        ((-1, 0, 0), [(cx - hx, cy + hy, cz - hz), (cx - hx, cy - hy, cz - hz),
                      (cx - hx, cy - hy, cz + hz), (cx - hx, cy + hy, cz + hz)]),
        # +Y
        ((0, 1, 0), [(cx + hx, cy + hy, cz - hz), (cx - hx, cy + hy, cz - hz),
                     (cx - hx, cy + hy, cz + hz), (cx + hx, cy + hy, cz + hz)]),
        # -Y
        ((0, -1, 0), [(cx - hx, cy - hy, cz - hz), (cx + hx, cy - hy, cz - hz),
                      (cx + hx, cy - hy, cz + hz), (cx - hx, cy - hy, cz + hz)]),
        # +Z
        ((0, 0, 1), [(cx - hx, cy - hy, cz + hz), (cx + hx, cy - hy, cz + hz),
                     (cx + hx, cy + hy, cz + hz), (cx - hx, cy + hy, cz + hz)]),
        # -Z
        ((0, 0, -1), [(cx - hx, cy + hy, cz - hz), (cx + hx, cy + hy, cz - hz),
                      (cx + hx, cy - hy, cz - hz), (cx - hx, cy - hy, cz - hz)]),
    ]
    for normal, verts in faces:
        base = len(pos)
        for v in verts:
            pos.append(v)
            nrm.append(normal)
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3])


def add_cylinder(pos, nrm, idx, cx, cy, z0, z1, r0, r1, segs=16):
    base = len(pos)
    for z, r in ((z0, r0), (z1, r1)):
        for s in range(segs):
            a = 2.0 * math.pi * s / segs
            ca, sa = math.cos(a), math.sin(a)
            pos.append((cx + r * ca, cy + r * sa, z))
            nrm.append((ca, sa, 0.0))
    for s in range(segs):
        sn = (s + 1) % segs
        a, b = base + s, base + sn
        c, d = base + segs + s, base + segs + sn
        idx.extend([a, b, c, b, d, c])


def add_torus_ring(pos, nrm, idx, cz, major_r, minor_r, segs=24, tube=8):
    base = len(pos)
    for i in range(segs):
        u = 2.0 * math.pi * i / segs
        cu, su = math.cos(u), math.sin(u)
        for j in range(tube):
            v = 2.0 * math.pi * j / tube
            cv, sv = math.cos(v), math.sin(v)
            r = major_r + minor_r * cv
            pos.append((r * cu, r * su, cz + minor_r * sv))
            nrm.append((cv * cu, cv * su, sv))
    for i in range(segs):
        inext = (i + 1) % segs
        for j in range(tube):
            jnext = (j + 1) % tube
            a = base + i * tube + j
            b = base + inext * tube + j
            c = base + i * tube + jnext
            d = base + inext * tube + jnext
            idx.extend([a, b, c, b, d, c])


def make_perk_machine(base_rgba, emissive_rgb):
    pos, nrm, idx = [], [], []
    # Base plinth + vending cabinet + angled crown topper
    add_box(pos, nrm, idx, 0.0, 0.0, 0.10, 1.08, 0.86, 0.20)
    add_box(pos, nrm, idx, 0.0, 0.0, 1.15, 0.96, 0.76, 1.90)
    add_box(pos, nrm, idx, 0.0, 0.0, 2.25, 1.06, 0.84, 0.34)
    # Glowing beacon orb on top
    add_cylinder(pos, nrm, idx, 0.0, 0.0, 2.42, 2.85, 0.26, 0.10, segs=12)
    return build_glb(
        pos, nrm, idx,
        base_color=base_rgba,
        metallic=0.55,
        roughness=0.28,
        emissive=emissive_rgb,
    )


def make_mystery_box():
    pos, nrm, idx = [], [], []
    # Classic long chest + lid + side handles
    add_box(pos, nrm, idx, 0.0, 0.0, 0.42, 2.10, 0.84, 0.84)
    add_box(pos, nrm, idx, 0.0, 0.0, 0.92, 2.18, 0.90, 0.18)
    add_box(pos, nrm, idx, -1.10, 0.0, 0.48, 0.12, 0.42, 0.22)
    add_box(pos, nrm, idx, 1.10, 0.0, 0.48, 0.12, 0.42, 0.22)
    return build_glb(
        pos, nrm, idx,
        base_color=(0.48, 0.32, 0.14, 1.0),
        metallic=0.45,
        roughness=0.42,
        emissive=(0.18, 0.45, 0.58),
    )


def make_mystery_beam():
    pos, nrm, idx = [], [], []
    add_cylinder(pos, nrm, idx, 0.0, 0.0, 0.95, 36.0, 0.35, 0.65, segs=16)
    return build_glb(
        pos, nrm, idx,
        base_color=(0.25, 0.85, 1.0, 0.26),
        metallic=0.0,
        roughness=0.15,
        emissive=(0.22, 0.82, 1.0),
        alpha_mode="BLEND",
        double_sided=True,
    )


def make_barricade_frame():
    pos, nrm, idx = [], [], []
    # Left & right vertical timber posts + top lintel
    add_box(pos, nrm, idx, -1.25, 0.0, 1.10, 0.18, 0.18, 2.20)
    add_box(pos, nrm, idx, 1.25, 0.0, 1.10, 0.18, 0.18, 2.20)
    add_box(pos, nrm, idx, 0.0, 0.0, 2.22, 2.74, 0.22, 0.18)
    return build_glb(
        pos, nrm, idx,
        base_color=(0.28, 0.20, 0.13, 1.0),
        metallic=0.15,
        roughness=0.75,
        emissive=(0.06, 0.04, 0.02),
    )


def make_barricade_plank():
    pos, nrm, idx = [], [], []
    add_box(pos, nrm, idx, 0.0, 0.0, 0.0, 2.48, 0.10, 0.20)
    return build_glb(
        pos, nrm, idx,
        base_color=(0.66, 0.44, 0.22, 1.0),
        metallic=0.05,
        roughness=0.68,
        emissive=(0.10, 0.06, 0.02),
    )


def make_powerup_orb():
    pos, nrm, idx = [], [], []
    # Glowing emerald-gold diamond octahedron
    verts = [
        (0.0, 0.0, 0.65),
        (0.45, 0.0, 0.0),
        (0.0, 0.45, 0.0),
        (-0.45, 0.0, 0.0),
        (0.0, -0.45, 0.0),
        (0.0, 0.0, -0.65),
    ]
    tris = [
        (0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 1),
        (5, 2, 1), (5, 3, 2), (5, 4, 3), (5, 1, 4),
    ]
    for a, b, c in tris:
        va, vb, vc = verts[a], verts[b], verts[c]
        ux, uy, uz = vb[0] - va[0], vb[1] - va[1], vb[2] - va[2]
        vx, vy, vz = vc[0] - va[0], vc[1] - va[1], vc[2] - va[2]
        nx = uy * vz - uz * vy
        ny = uz * vx - ux * vz
        nz = ux * vy - uy * vx
        ln = math.sqrt(nx * nx + ny * ny + nz * nz) or 1.0
        n = (nx / ln, ny / ln, nz / ln)
        base = len(pos)
        pos.extend([va, vb, vc])
        nrm.extend([n, n, n])
        idx.extend([base, base + 1, base + 2])
    return build_glb(
        pos, nrm, idx,
        base_color=(0.35, 1.0, 0.42, 0.92),
        metallic=0.2,
        roughness=0.15,
        emissive=(0.28, 0.98, 0.35),
        alpha_mode="BLEND",
    )


def make_perimeter_pylon():
    pos, nrm, idx = [], [], []
    add_cylinder(pos, nrm, idx, 0.0, 0.0, 0.0, 2.6, 0.16, 0.08, segs=10)
    add_torus_ring(pos, nrm, idx, 2.45, 0.24, 0.06, segs=16, tube=6)
    return build_glb(
        pos, nrm, idx,
        base_color=(0.95, 0.22, 0.15, 0.72),
        metallic=0.2,
        roughness=0.3,
        emissive=(0.92, 0.18, 0.08),
        alpha_mode="BLEND",
    )


def make_hellhound_aura():
    pos, nrm, idx = [], [], []
    add_torus_ring(pos, nrm, idx, 0.45, 0.78, 0.10, segs=20, tube=6)
    return build_glb(
        pos, nrm, idx,
        base_color=(1.0, 0.28, 0.05, 0.85),
        metallic=0.0,
        roughness=0.2,
        emissive=(1.0, 0.24, 0.04),
        alpha_mode="BLEND",
    )


def make_boss_crown():
    pos, nrm, idx = [], [], []
    add_torus_ring(pos, nrm, idx, 2.25, 0.58, 0.11, segs=20, tube=6)
    add_torus_ring(pos, nrm, idx, 0.25, 1.05, 0.08, segs=20, tube=6)
    return build_glb(
        pos, nrm, idx,
        base_color=(1.0, 0.12, 0.22, 0.90),
        metallic=0.3,
        roughness=0.2,
        emissive=(1.0, 0.12, 0.18),
        alpha_mode="BLEND",
    )


def main():
    out = os.path.join(os.path.dirname(__file__), "..", "assets")
    os.makedirs(out, exist_ok=True)
    files = {
        "perk_juggernog.glb": make_perk_machine((0.88, 0.12, 0.12, 1.0), (0.65, 0.06, 0.06)),
        "perk_speedcola.glb": make_perk_machine((0.12, 0.82, 0.28, 1.0), (0.08, 0.62, 0.18)),
        "perk_doubletap.glb": make_perk_machine((0.95, 0.58, 0.10, 1.0), (0.72, 0.42, 0.05)),
        "perk_quickrevive.glb": make_perk_machine((0.14, 0.72, 0.96, 1.0), (0.10, 0.55, 0.85)),
        "perk_staminup.glb": make_perk_machine((0.96, 0.86, 0.12, 1.0), (0.75, 0.66, 0.06)),
        "mystery_box.glb": make_mystery_box(),
        "mystery_beam.glb": make_mystery_beam(),
        "barricade_frame.glb": make_barricade_frame(),
        "barricade_plank.glb": make_barricade_plank(),
        "powerup_orb.glb": make_powerup_orb(),
        "perimeter_pylon.glb": make_perimeter_pylon(),
        "hellhound_aura.glb": make_hellhound_aura(),
        "boss_crown.glb": make_boss_crown(),
    }
    total = 0
    for name, data in files.items():
        path = os.path.join(out, name)
        with open(path, "wb") as f:
            f.write(data)
        total += len(data)
        print(f"wrote {name}: {len(data)} bytes")
    print(f"total: {total} bytes ({total / 1024:.1f} KiB)")


if __name__ == "__main__":
    main()
