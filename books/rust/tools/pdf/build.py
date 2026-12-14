#!/usr/bin/env python3
"""Build a book-formatted PDF from the textbook markdown.

Usage:
    python3 tools/pdf/build.py [en|ru]     # default: en

Requirements: pandoc, weasyprint, node/npx (for Mermaid diagrams).
    sudo apt install pandoc weasyprint    # or pip install weasyprint

Output: books/rust/<base>.pdf  (in the same folder as the markdown source).

Pipeline:
  1. Read the markdown book.
  2. Drop the manual TOC and title lines (the template supplies the cover).
  3. Render Mermaid diagrams to PNG (cached per language in tools/pdf/img/<lang>/).
  4. Convert GitHub alert callouts (> [!NOTE] ...) and <details> into styled blocks.
  5. pandoc (markdown -> HTML) + WeasyPrint (HTML -> PDF) with book page breaks
     (parts/chapters/appendices start on a new page; contents on its own page).
"""
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))

LANGS = {
    "ru": {
        "base": "Rust_uchebnik_ot_tranzistorov_do_bezopasnosti",
        "template": "template.html",
        "title": "Rust: от транзисторов до безопасности",
    },
    "en": {
        "base": "Rust_from_transistors_to_security",
        "template": "template.en.html",
        "title": "Rust: From Transistors to Security",
    },
}

lang = sys.argv[1] if len(sys.argv) > 1 else "en"
if lang not in LANGS:
    sys.exit(f"unknown language {lang!r}; use one of {list(LANGS)}")
cfg = LANGS[lang]

SRC = os.path.join(ROOT, cfg["base"] + ".md")
OUT_PDF = os.path.join(ROOT, cfg["base"] + ".pdf")
IMG = os.path.join(HERE, "img", lang)
MMD = os.path.join(HERE, "mmd", lang)

os.makedirs(IMG, exist_ok=True)
os.makedirs(MMD, exist_ok=True)

with open(SRC, encoding="utf-8") as f:
    text = f.read()

# --- 1. Drop the title (the cover is produced by the template) ---
_lines = text.split("\n")
_cut = 0
for _i, _l in enumerate(_lines):
    if _l.startswith("## "):
        _cut = _i
        break
text = "\n".join(_lines[_cut:])

# --- 2. Drop the manual table of contents (pandoc generates its own) ---
text = re.sub(
    r"\n---\n\n## (?:Содержание|Contents|Table of Contents)[\s\S]*?\n---\n\n# ",
    "\n\n# ",
    text,
    count=1,
)

# --- 3. Mermaid -> PNG (per-language cache) ---
mermaid_blocks = []


def stash_mermaid(m):
    idx = len(mermaid_blocks)
    mermaid_blocks.append(m.group(1).strip())
    return f"@@MERMAID{idx}@@"


text = re.sub(r"```mermaid\n(.*?)```", stash_mermaid, text, flags=re.S)

with open(os.path.join(HERE, "puppeteer.json"), "w") as f:
    json.dump({"args": ["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"]}, f)

ok = 0
for i, code in enumerate(mermaid_blocks):
    mmd_path = os.path.join(MMD, f"d{i}.mmd")
    png_path = os.path.join(IMG, f"d{i}.png")
    with open(mmd_path, "w", encoding="utf-8") as f:
        f.write(code + "\n")
    if os.path.exists(png_path) and os.path.getsize(png_path) > 0:
        ok += 1
        text = text.replace(f"@@MERMAID{i}@@", f"\n![](img/{lang}/d{i}.png)\n")
        continue
    cmd = [
        "npx", "-y", "@mermaid-js/mermaid-cli@11",
        "-i", mmd_path, "-o", png_path,
        "-b", "white", "-s", "3",
        "-p", os.path.join(HERE, "puppeteer.json"),
    ]
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode == 0 and os.path.exists(png_path):
        ok += 1
        text = text.replace(f"@@MERMAID{i}@@", f"\n![](img/{lang}/d{i}.png)\n")
    else:
        print(f"  ! mermaid {i} failed: {r.stderr.strip()[-200:]}")
        text = text.replace(f"@@MERMAID{i}@@", "```\n" + code + "\n```")
print(f"diagrams rendered: {ok}/{len(mermaid_blocks)}")

# --- 4a. <details> -> fenced div .solution ---
def repl_details(m):
    summary = re.sub(r"<[^>]+>", "", m.group(1))
    summary = re.sub(r"\s*\((?:нажмите|click)[^)]*\)", "", summary).strip()
    return f"::: {{.solution}}\n\n**{summary}**\n\n{m.group(2).strip(chr(10))}\n\n:::"


text = re.sub(r"<details>\s*<summary>(.*?)</summary>(.*?)</details>",
              repl_details, text, flags=re.S)

# --- 4b. GitHub alerts -> fenced div .callout (line-based, outside code) ---
lines = text.split("\n")
out, i, in_code = [], 0, False
alert_re = re.compile(r"^>\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*(.*)$", re.I)
while i < len(lines):
    line = lines[i]
    if line.lstrip().startswith("```"):
        in_code = not in_code
        out.append(line)
        i += 1
        continue
    m = None if in_code else alert_re.match(line)
    if m:
        typ = m.group(1).upper()
        title = m.group(2).strip()
        body = []
        i += 1
        while i < len(lines) and lines[i].startswith(">"):
            b = lines[i][1:]
            body.append(b[1:] if b.startswith(" ") else b)
            i += 1
        while body and body[-1].strip() == "":
            body.pop()
        label = f"**{typ}.**" + (f" {title}" if title else "")
        out += [f"::: {{.callout .{typ.lower()}}}", "", label, "", *body, "", ":::"]
    else:
        out.append(line)
        i += 1
text = "\n".join(out)

# --- 4c. Drop horizontal rules ('---') outside code ---
lines = text.split("\n")
out, in_code = [], False
for ln in lines:
    if ln.lstrip().startswith("```"):
        in_code = not in_code
        out.append(ln)
        continue
    if not in_code and re.fullmatch(r"\s*-{3,}\s*", ln):
        continue
    out.append(ln)
text = "\n".join(out)

with open(os.path.join(HERE, f"book.{lang}.md"), "w", encoding="utf-8") as f:
    f.write(text)

# --- 5. pandoc ---
html = os.path.join(HERE, f"book.{lang}.html")
r = subprocess.run([
    "pandoc", f"book.{lang}.md", "-o", f"book.{lang}.html", "--standalone",
    "--toc", "--toc-depth=2", f"--template={cfg['template']}",
    "--from=markdown-smart", "--highlight-style=tango", "--resource-path=.",
    "--metadata", f"lang={lang}",
    "--metadata", f"title={cfg['title']}",
], cwd=HERE, capture_output=True, text=True)
if r.returncode != 0:
    print("pandoc error:\n", r.stderr)
    sys.exit(1)

# --- 6. weasyprint ---
r = subprocess.run(["weasyprint", html, OUT_PDF], cwd=HERE,
                   capture_output=True, text=True)
if r.returncode != 0:
    print("weasyprint error:\n", r.stderr[-2000:])
    sys.exit(1)

print(f"PDF ready: {OUT_PDF} ({os.path.getsize(OUT_PDF)/1024:.0f} KB)")
