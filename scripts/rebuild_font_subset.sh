#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SRC_FONT="${ROOT_DIR}/assets/fonts/NotoSansSC-VF.ttf"
OUT_FONT="${ROOT_DIR}/assets/fonts/NotoSansSC-MBTI.ttf"

if ! command -v hb-subset >/dev/null 2>&1; then
  echo "error: hb-subset (HarfBuzz) is required to rebuild NotoSansSC-MBTI.ttf" >&2
  exit 1
fi

if [[ ! -f "${SRC_FONT}" ]]; then
  echo "error: source variable font not found at ${SRC_FONT}" >&2
  exit 1
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT
CODEPOINTS_FILE="${TMP_DIR}/unicodes.txt"

python3 - "${ROOT_DIR}/src" "${CODEPOINTS_FILE}" <<'PY'
import pathlib, sys

src_dir = pathlib.Path(sys.argv[1])
out_path = pathlib.Path(sys.argv[2])

chars = set()
# Always include printable ASCII + common Chinese punctuation and typographic symbols
for cp in range(0x20, 0x7F):
    chars.add(cp)
for extra in "—–…·•◦◉◈♡☼◌△→←⇄›‹✓✕⚠∞×÷±≤≥≈≠「」『』【】（）《》〈〉、。，；：？！“”‘’％℃①②③④⑤⑥⑦⑧⑨⑩":
    chars.add(ord(extra))

for rs_file in sorted(src_dir.rglob("*.rs")):
    text = rs_file.read_text(encoding="utf-8")
    for ch in text:
        cp = ord(ch)
        if cp >= 0x20 and cp != 0x7F:
            chars.add(cp)

with out_path.open("w", encoding="utf-8") as fh:
    for cp in sorted(chars):
        fh.write(f"U+{cp:04X}\n")

print(f"Collected {len(chars)} unique Unicode codepoints from src/**/*.rs")
PY

hb-subset "${SRC_FONT}" \
  --unicodes-file="${CODEPOINTS_FILE}" \
  --variations="wght=400" \
  --layout-features='*' \
  --no-hinting \
  -o "${OUT_FONT}"

ls -lh "${OUT_FONT}"
