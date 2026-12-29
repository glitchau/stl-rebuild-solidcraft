"""Lists every design decision by subject: `python -I tools/decision_index.py [WORDS ...]`

Reads DECISIONS.md and decisions/, and sorts each decision under the first subject below whose
words are in its title, or else in its text. With words, it prints only the decisions whose title
has all of them. --write puts the list into decisions/INDEX.md, which a release does; between
releases, run it to see the newest decisions too. A decision that stands under a wrong subject is
mended by better words here, never in the index.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INDEX = os.path.join(ROOT, "decisions", "INDEX.md")

# Subject -> words that begin a word of the title (a regular expression). The first that fits wins,
# so what is most particular comes first.
SUBJECTS = [
    ("The plan, and the older routes", r"slice-based|legacy|older routes|old routes|both pipelines|milestones?\b|the plugin proposes|gaps are reported|routes\b"),
    ("SolidCraft: versions, limits and faults", r"solidcraft('s)? (\d|bugs?|faults?|most)|default cli|holds?\.json"),
    ("Threads, knurls and helices", r"threads?\b|threaded|knurl|helix|helical|coil|spring|wound|screws?\b"),
    ("Lofts and sweeps", r"loft|sweep|swept|path\b|bent (rod|tube)|tube-to-tube|twist"),
    ("Letters and free curves", r"letter|ellips|spline|free curve"),
    ("Shells and hollows", r"shell|hollow|wall thickness"),
    ("Fillets, chamfers and other blends", r"fillet|chamfer|blend|rounds\b|rounded|setback|corner patch|rolling|a round (is|as|that)"),
    ("Holes", r"holes?\b|bores?\b|bored|counterbore|countersink|drill"),
    ("Patterns and mirrors", r"pattern|mirror|copies|rings? of|equal (features|branches|holes)|rows?\b|grid of|staggered|repeat"),
    ("Turned parts and grooves", r"turned|revolve|grooves?\b|lugs?\b|part of a turn|cones?\b|slit"),
    ("Drafted and stepped parts", r"draft|taper|slant|slope|steps?\b|storeys"),
    ("Questions to a person", r"asks? the person|questions?\b|near-tie|choices|choose\b"),
    ("Goldens and measuring", r"goldens?\b|tier|gates?\b|user board|offline score|success is|measured by"),
    ("Time and the search", r"search|budget|fuel|memory|seconds|time\b|faster|jobs?\b|beam|once, and|work\b"),
    ("Entries, forms and replies", r"the form|forms\b|form of|entr(y|ies)|repl(y|ies)|browse|folder|notes?\b|help\b|units?\b|undo|`(read|build|rebuild|analyse|choose)`|agents?\b|workshop"),
    ("The check, gaps and the tester", r"check|gaps?\b|tester|tested|deviation|off the stl|residual|compared?|flex|missing"),
    ("Sketches, sizes and names", r"sketch|dimension|sizes?\b|named?\b|names\b|decimal|constrain|typed?\b|round numbers?|parameters?\b"),
    ("Faces and the mesh", r"faces?\b|mesh|triangles?\b|surfaces?\b|points?\b|axis finder|planes?\b|cylinders?\b|frame\b"),
    ("Bosses, cuts and blocks", r"boss|cuts?\b|pocket|slots?\b|joins?\b|joined|block|base\b|ribs?\b|webs?\b|walls?\b|arms?\b|outline|extru|posts?\b|prism|notch|sheet"),
    ("The repository and how work flows", r"pull request|issue|release|ci\b|github|repository|decision|skill|licen[cs]e|document|guide"),
]
OTHER = "Everything else"


def decisions():
    """(name, title, text, link) of each decision: the numbered ones, then the files by issue and part."""
    with open(os.path.join(ROOT, "DECISIONS.md"), encoding="utf-8") as f:
        text = f.read()
    marks = list(re.finditer(r"(?m)^(\d{3})\. \*\*(.+?)\*\*", text, re.S))
    out = [(m[1], m[2], text[m.end():(marks[k + 1].start() if k + 1 < len(marks) else len(text))], "../DECISIONS.md") for k, m in enumerate(marks)]
    files = [n for n in os.listdir(os.path.join(ROOT, "decisions")) if re.match(r"\d+-p", n)]
    for name in sorted(files, key=lambda n: [(0, int(x), "") if x.isdigit() else (1, 0, x) for x in re.findall(r"\d+|[a-z]+", n)]):
        with open(os.path.join(ROOT, "decisions", name), encoding="utf-8") as f:
            text = f.read()
        over = "overturned by decision" in text.split("\n", 1)[0].lower()
        body = text.split("\n", 1)[1] if over else text
        m = re.search(r"\*\*(.+?)\*\*|^# [^:\n]+: ([^\n]+)", body, re.S)
        head = re.match(r"\s*# [^:\n]+: ([^\n]+)", body)
        title = head[1] if head else m[1] if m else name
        out.append((name[:-3], title + (" *(overturned, or a rule of it)*" if over else ""), body, name))
    return [(n, re.sub(r"\s+", " ", t).strip(), x, link) for n, t, x, link in out]


def subject(title, text):
    title = re.sub(r"^(T\d|#\d+)[^:]*: ", "", title)  # "T3, part 7b: "
    for words in (title, text):
        for name, pattern in SUBJECTS:
            if re.search(rf"(?<![\w-])(?:{pattern})", words, re.I):
                return name
    return OTHER


def index(found):
    groups = {name: [] for name, _ in SUBJECTS}
    groups[OTHER] = []
    for name, title, text, link in found:
        groups[subject(title, text)].append(f"- [{name}]({link}): {title}")
    lines = ["# Decisions by subject", "",
             "Made by `python -I tools/decision_index.py --write` at each release: don't edit it. Without `--write` it prints the list with the", "newest decisions too, and with words only those whose title has them. Each decision stands once, under the subject its title names first.", ""]
    for name, rows in groups.items():
        if rows:
            lines += [f"## {name}", "", *rows, ""]
    return "\n".join(lines)


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    write = "--write" in args
    words = [a.lower() for a in args if a != "--write"]
    found = [d for d in decisions() if all(w in d[1].lower() for w in words)]
    if write:
        with open(INDEX, "w", encoding="utf-8", newline="\n") as f:
            f.write(index(found))
        print(f"{len(found)} decisions in {os.path.relpath(INDEX, ROOT)}")
    else:
        print(index(found) if not words else "\n".join(f"{n}: {t}" for n, t, _, _ in found) or "none")


if __name__ == "__main__":
    main()
