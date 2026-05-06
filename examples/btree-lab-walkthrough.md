# Btree Lab Walkthrough

The fixture is intentionally compact, so the review starts with the cases that pull farthest apart.

| Case | Focus | Score | Lane |
| --- | --- | ---: | --- |
| baseline | index fit | 221 | ship |
| stress | join width | 189 | ship |
| edge | constraint risk | 172 | ship |
| recovery | plan drift | 224 | ship |
| stale | index fit | 140 | ship |

Start with `recovery` and `stale`. They create the widest contrast in this repository's fixture set, which makes them better review anchors than the middle cases.

`recovery` is the optimistic case; use it to make sure the scoring path still rewards strong signal.
