<!-- Title: "Area: what the plugin now does", in plain words, under about 90 characters. It becomes the commit on master. -->

Part of #N (part k of n: <the part's name in the issue>)
<!-- On the issue's last part, write "Fixes #N" instead. A change too small for an issue, such as a typo, says "No issue: <why>". -->

## What this is

<!-- Two or three sentences for a reader who has seen nothing else: what the plugin does differently after this pull request, and who notices. -->

## Change

<!-- The detailed description. Walk the reviewer through the diff in the order to read it. For each piece: what it does, why it is built this way, and the alternative you didn't take. -->

## Validation

<!-- What you ran on this head, and what came out: ./build.sh; the new tests; for a change to what the plugin builds, the gates by tier before → after and each golden whose match changed. Say what you didn't run, and why. -->

## Decisions

<!-- Each new file in decisions/, by name ("9-p3a.1") with one line, or "None". -->

## Next

<!-- What the next part of the issue does, or "Last part". -->

Changes a default: no
<!-- Or "Changes a default: yes — <what>": a value an entry's user meets without choosing it (the tolerance, legacy_routes, the fuel, an option). -->

Version: none
<!-- What the next release does with the plugin's version: "minor" for a new ability, "patch" for a fix to what the plugin builds or replies, "none" for tooling and documents. Never change the version in stl-rebuild/plugin.json here: only a release PR (title "Release 0.N.M") does. -->

<!-- When the diff changes or deletes a line of an existing test, a plugin test case, a gate's target or golden/holds.json, say why the old line was wrong:
Test change: <reason> -->

<!-- Only when the pull request is over 500 changed lines (generated files aside) and can't be split:
Large because: <reason> -->
