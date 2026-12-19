#!/usr/bin/env python3
"""Proof 7's scene: one image element, locked, holding a PNG of about 2 MB (noise and a few shapes: a test, no
drawing of anyone's), written as an .excalidraw file the way a session would make one outside the editor.

  python3 make_scene.py OUT.excalidraw [--mb 2]
"""
import base64, json, os, random, struct, sys, time, zlib

def png(w, h, seed=7):
    rnd = random.Random(seed)
    rows = []
    for y in range(h):
        r = bytearray([0])
        for x in range(w):
            band = (x // 100 + y // 100) % 2
            base = 225 if band else 200
            n = rnd.randrange(0, 30)  # noise, so the file is not tiny
            border = x < 8 or y < 8 or x >= w - 8 or y >= h - 8
            r += bytes([40, 40, 160]) if border else bytes([base - n, base - n, base - n // 2])
        rows.append(bytes(r))
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"".join(rows), 6)) + chunk(b"IEND", b""))

def main():
    out = sys.argv[1]
    mb = float(sys.argv[sys.argv.index("--mb") + 1]) if "--mb" in sys.argv else 2.0
    w, h = 1600, 1000
    data = png(w, h)
    while len(data) < mb * 1e6 * 0.9:
        w, h = int(w * 1.1), int(h * 1.1)
        data = png(w, h)
    now = int(time.time() * 1000)
    file_id = "bg" + str(now)
    el = {
        "id": "background", "type": "image", "x": 0, "y": 0, "width": w / 2, "height": h / 2, "angle": 0,
        "strokeColor": "transparent", "backgroundColor": "transparent", "fillStyle": "solid", "strokeWidth": 1,
        "strokeStyle": "solid", "roughness": 0, "opacity": 100, "groupIds": [], "frameId": None, "roundness": None,
        "seed": 1, "version": 1, "versionNonce": 1, "isDeleted": False, "boundElements": None, "updated": now,
        "link": None, "locked": True, "status": "saved", "fileId": file_id, "scale": [1, 1], "crop": None,
    }
    scene = {
        "type": "excalidraw", "version": 2, "source": "make_scene.py",
        "elements": [el],
        "appState": {"viewBackgroundColor": "#ffffff", "gridSize": None},
        "files": {file_id: {"mimeType": "image/png", "id": file_id, "created": now,
                            "dataURL": "data:image/png;base64," + base64.b64encode(data).decode()}},
    }
    with open(out, "w") as f:
        json.dump(scene, f)
    print(f"{out}: PNG {w}x{h}, {len(data)/1e6:.2f} MB; file {os.path.getsize(out)/1e6:.2f} MB")

if __name__ == "__main__":
    main()
