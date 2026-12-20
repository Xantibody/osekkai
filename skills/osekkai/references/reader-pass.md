# Reader pass

Before a text is handed over, a reader who is not the writer tries the
reader's task on it. The writer knows what the text means to say and
reads that into it, which hides what the text leaves out.

## When

Once per document, after the review that ends step 2 and before the
lint, so that whatever it changes is linted. A round of feedback does
not repeat it: the real reader has just read the text.

Skip it only when no subagent can be started, and say so in the log.

## Brief

Give the subagent this brief, with the record's reader line and the
text filled in, and nothing else: no source, no conversation, no
record. What the text does not say, this reader does not have.

```text
You are the reader described below. Read the text once, as that
reader, and try to do what the reader line says you will do with it.

Reader: <the record's reader line>

Return only what stops you, as questions in the language of the text,
at most five, the most blocking first. Look for these in particular:

- Something is stored or sent, and you cannot say where it is kept or
  what one entry looks like.
- Something connects to something else, and you cannot name what is at
  the other end.
- An error or a failure is mentioned, and you cannot say what happened
  or what to check next.
- An option is chosen or recommended, and the reason given would hold
  for the other options too.

Do not suggest rewrites, and do not comment on style or length. If
nothing stops you, say so and return no question.

Text:
<the text, declaration included>
```

## Reading what comes back

- The questions are the reader's and the judgment is the writer's. It
  asks something of almost every text: in the trial, three texts that
  had come back from their readers with no feedback still got the
  maximum number of questions each.
- A question the reader needs answered to do their task gets its answer
  in the text. One they do not need is dropped, and the log says why.
- It does not ask about a word the model knows. A body that came back
  with 「ETag って何?」 got no such question, so the `unknown` list is
  still the writer's work.
- The log gets one line:
  `- reader-pass: 5 questions; 2 answered in the text; 3 not needed (<why>)`.

## What this rests on

- A trial on eight delivered texts from the author's records, one
  subagent each, about seven seconds and forty thousand tokens a run.
  - Both texts that had been sent back for a missing shape — 「JSON で
    書く」 with no entry shown, 「S3 互換のクライアントで取れる」 with no
    endpoint named — got that question.
  - Two of the eight were not counted: one input carried the feedback
    itself, and one text's feedback was about something outside it.
- Writers who were not told how their readers did expected 63% of them
  to pick the right answer; 48% did. Writers who were told, or who did
  the readers' task themselves, wrote a better next text (Traxler &
  Gernsbacher 1992, 1993).
- Reading with a set task found more defects than reading with a
  checklist, which did no better than reading with neither (Porter,
  Votta & Basili 1995). An independent replication did not reproduce
  the advantage.
- All of these are experiments with students; none used a subagent as
  the reader. No feedback from a reader is not proof that a text had no
  gap, so the trial cannot say how many of the questions were needed.
