import os
import secrets
import shutil
import subprocess
import zipfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "build"
SDK = Path(
    os.environ.get("ANDROID_HOME")
    or Path(os.environ["LOCALAPPDATA"]) / "Android" / "Sdk"
)
TOOLS = SDK / "build-tools" / "36.0.0"
PLATFORM = SDK / "platforms" / "android-34" / "android.jar"
ICON = ROOT.parent / "src-tauri" / "icons" / "app-icon-1024.png"
FONT = Path(os.environ.get("WINDIR", "C:/Windows")) / "Fonts" / "segoeui.ttf"
BACKGROUND = (8, 6, 15, 255)
VERSION_CODE = "1"
VERSION_NAME = "0.1.0"


def run(*command: object) -> None:
    subprocess.run([str(part) for part in command], check=True)


def draw_images(drawables: Path) -> None:
    drawables.mkdir(parents=True, exist_ok=True)
    icon = Image.open(ICON).convert("RGBA")
    icon.resize((96, 96), Image.LANCZOS).save(drawables / "icon.png")
    banner = Image.new("RGBA", (320, 180), BACKGROUND)
    mark = icon.resize((96, 96), Image.LANCZOS)
    banner.alpha_composite(mark, (24, 42))
    font = ImageFont.truetype(str(FONT), 34)
    ImageDraw.Draw(banner).text(
        (132, 66), "Noxglow", font=font, fill=(244, 241, 255, 255)
    )
    banner.save(drawables / "banner.png")


def ensure_keystore(keystore: Path, password_file: Path) -> str:
    if keystore.exists() and password_file.exists():
        return password_file.read_text().strip()
    password = secrets.token_hex(16)
    password_file.write_text(password)
    keystore.unlink(missing_ok=True)
    run(
        "keytool",
        "-genkeypair",
        "-keystore",
        keystore,
        "-storepass",
        password,
        "-keypass",
        password,
        "-alias",
        "noxglow-tv",
        "-keyalg",
        "RSA",
        "-keysize",
        "2048",
        "-validity",
        "10000",
        "-dname",
        "CN=Noxglow TV",
    )
    return password


def build() -> Path:
    shutil.rmtree(OUT / "work", ignore_errors=True)
    work = OUT / "work"
    draw_images(work / "res" / "drawable-xhdpi")
    run(TOOLS / "aapt2.exe", "compile", "--dir", work / "res", "-o", work / "res.zip")
    run(
        TOOLS / "aapt2.exe",
        "link",
        "-o",
        work / "base.apk",
        "-I",
        PLATFORM,
        "--manifest",
        ROOT / "AndroidManifest.xml",
        "--min-sdk-version",
        "21",
        "--target-sdk-version",
        "34",
        "--version-code",
        VERSION_CODE,
        "--version-name",
        VERSION_NAME,
        work / "res.zip",
    )
    classes = work / "classes"
    sources = sorted(str(path) for path in (ROOT / "src").rglob("*.java"))
    run(
        "javac",
        "-source",
        "8",
        "-target",
        "8",
        "-bootclasspath",
        PLATFORM,
        "-d",
        classes,
        *sources,
    )
    dex = work / "dex"
    dex.mkdir()
    compiled = sorted(str(path) for path in classes.rglob("*.class"))
    run(
        TOOLS / "d8.bat",
        "--lib",
        PLATFORM,
        "--min-api",
        "21",
        "--output",
        dex,
        *compiled,
    )
    unaligned = work / "unaligned.apk"
    shutil.copy(work / "base.apk", unaligned)
    with zipfile.ZipFile(unaligned, "a", zipfile.ZIP_DEFLATED) as apk:
        apk.write(dex / "classes.dex", "classes.dex")
    aligned = work / "aligned.apk"
    run(TOOLS / "zipalign.exe", "-f", "4", unaligned, aligned)
    keystore = OUT / "noxglow-tv.keystore"
    password = ensure_keystore(keystore, OUT / "keystore-password")
    final = OUT / "NoxglowTV.apk"
    run(
        TOOLS / "apksigner.bat",
        "sign",
        "--ks",
        keystore,
        "--ks-pass",
        f"pass:{password}",
        "--out",
        final,
        aligned,
    )
    shutil.copy(final, ROOT.parent / "src-tauri" / "resources" / "NoxglowTV.apk")
    return final


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    print(build())
