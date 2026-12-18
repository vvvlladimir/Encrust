---
name: release-notes
description: Write short, warm, human-sounding notes for a release, credit everyone who helped, and give the command to publish them.
argument-hint: "[tag]"
disable-model-invocation: true
context: fork
agent: general-purpose
---

Write the notes of Encrust release `$ARGUMENTS` for people who print with it, into
`local-docs/release-notes/<tag>.md`. Change nothing else; the user publishes.

## Gather

1. Tag: the one given, else the newest draft in `gh release list --json tagName,isDraft`, else
   the newest release. `git fetch --tags` first. The previous tag is the release before it.
   A tag given but not made yet is a preview: read up to `HEAD` and say so when handing back.
2. `git log --format='%B%n----' <previous>..<tag>`; a squash commit's body lists its PR's
   commits. Read every line of it, a PR title hides most of what it ships.
3. `gh pr view <n> --json body,author` for each pull request, and `gh release view <tag> --json body`.
4. `git diff --word-diff=plain <previous> <tag> -- docs/features.md docs/features docs/cli.md docs/cli`:
   every added or changed sentence is something a user sees. This is the inventory; the log
   only adds to it.
5. Take the name of a button or setting from `assets/i18n/en.ftl`, never from a commit.
6. Where a line does not say what a user sees, read the diff or ADR. Never guess.

## Find everyone who helped

`.claude/skills/release-notes/credits.sh <previous> <tag>` lists the pull requests, issues and
discussions that may stand behind the release, with their authors. It follows the maintainer's
own issues to the discussion they came from, and lists discussions nobody linked.

The list is candidates, not credits. Check it apart from the writing: hand it to one small
subagent if you can start one, else do it yourself before the first draft. For each row, read
the thread (`gh issue view <n> --comments`, `gh pr view <n> --comments`, or
`gh api repos/<repo>/discussions/<n>` and `.../comments`), find the commit or doc sentence that
answers it, and report: login, number, what they gave, what shipped, yes or no.

- **Yes:** a merged pull request or a co-authored commit; a report whose bug is fixed here; an
  idea that shipped here, whole or in part, even if its thread is still open; a commenter whose
  detail shaped the change.
- **No:** nothing in this release answers it; it was credited in the last release's notes; the
  author is the maintainer or a bot.
- A row you could not read is named when handing back, never dropped silently.

## Choose what goes in

Nobody reads two pages about an update. Aim for 250 to 400 words, even for a big release; a small
one takes far fewer. `CHANGELOG.md` already lists every commit, so the notes carry what matters.

- In: what changes how someone prints, what they'd go and try, a bug they'd have hit, and
  anything updating can cost them.
- One bullet a change, one or two short sentences: the fact, then where to click or what to
  watch for, when that helps. Join small neighbours into one bullet.
- Three to five bullets an area, four areas at most, the most useful first.
- Out: what no user sees, rare corner cases, polish nobody would look for, how it works inside.
- Read every commit and doc change before choosing. Report what you left out when handing back,
  so the maintainer can put a line back.

## Voice

Picture one person: they print miniatures in the evening, they've never seen the code, and
they're deciding whether to update before tonight's print. Write what you'd tell them across
the workbench. They want to know what they can do now, where to click, and whether the thing
that annoyed them is gone.

- **Start from their print, not our work.** "Each plate can have its own printer" tells them
  something; "Added per-plate printer support" reports on us.
- **Say it the way you'd say it aloud.** "You", "we", contractions, everyday verbs. Read each
  line aloud; where you stumble, rewrite it.
- **Be exact.** Name the button, the key, the number. A detail only someone who used it would
  know does more than any adjective.
- **Let sentences differ.** Bullets needn't share one shape or length.
- **Use the plain verb:** is, has, does, lets. Repeat a word when it's the right word.
- **Say it once and stop.** When the fact is told, the sentence is over; the reader can judge
  how useful it is.
- **Be honest about limits and bugs.** "Only the last model turned" is better than "improved
  multi-selection". State a limit in the same breath as the feature.
- A little personality is welcome where it comes naturally. One light touch is plenty.

Readers know machine-written text at a glance and stop trusting it. On your second pass look
for its habits. One may be fine; a few together mean the line needs saying afresh, not a
synonym:

- importance announced, not shown: "a major step", "plays a key role", "powerful", "seamless";
- a tail that explains the benefit: "…, making it easier to", "…, ensuring that";
- "not just X but Y", and things grouped in threes for the rhythm;
- a dash where a comma or a full stop would do;
- every bullet opening with a bold label and a colon, or with "Added", "Improved", "Enhanced";
- an opening or a closing that would fit any release of any program.

<examples>
<example>
<commit>feat(gizmo): slide models across the plate at their height with the circle</commit>
<stiff>**Enhanced move gizmo**: The central handle now constrains movement to the XY plane,
ensuring precise and intuitive positioning.</stiff>
<human>Drag the circle in the middle of the move handles and the model slides across the plate
without changing height.</human>
</example>
<example>
<commit>fix(position): turn, reset, lift and stand every picked model, not only the last</commit>
<stiff>Fixed an issue where transformations were not applied to all selected objects.</stiff>
<human>Turning, lifting or resetting several models now moves all of them, not just the last one
picked (#315, #316).</human>
</example>
<example>
<commit>perf(drain): cut a hole through the faces near it alone</commit>
<stiff>Significantly improved drain hole performance for a smoother workflow.</stiff>
<human>A drain hole that took about 8 seconds in a 3.8-million-triangle model now takes under a
tenth of a second.</human>
</example>
</examples>

A number comes from a benchmark in the commit, ADR or `docs/design/`, with what it was measured on.
No other slicer or 3D-printing application is named, even where a thread names one, and no
line says which printers are tested (`CLAUDE.md`).

## Format

In this order, leaving out what the release has nothing for:

1. One or two sentences, straight to the biggest change and what it does for the reader: "Every
   plate in a project now has its own printer and resin, so a big model split into parts no longer
   needs a separate project for each machine." No greeting, and no "if you…, this one's for you".
2. `## Before you update`, only when updating can cost them something, such as a project an
   older version won't open.
3. `### <Area>` each, the biggest first, named as a user would, with `-` bullets. Bold is for the
   name of a button or setting.
4. `## ⚡ Faster`, then `## 🐛 Fixed`, with `(#n)` for an issue.
5. `## Thank you`, always last.

The window parses the notes line by line (`crates/encrust-app/src/updates/feed.rs`) and tints a
group by its heading, so keep the words Faster, Fixed and Before in theirs. Each paragraph and
each bullet is one line in the file, however long. It shows no tables, `---`, nested lists,
images, italics, bare URLs or "Full changelog" line.

## Thank you

Two or three sentences, no list and no account of who did what: the names as `@login`, then that
we read everything and make the app better together. Word it afresh each release.

Names go in this order: merged pull requests first, then by how much the release owes them. The
idea behind a headline feature or a long run of good reports comes before a single small one.

<example>
Thanks to @first, @second and @third, and to everyone who prints with Encrust. We read every
report and idea, and they make the app better for all of us. Keep them coming!
</example>

## Before handing back

1. Go through the inventory and the commit list once more: is anything missing that a user would
   miss? Then count the words, and cut until the notes fit.
2. Check every "yes" from the credits is named under Thank you, each login spelled as GitHub
   spells it.
3. Reread the whole as that person at the workbench, aloud, and rewrite what nobody would say.

## Hand back

The path, the notes, what you left out and why, who is credited for what and who
was considered and left out,
and this one command with the tag filled in. It also puts the notes into the release's
`latest.json`, which the window shows, and stamps it with the time it runs as the release's
date, so it runs only once the build has attached that file and just before the draft is
published; each `&&` keeps a failed step from uploading a stale one.

```sh
d=local-docs/release-notes; t=<tag>; rm -f $d/latest.json &&
gh release edit $t --notes-file $d/$t.md &&
gh release download $t --pattern latest.json --dir $d &&
jq --rawfile notes $d/$t.md '.notes = $notes | .published = (now | todate)' \
  $d/latest.json > $d/feed.json &&
mv $d/feed.json $d/latest.json && gh release upload $t $d/latest.json --clobber
```
