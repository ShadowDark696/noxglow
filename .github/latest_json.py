import json
import sys
from datetime import UTC, datetime
from pathlib import Path

ASSETS = Path(sys.argv[1])
TAG = sys.argv[2]
BASE = f"https://github.com/ShadowDark696/noxglow/releases/download/{TAG}"
TARGETS = {
    "windows-x86_64": "-setup.exe",
    "darwin-aarch64": ".app.tar.gz",
    "linux-x86_64": ".AppImage",
}

platforms = {}
for target, suffix in TARGETS.items():
    for bundle in ASSETS.glob(f"*{suffix}"):
        signature = bundle.with_name(bundle.name + ".sig")
        if signature.exists():
            platforms[target] = {
                "signature": signature.read_text().strip(),
                "url": f"{BASE}/{bundle.name.replace(' ', '.')}",
            }
            break

print(
    json.dumps(
        {
            "version": TAG.lstrip("v"),
            "notes": Path("docs/release-notes.md").read_text(encoding="utf-8"),
            "pub_date": datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
            "platforms": platforms,
        },
        indent=2,
    )
)
