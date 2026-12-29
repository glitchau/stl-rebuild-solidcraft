#!/usr/bin/env python3
"""Tests for tools/pr_check.py: python -I tools/tests/test_pr_check.py

The description checks run on text. The diff checks build a small git repository in a temporary
folder, with the paths the real repository uses."""

from __future__ import annotations

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import pr_check  # noqa: E402

TEMPLATE = (Path(__file__).resolve().parents[2] / ".github" / "pull_request_template.md").read_text(encoding="utf-8")

GOOD_BODY = """\
Part of #41 (part 2 of 4: the axis finder)

## What this is

The plugin now finds the axis of a turned part whose outline is broken by ribs or ports, so the part keeps one revolve.

## Change

`turn_faces` groups the cylinders and cones by their common axis before it reads the outline. A rib or a port no longer splits
the outline into two turned bodies, because their faces do not share the axis and are set aside first. The alternative was to
merge two revolves afterwards, but that loses the profile's named sizes.

## Validation

./build.sh passed. Goldens: tier D shape matches 3 → 5 (end cap, reducer); tiers A–C unchanged.

## Decisions

225: the axis comes from the cylinders and cones only.

## Next

Part 3 reads the ports as cuts.

Changes a default: no

Version: minor
"""


class DescriptionChecks(unittest.TestCase):
    def results(self, body: str) -> dict[str, pr_check.Result]:
        text = pr_check.visible(body)
        return {r.name: r for r in (pr_check.check_issue(text), pr_check.check_sections(text), pr_check.check_default(text))}

    def test_the_template_alone_fails(self) -> None:
        results = self.results(TEMPLATE)
        self.assertFalse(results["issue"].ok, "the template's Part of #N has no number")
        self.assertFalse(results["sections"].ok, "the template's sections hold only comments")
        self.assertTrue(results["default"].ok, "the template says Changes a default: no")

    def test_a_written_description_passes(self) -> None:
        for name, result in self.results(GOOD_BODY).items():
            self.assertTrue(result.ok, f"{name}: {result.message}")

    def test_the_issue_line_takes_closing_keywords(self) -> None:
        for line in ("Fixes #12", "fixed #12", "Closes #12", "Resolves #12", "- Part of #12", "**Part of #12** (part 1 of 3)"):
            self.assertTrue(pr_check.check_issue(pr_check.visible(line)).ok, line)
        for line in ("Part of #N", "See #12", "Part of issue 12", "<!-- Fixes #12 -->", "No issue:", "No issue: typo"):
            self.assertFalse(pr_check.check_issue(pr_check.visible(line)).ok, line)
        self.assertTrue(pr_check.check_issue("No issue: a broken link in README.md").ok)

    def test_a_section_needs_words_of_its_own(self) -> None:
        body = GOOD_BODY.replace("Part 3 reads the ports as cuts.", "")
        result = self.results(body)["sections"]
        self.assertFalse(result.ok)
        self.assertIn("Next has 0 of 1 words", result.message, "the default line below Next is not Next's text")

    def test_a_short_change_section_fails(self) -> None:
        body = GOOD_BODY.split("## Change")[0] + "## Change\n\nAxis finder.\n\n## Validation" + GOOD_BODY.split("## Validation")[1]
        self.assertFalse(self.results(body)["sections"].ok)

    def test_a_yes_default_names_what_changes(self) -> None:
        self.assertFalse(pr_check.check_default("Changes a default: yes").ok)
        self.assertFalse(pr_check.check_default("Changes a default:").ok)
        self.assertTrue(pr_check.check_default("Changes a default: yes — the tolerance is 0.02 mm").ok)
        self.assertTrue(pr_check.check_default("Changes a default: yes - legacy_routes is on").ok)
        self.assertFalse(pr_check.check_default("No default line here").ok)


class DiffChecks(unittest.TestCase):
    def setUp(self) -> None:
        self.folder = tempfile.TemporaryDirectory()
        self.repo = Path(self.folder.name)
        self.git("init", "-q", "-b", "master")
        self.write("crates/core/src/lib.rs", "pub fn one() -> u32 {\n    1\n}\n\n#[cfg(test)]\nmod tests {\n"
                   "    #[test]\n    fn one_is_one() {\n        assert_eq!(super::one(), 1);\n    }\n}\n")
        self.write("crates/core/tests/fixtures.rs", "#[test]\nfn reads() {\n    assert!(true);\n}\n")
        self.write("stl-rebuild/tests/help.json", '{\n  "expect": "help"\n}\n')
        self.write("golden/holds.json", '{\n "holds": {}\n}\n')
        self.write("golden/reports/results.json", "[]\n")
        self.write("stl-rebuild/plugin.json", '{\n  "name": "stl-rebuild",\n  "version": "0.27.0"\n}\n')
        self.write("DECISIONS.md", "# Decisions log\n\n250. **The last numbered one.** *(2026-12-18)*\n    - **Why:** a test.\n")
        self.write("tools/old_name.py", "".join(f"line {i}\n" for i in range(200)))
        self.commit("base")
        self.git("checkout", "-q", "-b", "part")

    def tearDown(self) -> None:
        self.folder.cleanup()

    def git(self, *args: str) -> str:
        run = subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.com",
                              "-c", "commit.gpgsign=false", "-c", "core.autocrlf=false", *args],
                             cwd=self.repo, capture_output=True, text=True, check=True)
        return run.stdout

    def write(self, path: str, text: str) -> None:
        target = self.repo / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8", newline="\n")

    def edit(self, path: str, old: str, new: str) -> None:
        target = self.repo / path
        text = target.read_text(encoding="utf-8")
        self.assertIn(old, text)
        self.write(path, text.replace(old, new, 1))

    def commit(self, message: str) -> None:
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)

    def facts(self) -> pr_check.DiffFacts:
        return pr_check.diff_facts("master", "HEAD", self.repo)

    def test_a_code_change_is_not_a_test_change(self) -> None:
        self.edit("crates/core/src/lib.rs", "    1\n}", "    2 - 1\n}")
        self.commit("code")
        facts = self.facts()
        self.assertEqual(facts.test_changes, [])
        self.assertEqual(facts.size, 2)

    def test_a_changed_unit_test_needs_a_line(self) -> None:
        self.edit("crates/core/src/lib.rs", "assert_eq!(super::one(), 1);", "assert_eq!(super::one(), 2);")
        self.commit("test")
        facts = self.facts()
        self.assertEqual(facts.test_changes, ["crates/core/src/lib.rs"])
        self.assertFalse(pr_check.check_tests("", facts).ok)
        self.assertTrue(pr_check.check_tests("Test change: one() returned the wrong value before the fix", facts).ok)
        self.assertFalse(pr_check.check_tests("Test change: fixed", facts).ok, "a reason needs a few words")

    def test_an_added_unit_test_needs_no_line(self) -> None:
        self.edit("crates/core/src/lib.rs", "    }\n}\n", "    }\n\n    #[test]\n    fn two() {\n        assert!(true);\n    }\n}\n")
        self.commit("new test")
        self.assertEqual(self.facts().test_changes, [])

    def test_integration_tests_plugin_cases_and_holds_need_a_line(self) -> None:
        self.edit("crates/core/tests/fixtures.rs", "assert!(true);", "assert!(1 == 1);")
        self.edit("stl-rebuild/tests/help.json", '"help"', '"the help"')
        self.edit("golden/holds.json", '"holds": {}', '"holds": {"open-box": {"issue": "SolidCraft #28744"}}')
        self.commit("tests")
        self.assertEqual(sorted(self.facts().test_changes),
                         ["crates/core/tests/fixtures.rs", "golden/holds.json", "stl-rebuild/tests/help.json"])

    def test_a_new_plugin_case_needs_no_line(self) -> None:
        self.write("stl-rebuild/tests/analyse-new.json", '{\n  "expect": "plate"\n}\n')
        self.commit("new case")
        self.assertEqual(self.facts().test_changes, [])

    def test_reports_and_status_only_in_a_release(self) -> None:
        self.write("golden/reports/results.json", '["one"]\n')
        self.write("STATUS.md", "# Status\n")
        self.commit("reports")
        facts = self.facts()
        self.assertEqual(sorted(facts.release_only), ["STATUS.md", "golden/reports/results.json"])
        result = pr_check.check_release("Revolve: bends", "Version: minor", facts)
        self.assertFalse(result.ok)
        self.assertIn("only a release PR commits", result.message)
        self.bump()
        self.assertTrue(pr_check.check_release("Release 0.28.0", "", self.facts()).ok)

    def test_generated_files_do_not_count(self) -> None:
        self.write("golden/reports/results.json", "".join(f'"{i}",\n' for i in range(2000)))
        self.write("Cargo.lock", "".join(f"# {i}\n" for i in range(300)))
        self.commit("reports")
        facts = self.facts()
        self.assertEqual(facts.size, 0)
        self.assertEqual(facts.generated, 2301)
        self.assertTrue(pr_check.check_size("", facts).ok)

    def test_a_large_pr_needs_a_reason(self) -> None:
        self.write("crates/core/src/big.rs", "".join(f"pub const C{i}: u32 = {i};\n" for i in range(600)))
        self.commit("big")
        facts = self.facts()
        self.assertEqual(facts.size, 600)
        result = pr_check.check_size("", facts)
        self.assertFalse(result.ok)
        self.assertIn("crates/core/src/big.rs (600)", result.message)
        self.assertTrue(pr_check.check_size("Large because: the table is generated from the ISO list in one step", facts).ok)

    def test_a_moved_file_counts_only_its_edits(self) -> None:
        self.git("mv", "tools/old_name.py", "tools/new_name.py")
        self.commit("move")
        self.assertEqual(self.facts().size, 0)

    def test_a_stacked_part_is_measured_from_the_part_below(self) -> None:
        self.write("crates/core/src/big.rs", "".join(f"pub const C{i}: u32 = {i};\n" for i in range(600)))
        self.commit("part 1")
        self.git("checkout", "-q", "-b", "part-2")
        self.edit("crates/core/src/lib.rs", "    1\n}", "    2 - 1\n}")
        self.commit("part 2")
        self.assertEqual(pr_check.diff_facts("part", "HEAD", self.repo).size, 2)

    def test_the_whole_run(self) -> None:
        self.edit("crates/core/src/lib.rs", "    1\n}", "    2 - 1\n}")
        self.commit("code")
        results = pr_check.run_checks(GOOD_BODY, "master", "HEAD", self.repo)
        self.assertEqual([r.name for r in results], ["issue", "sections", "default", "size", "tests", "release", "decisions", "code map"])
        for result in results:
            self.assertTrue(result.ok, f"{result.name}: {result.message}")

    def bump(self) -> None:
        self.edit("stl-rebuild/plugin.json", '"0.27.0"', '"0.28.0"')
        self.commit("bump")

    def test_a_version_bump_outside_a_release_fails(self) -> None:
        self.bump()
        facts = self.facts()
        self.assertEqual(facts.version_change, ("0.27.0", "0.28.0"))
        result = pr_check.check_release("Revolve: bends", "Version: minor", facts)
        self.assertFalse(result.ok)
        self.assertIn("only a release PR", result.message)

    def test_a_release_pr_bumps_the_version(self) -> None:
        self.bump()
        self.assertTrue(pr_check.check_release("Release 0.28.0", "", self.facts()).ok)
        self.assertTrue(pr_check.check_release("release 0.28.0: bends and spokes", "", self.facts()).ok)

    def test_a_release_pr_without_a_bump_fails(self) -> None:
        self.edit("crates/core/src/lib.rs", "    1\n}", "    2 - 1\n}")
        self.commit("code")
        self.assertFalse(pr_check.check_release("Release 0.28.0", "", self.facts()).ok)

    def test_an_ordinary_pr_says_what_the_release_does(self) -> None:
        self.edit("crates/core/src/lib.rs", "    1\n}", "    2 - 1\n}")
        self.commit("code")
        facts = self.facts()
        self.assertIsNone(facts.version_change)
        for line in ("Version: minor", "Version: patch", "version: none — tooling only"):
            self.assertTrue(pr_check.check_release("Revolve: bends", line, facts).ok, line)
        for line in ("", "Version:", "Version: 0.28.0", "Version: major"):
            self.assertFalse(pr_check.check_release("Revolve: bends", line, facts).ok, line)
        self.assertTrue(pr_check.check_release("Released parts keep their trees", "Version: minor", facts).ok,
                        '"Released" is not a release title')

    def test_a_numbered_entry_in_the_old_log_fails(self) -> None:
        self.edit("DECISIONS.md", "a test.\n", "a test.\n\n251. **A new one.** *(2026-12-19)*\n    - **Why:** 2. reasons.\n")
        self.commit("old log")
        facts = self.facts()
        self.assertEqual(facts.old_log_entries, 1)
        self.assertFalse(pr_check.check_decisions(facts).ok)

    def test_a_fix_to_an_old_entry_passes(self) -> None:
        self.edit("DECISIONS.md", "a test.", "a test of the log.")
        self.commit("fix")
        self.assertTrue(pr_check.check_decisions(self.facts()).ok)

    def test_decision_files_are_named_by_their_part(self) -> None:
        self.write("decisions/9-p3a.1.md", "**A choice.** *(2026-12-19, issue #9 part 3a)*\n")
        self.write("decisions/54-p2.2.md", "**Another.**\n")
        self.write("decisions/INDEX.md", "# Decisions by subject\n")
        self.commit("good names")
        self.assertTrue(pr_check.check_decisions(self.facts()).ok)
        self.write("decisions/0251-title.md", "**Numbered.**\n")
        self.write("decisions/9-p3.md", "**No place.**\n")
        self.commit("bad names")
        facts = self.facts()
        self.assertEqual(sorted(facts.misnamed_decisions), ["decisions/0251-title.md", "decisions/9-p3.md"])
        self.assertFalse(pr_check.check_decisions(facts).ok)

    def test_the_code_map_follows_the_source_files(self) -> None:
        self.assertTrue(pr_check.check_code_map(self.facts()).ok)
        table = "# Design\n\n## 9. Code map\n\n### `crates/core/src`: the core\n\n| Module | What it does |\n|---|---|\n| `lib.rs` | One |\n"
        self.write("DESIGN.md", table + "\n## 10. Risks\n\n| `new.rs` | Not the map |\n")
        self.write("crates/core/src/new.rs", "pub fn two() {}\n")
        self.write("crates/probe/src/lib.rs", "// A crate without a table.\n")
        self.commit("a new file")
        facts = self.facts()
        self.assertEqual((facts.unmapped, facts.still_mapped), (["crates/core/src/new.rs"], []))
        self.assertIn("new.rs", pr_check.check_code_map(facts).message)
        self.write("DESIGN.md", table + "| `new.rs` | Two |\n")
        self.commit("in the map")
        self.assertTrue(pr_check.check_code_map(self.facts()).ok)
        self.git("rm", "-q", "crates/core/src/lib.rs")
        self.commit("a file gone")
        self.assertEqual(self.facts().still_mapped, ["crates/core/src/lib.rs"])


if __name__ == "__main__":
    unittest.main()
