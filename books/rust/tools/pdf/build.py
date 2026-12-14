#!/usr/bin/env python3
"""Сборка книжного PDF из markdown учебника.

Требования: pandoc, weasyprint, node/npx (для диаграмм Mermaid).
  sudo apt install pandoc weasyprint    # или pip install weasyprint
  # mermaid-cli подтянется через npx автоматически

Запуск:
  python3 tools/pdf/build.py

Результат: Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.pdf в корне репозитория.

Что делает:
  1. Читает markdown-книгу.
  2. Убирает дублирующее ручное «Содержание» и титульные строки.
  3. Рендерит диаграммы Mermaid в PNG (кэшируются в tools/pdf/img/).
  4. Преобразует GitHub-алерты ( > [!NOTE] … ) и <details> в размеченные блоки.
  5. pandoc(markdown -> HTML) + WeasyPrint(HTML -> PDF) с книжными разрывами
     страниц (части/главы/приложения — с новой страницы, оглавление — отдельно).
"""
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))

SRC = os.path.join(ROOT, "Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.md")
OUT_PDF = os.path.join(ROOT, "Rust_uchebnik_ot_tranzistorov_do_bezopasnosti.pdf")
IMG = os.path.join(HERE, "img")
MMD = os.path.join(HERE, "mmd")

os.makedirs(IMG, exist_ok=True)
os.makedirs(MMD, exist_ok=True)

with open(SRC, encoding="utf-8") as f:
    text = f.read()

# --- 1. Отрезаем титул (делаем свою обложку) ---
text = text[text.index("## Предисловие"):]

# --- 2. Убираем ручное оглавление (его заменит автогенерируемое) ---
text = re.sub(
    r"\n---\n\n## Содержание[\s\S]*?\n---\n\n# Введение\. Рабочая среда",
    "\n\n# Введение. Рабочая среда",
    text,
)

# --- 3. Mermaid -> PNG ---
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
        text = text.replace(f"@@MERMAID{i}@@", f"\n![](img/d{i}.png)\n")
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
        text = text.replace(f"@@MERMAID{i}@@", f"\n![](img/d{i}.png)\n")
    else:
        print(f"  ! mermaid {i} failed: {r.stderr.strip()[-200:]}")
        text = text.replace(f"@@MERMAID{i}@@", "```\n" + code + "\n```")
print(f"диаграмм отрендерено: {ok}/{len(mermaid_blocks)}")

# --- 4a. <details> -> fenced div .solution ---
def repl_details(m):
    summary = re.sub(r"<[^>]+>", "", m.group(1))
    summary = re.sub(r"\s*\(нажмите.*?\)", "", summary).strip()
    return f"::: {{.solution}}\n\n**{summary}**\n\n{m.group(2).strip(chr(10))}\n\n:::"


text = re.sub(r"<details>\s*<summary>(.*?)</summary>(.*?)</details>",
              repl_details, text, flags=re.S)

# --- 4b. GitHub-алерты -> fenced div .callout (построчно, вне кода) ---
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

# --- 4c. Убираем горизонтальные разделители '---' вне кода ---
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

with open(os.path.join(HERE, "book.md"), "w", encoding="utf-8") as f:
    f.write(text)

# --- 5. pandoc ---
r = subprocess.run([
    "pandoc", "book.md", "-o", "book.html", "--standalone",
    "--toc", "--toc-depth=2", "--template=template.html",
    "--from=markdown-smart", "--highlight-style=tango", "--resource-path=.",
    "--metadata", "lang=ru",
    "--metadata", "title=Rust: от транзисторов до безопасности",
], cwd=HERE, capture_output=True, text=True)
if r.returncode != 0:
    print("pandoc error:\n", r.stderr)
    sys.exit(1)

# --- 6. weasyprint ---
r = subprocess.run(["weasyprint", "book.html", OUT_PDF], cwd=HERE,
                   capture_output=True, text=True)
if r.returncode != 0:
    print("weasyprint error:\n", r.stderr[-2000:])
    sys.exit(1)

print(f"PDF готов: {OUT_PDF} ({os.path.getsize(OUT_PDF)/1024:.0f} КБ)")
