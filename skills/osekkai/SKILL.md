---
name: osekkai
description: The author's way of turning a source text — a chat log, an investigation, a meeting, a diff — into a short Markdown summary for a named reader. Every piece of prose a human reads goes through it, PR and issue bodies and end-of-task reports included. Declare who the reader is, draft under that reader's state, make `osekkai lint` pass, hand over.
when_to_use: 文章をまとめる、要約する、報告にする、別の読み手向けに書き直すとき — 「まとめて」「要約して」「報告書にして」「〇〇向けに書き直して」「調査メモにして」「議論を整理して」。PR 本文、issue 本文、作業の終わりの報告を書くときも。
---

# osekkai

The reader decides the summary. The same source becomes four bullets with
no headings for someone who only needs to know what is going on, and a
decision request with options and open items for someone who has to
decide. So the reader is fixed before a word is written, and what the
reader knows is written into the document itself.

`osekkai` holds the part that must not be skipped — four steps, printed by
`osekkai steps` — and the vocabulary of reader states. Everything else in
this file is how the author drafts, and may be reordered or extended. The
steps carry an HTML-comment anchor each; `osekkai steps --check`
on this file keeps them in order.

## 0. Read the source and pick the reader

Read the whole source once before deciding anything. Then name the reader
in a sentence: who, and what they will do with the text (know about it,
decide something, do something). A PR body's reader is the reviewer; a
report's reader is the user who asked. If the request names no reader,
ask, or state the assumption in the hand-over.

When the reader is the user and you are about to guess what they know —
「わからないからまとめて」 does not say whether they know the game's
terms or only this article — ask that one question before drafting. In
the author's record a guessed `unknown` list cost two rounds that one
question would have saved.

Then open the record for this job: `~/.osekkai/<YYYY-MM-DD>-<slug>.md`,
one file per summary, never inside a repository. Write the reader into it
now and append to it as you work. Everything that follows goes in as it
happens, failures first: a grouping that did not hold, a term you listed
and then kept, a lint finding and what you changed for it, a fact the
source lacked. The record exists so the author can later reread how the
text came to be and refine these steps; a record that only holds the
final text teaches nothing.

The record is written in Japanese, the language of the text it records;
the template's keys (`reader:`, `## Log`) stay as they are. Its heading
is the slug alone, without the date the filename already carries.

One record per document, also when a session writes ten PR bodies in a
row; in the author's history one such session left none. When several
bodies are drafted in one go, open every record before the first draft,
and give each log only its own body's findings; what they share is one
line, `- batch: <sibling slugs>`, never a copied log. Four records of one
such session carried the same log word for word, one of them describing
another PR. A PR body written in the session that also reports on it
gets its own record. A record superseded by a later draft of the same
text says which record replaced it. When the writing goes to a
subagent, its brief names this skill and the record's path. Briefs that
said only 「pull-request と explain を読め」 left eight of thirteen
subagents without osekkai and without a record.

<!-- osekkai-step: declare-state -->

## 1. Declare the reader's state

The state has three dimensions: the terms the reader does not know,
whether they know the history, and what they will do with the text.

| key | question |
| --- | --- |
| `unknown` | Which terms in the source would mean nothing to them? A comma-separated list |
| `history` | Do they know why this topic is up now? `known` or `unknown` |
| `purpose` | `inform`, `decide` or `act` |

The `unknown` list is decided per document, by you, for this reader. Go
through the source once with these questions and write down every term
that fails:

- **People.** Would the reader know who 鈴木 is? If not, the name goes on
  the list and only what was said stays.
- **Systems, tools, products.** Would the name alone mean something to
  them? A name that carries the point gets a one-line gloss and stays off
  the list; a name whose details they could not follow goes on the list,
  and its details go with it.
- **Amounts.** Do they have a feel for the budget? If not, each figure
  goes on the list and is written as a ratio (「今の半分ほど」).
- **Jargon.** Any abbreviation or in-house word they would have to look
  up.
- **Words you brought in.** A term the reader used themselves, in the
  request or in the source, is theirs. One that came in through your
  own work — a header's name, a library's word for a mechanism — is
  not, however well they know the repository: say it in their words, or
  gloss it once when the name has to stay. A body built around a
  header's name went to the repository's owner and came back with
  「ETag って何?」.

When the text goes somewhere public and its source does not — a PR body
in a public repository, written from work in a private one — the reader
is anyone. Private repositories' names, and real dates and amounts from
private data, stay out of the text and off the list, which is delivered
with it. Add them to `~/.osekkai/private-terms`, one per line, and lint
with `--private-terms` on that file: it reads the whole source. One such
name reached a public PR, where the edit history keeps it.

A listed term must not appear in the text. The lint checks prose,
headings, table cells and link text, and also code and link targets. The
author lists fewer terms than an AI does. In the worked example the
outsider version keeps `Datadog`, `Grafana Cloud` and `840 万`: the names
are explained by the gloss on 「監視サービス」, and the current figure is
what the ratio is measured against. When in doubt, keep the term a gloss
already explains and list the ones that would need a gloss of their own.

Write the declaration as the first block of the document, then read the
guidance for it:

```markdown
<!-- osekkai: unknown=鈴木,佐藤,APM,310 万,450 万 history=unknown purpose=inform -->
```

```sh
osekkai state show unknown=鈴木,佐藤,APM,310 万,450 万 history=unknown purpose=inform
```

`state show` prints, per value, what to keep and what to cut, and which
lint rules it turns on. `osekkai state list` prints the whole vocabulary.
Declare only what the source touches; a text whose every term the reader
knows needs no `unknown`. The declaration itself is never dropped:
`history` always has an answer, so `<!-- osekkai: history=known -->` is
the least a document carries, and the lint in step 3 refuses a text
without one. A text with no declaration leaves no trace that this step
ran; early records dropped it on purpose, mistaking "no `unknown` list"
for "nothing to declare". The declaration is an HTML comment, so GitHub does not
render it and a PR body can keep it.

<!-- osekkai-step: draft -->

## 2. Draft

Drafting is a loop between the whole and the parts, not a single pass.
The author's own order:

1. **Place a working title.** Find the most abstract thing the source is
   about (「CI のビルド高速化調査」, not 「DB コンテナの立て直し」). It is
   provisional; the review at the end may change it.
2. **Choose the middle structure.** Much material becomes `##` sections;
   little becomes a bulleted list. When unsure, start wide (概要 / 詳細)
   and fill it in.
3. **Build two layers.** The author cannot follow a text that has no
   layer of major items over the concrete ones. Put at least one
   abstract layer first — `##` headings, parent bullets, or a diagram —
   and the concrete facts (file names, figures, commands) beneath it.
   Reading only the upper layer should give the whole picture. Of three
   shapes tried on one memo, the author picked headings with nested
   bullets; the same content as flat top-level bullets was 「省略しすぎ」.
   The lint caps top-level items per section, which forces the grouping
   but cannot tell whether the group names are abstract; that is yours.
4. **Fold what did not grow.** If a section holds one or two bullets,
   collapse the sections into one list, keeping the two layers as parent
   and child bullets. The author's example went from two headings to a
   single nested list.
5. **Walk between concrete and abstract.** The first grouping is by
   whatever you noticed first and is allowed to be wrong; move items when
   the review shows a better axis. Do not expect to get it right once.
6. **Do not promote a weak cause to the conclusion.** The source may say
   X caused Y; check that the timing and the facts fit before leading
   with it. In the author's example the source blamed a container
   restart for a slowdown that started last week, but the restart was
   older than that, so it stayed a finding, not the conclusion. If the
   source gives no recommendation, write none of your own — unless the
   source is your own work (a report on what you did): then a
   recommendation may stand, marked （推奨）, with its reason in the
   record's log.
7. **Apply the reader's state.** For each fact, keep, cut, or add a
   one-line gloss, following the `state show` guidance:
   - `unknown=…`: a listed name is dropped and what was said stays; a
     listed figure becomes a ratio; a listed product or word is reworded,
     or cut with the detail that needed it. A name kept off the list gets
     its gloss once, as a child bullet (「監視サービスは、システムの状態を記録
     して障害を知らせるもの」).
   - No `unknown`: names alone suffice, and when opinions split, keep who
     said what so the reader knows whom to ask. List the amounts per
     option and omit the current figure.
   - `history=unknown`: say why this is being discussed now. `known`:
     conclusion and delta only.
   - `purpose=inform`: a few bullets on what is happening, no headings,
     and no decision material. It fits a reader who wants to know that
     something is going on, not one who wants the content itself; a
     reader who asked 「わからないからまとめて」 wants the content, so
     leave `purpose` undeclared and keep the sections. `purpose=decide`:
     the request and its deadline first, then `## 案` and `## 未確定`.
     `## 案` holds the options, `## 未確定` the facts not yet known, and
     each open item says what stops you from settling it alone. An item
     your own tools could settle (look at the screen, run the test) is
     settled before hand-over, not listed: in the author's record two
     such items came back as a complaint and took minutes to fix.
   - Which `purpose`, if any: declare `decide` only when the text lays
     out options for the reader to choose between. A yes or no on the
     work itself — merge it? commit it? push it? — is not a choice
     between options, so a PR body, or a report whose only question is
     whether to commit, leaves `purpose` undeclared and asks that
     question at the end. Two PR bodies in a row declared `decide`, and
     its required sections fought the PR template both times. One
     checklist section does not make the whole text `act`; give that
     section numbered steps.
   - `purpose=act`: the reader works with the text open. Separate the
     usual flow from the exceptions (`## 通常の流れ` with numbered `###`,
     then `## 例外` with one `###` per situation), and separate a check
     done every time from one done only when something looks wrong — a
     table in the source is not proof that it is consulted each time.
     The source's step count is not the flow's step count; confirm the
     order with the source's author before compressing it. In the
     author's record a seven-step draft went five rounds because each of
     these was assumed instead of asked.
8. **Move asides out.** Anything true but off the main line goes into
   one last section of its own (`## 補足`, or whatever name fits this
   document). The author found the fixed 「蛇足だが」 opener awkward; the
   position says it is an aside, not a set phrase.
9. **Review the whole.** Reread as the reader. Is anything missing that
   they need? Did a fact the source itself lacks (an unstated
   assumption in an estimate) make it in as an open item? Does the title
   still fit? Does every claim match the source? 「Rust と画面の両方の
   テストで確かめた」 went out in a PR body when only the Rust tests
   existed, and nothing but a later review caught it. The claims the
   author's records let through, each worth one pass:
   - Whatever the log calls a guess (推定, 要確認, 仮定) is asked about
     before hand-over, or marked inside its own sentence, （未確認）. A
     note elsewhere does not reach the sentence; one guess written as
     fact went out, and the reader knew it was wrong.
   - A list in the request or in another agent's report is not the
     source. A PR's "what changed" comes from the diff and the old
     code; a subagent's "verified" gets a log line naming what backs it.
   - A quantifier (どれも, すべて) holds for every member; a count in a
     parent (3 つ, 2 件) still matches its children after every fix.
   - A diagram's arrows and its caption are claims too.
   - Reread the reader line in the record: what it says the reader
     needs (the push command, the leftovers) is in the text.

   Then have a reader who is not you look for what is missing; the
   lint sees only the long side. Across seventy-nine records the rounds
   raised thirteen points: five said something was missing or vague,
   none that the text was long. Give a subagent the brief in
   `references/reader-pass.md`, the record's reader line and the text,
   nothing else. It tries the reader's task and returns what it could
   not answer: where something stored or sent is kept and what one
   entry holds, the other end of a connection, what an error means and
   what to check next, why this option and not the others. It asks
   something of every text, so the judgment is yours: put in the text
   what the reader needs for their task, and log the rest with why.

   Review again after every round of feedback, though without the
   reader pass: a fix made at the pointed-out line changes what the
   other sections mean. In the author's record two rounds of local fixes
   left a role table that the new flow no longer used, and the third
   round was 「矛盾しているので読み直せ」.

### Sentence shape

- Every bullet has a subject: 「xx は○○」. 「xx が○○のため、△△は■■」 is
  still one bullet when it is one point.
- Prefer the clipped ending (「問題なし」, 「推奨」) over full sentences.
- Compress by default; add only when the reader cannot follow without it.
  What they would have to work out themselves — a stored format, the
  other end of a connection, why this option — is not compressed away.
- One word per thing. A synonym reads as a second thing.
- When the same explanation appears twice, merge the two places or split
  them so each says it once.
- No colon inside a bullet (`- 調査結果: キャッシュは問題なし`), no second
  sentence inside a bullet (`- A。B。`, `- A、なので B`, or a second
  paragraph under it), no ` — ` or `**label**:` joining a head to a body.
  The head becomes the bullet, the body its children.
- Two points joined by 「で、」 or by a clause-opening 「、つまり」 are
  still two points, though the lint cannot see it. Split them as you
  would a 「。」.
- A table cell holds one point, like a bullet. A cell that needs a list
  belongs in bullets.
- Prose outside the bullets may go anywhere: a lead stating the premise
  or the purpose, a sentence between two lists, the reading of a diagram.
  When the point is hard to put in sentences, draw it instead.
- One sentence per line. Break the line after every 「。」 in prose, so
  each sentence reads on its own; GitHub PR and issue bodies render the
  break as it is written.

### Diagrams

When the point is a flow with branches, how three or more parts connect,
or anything that is hard to put in sentences, bullets alone make the
reader rebuild the picture in their head. Draw it as a `mermaid` block
and write one or two sentences right before or after it on how to read
it (the lint checks the sentences are there). The bullets around it
carry what the picture does not show; do not repeat the diagram as
bullets. Where mermaid does not render (a chat message, an email), write
the bullets instead of the diagram.

Decide first what the picture has to answer, then draw one diagram per
question. Explaining a mechanism and where it is slow is two questions,
so two diagrams: the parts and how they connect, then the time each step
takes. Rules, each from a round the author sent back:

- **Order follows reality.** Steps that run one after another are drawn
  in series; arrows fanning into one box read as running at once. A time
  breakdown is serial, so it is a `gantt` whose bar lengths are the
  times, not a `flowchart` with times in the labels.
- **Boxes are parts at the grain of 「UI」「バックエンド」「DB コンテナ」.**
  Name the part, not its state or a description of it (「依存の入った
  環境」 was sent back as over-explained). Use the bullets' words for
  them, and draw only parts the source names.
- **One kind of information, one place.** If times sit on the arrows,
  every time sits on an arrow; a structure diagram carries no times at
  all. Mixing the two made the author ask why some minutes were on
  arrows and some in boxes.
- **Placement.** Each diagram goes in its own `##` section (`## 仕組み`,
  `## ボトルネック`) or right under the title. The lint does not count a
  code block's or an image's lines toward a section.
- A diagram the reader can draw from the bullets is not needed; the
  author's PR skill draws one only when a change rewires three or more
  parts, and the same bar holds here.

### Density

The author's limit is what a reader takes in at a glance: lines per
bullet, items under one parent with fewer at each deeper level, top-level
items per section, and lines per section. The numbers live only in the
binary; read them with `osekkai limits` before choosing the middle
structure, so the grouping is planned rather than found by the lint.
When it fires, the fix is to merge siblings, lift a level up, or cut a
section. These only make the count pass, and the author's records are
full of them: shortening words, pushing a sibling into a parenthesis,
joining two points with 「で、」, squeezing more into a table cell. A new
parent made to group siblings must be true of every child; check it
against the source, since one such parent was invented and turned out
false in review.

<!-- osekkai-step: lint -->

## 3. Lint until clean

```sh
osekkai lint --require-state <file>  # public destination: add --private-terms ~/.osekkai/private-terms
```

`--require-state` makes a missing declaration a finding; without it the
lint judges the structure alone, for text written without this skill.
Lint the draft with everything the reader will see in it, the closing
URL lines, leftovers and question included: the record keeps all of it,
and `osekkai record check` lints it again at hand-over. The closing URL
lines and the one-line question after them add no lines to a section.
Exit 0 is not yet hand-over: reread as the reader the sentences changed
for the lint and log it as `reread:`. Of 106 logs, 56 fixed something
for the lint and none read it again. Each finding names the rule; this
is how to fix each:

| rule | fix |
| --- | --- |
| `state-first`, `state-declaration` | Move the declaration to the first block; a value it rejects is not in `osekkai state list` |
| `no-list-item-colon`, `no-list-item-separator` | The head becomes the bullet, what followed the colon becomes child bullets or one sentence. A quoted commit subject, `host:port` or other identifier goes in inline code, which the rule skips |
| `no-sentence-chain-in-list-item` | Split at the 「。」, the second paragraph, or the 「、なので」-style joint into sibling or child bullets, or rewrite as one point. Swapping 「。」 for 「、」 is the same chain |
| `no-sentence-chain-in-table-cell` | A cell holds one point. Cut it to one, or move the table to bullets when a cell needs a list |
| `max-list-item-lines` | The bullet holds two points; split it, or move detail to a child |
| `max-list-block-items`, `max-top-items` | Group siblings that share an axis under a parent that names the group, or lift a group into a section. Not a fix: a parenthesis, a 「で、」 joint, a parent not true of every child (Density) |
| `max-section-lines` | Split the section, or cut what the reader's state says to cut. Not a fix: shortening words or squeezing table cells (Density) |
| `require-diagram-caption` | Put one or two sentences right before or after the diagram on how to read it: what a box and an arrow stand for, what a colour marks |
| `no-unknown-term` | The listed term is still in the text, a table cell, a link's text or target, or code: drop the name, write the figure as a ratio, reword or cut the word. A name that code needs comes off the list and gets a gloss |
| `no-heading` | Flatten to a single list; the reader only needs to know |
| `decision-first` | Put the request and its deadline in the first bullet; a request with no deadline says 「期限なし」 rather than inventing one |
| `require-heading` | Add `## 案` and `## 未確定` and sort the items into them |
| `no-private-term` | A name on the `--private-terms` list is in the source, the declaration, code or a link target included: reword or cut it, and take it off `unknown` |

Japanese wording (ですます, 漢字の開き, spacing) is textlint's job, via
`lint-body` where it is installed; `osekkai` does not check it.

<!-- osekkai-step: hand-over -->

## 4. Hand over

Deliver the text with the declaration still in it when the destination
hides HTML comments (GitHub PR and issue bodies, most Markdown renderers).
Where the comment would show — a chat message, an email — delete the
first line by hand before pasting. State the reader you assumed if the
request did not name one.

A report given to the user in the terminal ends with the URL of every
remote thing the work was for, read or changed — a PR, an issue, a CI
run, a deployment, a release — so they open it without looking for it.
The PR the work is for gets its line even when this step changed
nothing remote, and so does a run the reader should check. Since the
rule was written, one report in about twenty-two followed it; most
named a PR or a run in the text and still ended without its URL.

- bare and alone on its line; the terminal makes `https://` clickable,
  and `[text](url)` or a URL inside a sentence is not
- last, before any question the report goes on to ask
- one line per thing; a PR and the issue filed from it are two lines,
  with a blank line between, since Markdown joins adjacent lines into
  one paragraph and `lint-body` reads the join as a sentence broken
  mid-line
- a thing not live yet (a tag not pushed, commits not pushed) gets its
  future URL, or its branch's, and 「push 後に有効」
- when nothing remote exists, no URL; the record's `urls:` line says so

Never hand over a path under a scratchpad, `/tmp` or `/var/folders`:
it can be wiped before the reader opens it. Move the file somewhere
durable, or say it is temporary.

Then close the record opened in step 0. It ends with the declaration and
the delivered text in full — not 「PR 本文を参照」 or a path to a draft
file, since a PR body gets edited and a draft gets deleted — after the
log of what was tried. In full means what the reader saw: code and
mermaid blocks, the URL lines, and the closing question or leftovers
list that followed the text, in the final version after any rewrite on
delivery (an image upload). The declaration stays in the record even
when it was deleted for a chat message. Append the draft
with `cat <draft> >> <record>` rather than retyping it; records that
retyped it lost a diagram to a 「(mermaid: ...)」 placeholder and dropped
the closing question.

```markdown
# <slug>

- reader: <who, and what they will do with the text>
- source: <what the text was made from>
- destination: <PR body | issue | terminal | notes app | chat>

## Log

- <one bullet per attempt, failure or change, in the order it happened>
- user: 「<a remark the user made while you drafted, if any>」
- diagram: <rendered and checked | not rendered, and why — only when there is one>
- reader-pass: <N questions; M answered in the text; the rest not needed, and why | not run, and why>
- lint: <osekkai clean on first run | N findings, fixed>; <lint-body the same, or not run>
- reread: <what rereading the lint's fixes changed | nothing changed | no fix was made>
- urls: <the URL lines handed over | none: nothing remote>

## Delivered

<!-- osekkai: ... -->

<the text as handed over>
```

When the text comes back with feedback, the record grows by one round
per return, in this shape, so that rereading it later shows what was
said and what changed for it:

```markdown
## Round 2

- feedback: <what the reader said, as close to their words as possible; one line per point>
- learned: <the general mistake behind it, if there is one>

### Log

- <what changed for each point, in the order it happened>
- lint: <as in the first log>

### Delivered

<the text as handed over, in full>
```

The author's records held this three ways (a blank line, a `## Log (2nd
round)`, a `###` per reader) and some rounds lost the reader's words;
this shape is what they settled on. A summary for several readers at
once is not a round: it is one `###` per reader under `## Delivered`.

Before reporting the work done, run `osekkai record check <record>`. It
checks the heading against the file name, the header lines, the log's
`lint:` line, each round's parts, and lints every delivered text the
way step 3 does. Run it on the record you just closed, not on old ones:
rules change, and an old record was judged by the rules of its day.

The `destination:` line decides two things the hand-over depends on:
whether the declaration would show, and whether mermaid renders. Ask
when you do not know; one record guessed both for a notes app. The
`lint:` line is there even when the lint found nothing, since a clean
run and a skipped one otherwise leave the same record.

Only three of fifty-one records had a round, while feedback was given
far more often. So:

- Any comment on a delivered text opens a round, even one word in the
  terminal, and so does any edit after review. Find the record by slug.
- Feedback not from the reader is tagged:
  `- feedback (reviewer): …`, `- feedback (review agent): …`.
- When a feedback names a mistake, `learned:` is never left empty.
- A feedback with two points is two `feedback:` lines, and the round's
  log says what changed for each. One round fixed the fact the reader
  corrected and left their 「って何?」 unanswered.
- 「X って何?」 means the declaration missed a term. Reword X or gloss
  it, and put X on the `unknown` list when it was reworded away, so the
  lint keeps it out of the next round too.
- A follow-up document (the implementation report after a decision) is
  not a round. It gets its own record, whose header adds
  `- answers: <earlier slug>` and quotes the feedback that led to it.

The record stays on the author's machine: the source may hold things that
must not leave it, which is also why the osekkai repository holds only
fictional examples.

## Worked examples

`tests/fixtures/examples/` in the osekkai repository holds the author's
accepted outputs: an investigation memo for a teammate, a discussion
summarized for an outsider and for the manager who has to decide, a PR
body with a diagram and its caption, and an end-of-task report that ends
with its URL lines and a yes-or-no question, with no `purpose`. Read
them to see the state change the shape before writing a new kind.
