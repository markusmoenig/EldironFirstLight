"""Import RPGCore modules for a single, self-contained First Light package."""
import argparse
from pathlib import Path

root = Path(__file__).resolve().parents[1]
args = argparse.ArgumentParser(description=__doc__)
args.add_argument("--core", type=Path, default=root.parent / "RPGCore")
args.add_argument("--check", action="store_true")
opts = args.parse_args()
for name in ("rpg-rules", "rpg-color", "rpg-visual"):
    module = name.replace("-", "_")
    src = opts.core / "crates" / name / "src"
    dst = root / "src" / module
    if not (src / "lib.rs").is_file():
        raise SystemExit(f"Missing {src}")
    outputs = set()
    for path in src.rglob("*"):
        if path.suffix not in {".rs", ".wgsl"}:
            continue
        target = dst / ("mod.rs" if path == src / "lib.rs" else path.relative_to(src))
        data = path.read_text().replace("crate::", f"crate::{module}::")
        if path == src / "lib.rs":
            data = "// Generated from RPGCore by tools/sync_core.py. Edit the upstream module.\n" + data
        outputs.add(target)
        if opts.check:
            if not target.exists() or target.read_text() != data:
                raise SystemExit(f"Out of sync: {target}")
        else:
            target.parent.mkdir(exist_ok=True, parents=True)
            target.write_text(data)
    for path in dst.rglob("*"):
        if path.is_file() and path not in outputs:
            raise SystemExit(f"Review obsolete file: {path}")
