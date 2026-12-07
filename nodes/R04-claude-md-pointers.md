# R04 — claude-md-pointers

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | R03 | none | S |

**Owns:** nothing new; it changes `CLAUDE.md` (R03).

**Resolves:** #6

## Purpose
`CLAUDE.md` still sends a reader to `AGENTS.md` for "the agreed roadmap (the UI layer is next, with one open question
to put to the user)". Since the adoption, `AGENTS.md` holds the rules and points to `SPEC.md` for the plan; the plan
and the state are in `SPEC.md` and `docs/graph.yaml`, and the UI layer is done.

After this node `CLAUDE.md` says where things live: the rules (the non-negotiables, the test gate, the hard-won X11
lessons, building a node) in `AGENTS.md`; what is done, what is planned and the open decisions in `SPEC.md`; the nodes
and the gate in `docs/graph.yaml`. It still holds no rules of its own.

## Tests
No new test. The red target is
`grep -q 'SPEC.md' CLAUDE.md && grep -q 'docs/graph.yaml' CLAUDE.md && ! grep -qi 'roadmap' CLAUDE.md`, which exits 1
today and 0 after.

## Changes
- `CLAUDE.md`: the pointer paragraph, as above; its closing line (no rules of its own) stays.

## Gate
- **R04-AC-1** — `CLAUDE.md` names `AGENTS.md` for the rules and `SPEC.md` and `docs/graph.yaml` for the plan and the state, and no longer names a roadmap in `AGENTS.md` or the UI layer as next. *Verify:* `grep -q 'SPEC.md' CLAUDE.md && grep -q 'docs/graph.yaml' CLAUDE.md && ! grep -qi 'roadmap' CLAUDE.md` exits 0.
- **R04-AC-2** — `CLAUDE.md` adds no rule of its own: every instruction it gives is a pointer to another file. *Verify:* the PR's diff, reviewed.

## Risks
- None; `CLAUDE.md` is read by agents only, and nothing tests it.
