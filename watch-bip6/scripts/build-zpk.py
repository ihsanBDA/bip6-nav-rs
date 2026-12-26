import glob
import io
import json
import os
import zipfile

DIST_DIR = os.path.join(os.path.dirname(__file__), "..", "dist")
OUT_ZPK = os.path.join(os.path.dirname(__file__), "..", "..", "dist", "bip6-nav-bip6.zpk")


def patch_inner(inner_bytes: bytes) -> bytes:
    in_buf = io.BytesIO(inner_bytes)
    out_buf = io.BytesIO()
    with zipfile.ZipFile(in_buf, "r") as zin, zipfile.ZipFile(
        out_buf, "w", compression=zipfile.ZIP_DEFLATED
    ) as zout:
        for item in zin.infolist():
            data = zin.read(item.filename)
            if item.filename == "app.json":
                meta = json.loads(data.decode("utf-8"))
                pkg = meta.get("packageInfo") or {}
                pkg["mode"] = "preview"
                pkg["expiredTime"] = 315360000
                meta["packageInfo"] = pkg
                data = json.dumps(meta, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
            zout.writestr(item, data)
    return out_buf.getvalue()


def main():
    zabs = glob.glob(os.path.join(DIST_DIR, "*.zab"))
    if not zabs:
        raise SystemExit(f"No .zab found in {DIST_DIR}")
    zab_path = zabs[0]
    os.makedirs(os.path.dirname(OUT_ZPK), exist_ok=True)
    with zipfile.ZipFile(zab_path, "r") as zf:
        zpks = [n for n in zf.namelist() if n.endswith(".zpk")]
        if not zpks:
            raise SystemExit(f"No .zpk found inside {zab_path}")
        raw_zpk = zf.read(zpks[0])

    in_buf = io.BytesIO(raw_zpk)
    out_buf = io.BytesIO()
    with zipfile.ZipFile(in_buf, "r") as zin, zipfile.ZipFile(
        out_buf, "w", compression=zipfile.ZIP_DEFLATED
    ) as zout:
        for item in zin.infolist():
            data = zin.read(item.filename)
            if item.filename in ("device.zip", "app-side.zip"):
                data = patch_inner(data)
            zout.writestr(item, data)

    result = out_buf.getvalue()
    with open(OUT_ZPK, "wb") as f:
        f.write(result)
    print(f"Patched Bip 6 preview ZPK -> {OUT_ZPK} ({len(result)} bytes)")


if __name__ == "__main__":
    main()
