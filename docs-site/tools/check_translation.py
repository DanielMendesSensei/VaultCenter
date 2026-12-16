"""Compare a translated documentation folder with the Portuguese source.

Usage: python3 docs-site/tools/check_translation.py <locale> [<locale>...]

For every page it checks that the translation keeps what must not change:
heading ids, fenced code blocks, inline code, link and image targets,
Lucide shortcodes, HTML tags and admonition types. It also requires a
front matter title, the i18n/<locale>.json file with every key, and no
em dash or en dash in the text. Exit code 0 means every check passed.
"""
from __future__ import annotations

import json
import re
import sys
from collections import Counter
from pathlib import Path

SITE = Path(__file__).resolve().parent.parent
SOURCE = SITE / "docs" / "pt-BR"
FENCE = re.compile(r"^( *)```.*?^\1```", re.S | re.M)
HEADING_ID = re.compile(r"\{#([a-z0-9-]+)\}")
LINK = re.compile(r"\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
INLINE_CODE = re.compile(r"(?<!`)`([^`\n]+)`(?!`)")
SHORTCODE = re.compile(r":lucide-[a-z0-9-]+:")
TAG = re.compile(r"</?([a-z]+)\b")
ADMONITION = re.compile(r"^\s*(!!!|\?\?\?\+?)\s+([a-z]+)", re.M)
TABS = re.compile(r'^\s*=== "', re.M)
DASHES = re.compile("[–—]")
I18N_KEYS = [
    "site_description", "ai_notice", "theme_auto", "theme_light", "theme_dark",
    "Primeiros passos", "Guias", "Integrações", "Referência",
    "action.skip", "clipboard.copy", "clipboard.copied", "footer", "footer.next",
    "footer.previous", "header", "meta.source", "nav", "search", "search.placeholder",
    "search.share", "search.reset", "search.result.initializer", "search.result.placeholder",
    "search.result.none", "search.result.one", "search.result.other",
    "search.result.more.one", "search.result.more.other", "search.result.term.missing",
    "select.language", "source", "tabs", "toc", "top",
]


def code_blocks(text: str) -> list[str]:
    return [block.strip() for block in (m.group(0) for m in FENCE.finditer(text))]


def outside_code(text: str) -> str:
    return FENCE.sub("", text)


def title(text: str) -> str | None:
    if not text.startswith("---\n"):
        return None
    head = text[4 : text.find("\n---", 4)]
    match = re.search(r"^title:\s*(.+)$", head, re.M)
    return match.group(1).strip() if match else None


def compare(name: str, src: str, dst: str) -> list[str]:
    problems = []
    if code_blocks(src) != code_blocks(dst):
        problems.append("fenced code blocks differ from the source")
    src_text, dst_text = outside_code(src), outside_code(dst)
    checks = [
        ("heading ids", HEADING_ID),
        ("link or image targets", LINK),
        ("Lucide shortcodes", SHORTCODE),
        ("HTML tags", TAG),
        ("admonition types", ADMONITION),
        ("content tabs", TABS),
    ]
    for label, pattern in checks:
        a, b = Counter(map(str, pattern.findall(src_text))), Counter(map(str, pattern.findall(dst_text)))
        if a != b:
            missing, extra = sorted((a - b).elements()), sorted((b - a).elements())
            problems.append(f"{label} differ: missing {missing[:6]} extra {extra[:6]}")
    a, b = Counter(INLINE_CODE.findall(src_text)), Counter(INLINE_CODE.findall(dst_text))
    if a != b:
        missing = sorted((a - b).elements())
        if missing:
            problems.append(f"inline code missing or changed: {missing[:8]}")
    if title(src) and not title(dst):
        problems.append("front matter title is missing")
    if DASHES.search(dst):
        line = next(i for i, l in enumerate(dst.splitlines(), 1) if DASHES.search(l))
        problems.append(f"em dash or en dash on line {line}; use a comma, colon or parentheses")
    if dst.count("\n#") < src.count("\n#") // 2:
        problems.append("far fewer headings than the source; page looks truncated")
    return [f"{name}: {p}" for p in problems]


def check(locale: str) -> list[str]:
    folder = SITE / "docs" / locale
    problems = []
    for src_file in sorted(SOURCE.glob("*.md")):
        dst_file = folder / src_file.name
        if not dst_file.is_file():
            problems.append(f"{src_file.name}: missing")
            continue
        problems += compare(src_file.name, src_file.read_text(encoding="utf-8"), dst_file.read_text(encoding="utf-8"))
    for extra in sorted(p.name for p in folder.glob("*.md") if not (SOURCE / p.name).exists()):
        problems.append(f"{extra}: not in the source")
    i18n = SITE / "i18n" / f"{locale}.json"
    if not i18n.is_file():
        problems.append(f"i18n/{locale}.json: missing")
    else:
        data = json.loads(i18n.read_text(encoding="utf-8"))
        absent = [key for key in I18N_KEYS if not str(data.get(key, "")).strip()]
        if absent:
            problems.append(f"i18n/{locale}.json: missing keys {absent}")
        if DASHES.search(json.dumps(data, ensure_ascii=False)):
            problems.append(f"i18n/{locale}.json: em dash or en dash")
    return problems


def main() -> int:
    failed = 0
    for locale in sys.argv[1:]:
        problems = check(locale)
        print(f"{locale}: {'OK' if not problems else f'{len(problems)} problem(s)'}")
        for problem in problems:
            print("  " + problem)
        failed += bool(problems)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
