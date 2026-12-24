---
title: "I spent years writing C and C++ at Microsoft and Google. The software process…"
author: "Tomas Vykruta (@tvykruta)"
source: "https://x.com/tvykruta/status/2135051134892912721"
published: 2026-12-21
saved: 2026-12-23
type: summary
tags: [x, post, summary]
---

# Summary of external reference post

**Author:** Tomas Vykruta ([@tvykruta](https://x.com/tvykruta))
**Source:** https://x.com/tvykruta/status/2135051134892912721
**Published:** 2026-12-21

This file replaces the earlier locally saved full text of the third-party post with a concise summary and source link to avoid redistributing the complete external text. The previously committed full text had SHA-256 `bff4f6b3d400a012099a8416d65dcc27e690dbafe35605cea4287e5a8f4368d6`; see [the disclosure note](../../../../../docs/agents/runs/factory-metrics-pilot/inputs-disclosure.md) for provenance and hash details.

## Summary of the claims

The author describes a high-throughput coding-agent workflow (thousands of merged PRs in weeks, with agents shipping concurrently) and argues that human-paced branch, CI and merge practices do not scale at that volume. Reported pain points include branches becoming stale before slow CI finishes, high CI cost and cancellation volume, independently passing changes that conflict or fail when combined (including duplicate database migrations), flaky-test reruns, manual merge bottlenecks and production-protection risk.

The post proposes a five-step adaptation: (1) use a merge queue with auto-merge when branch/volume conditions justify it; (2) split CI into faster pre-merge and fuller post-merge tiers; (3) map selective tests to changed files to avoid broad shared-setup costs; (4) prevent migration collisions and quarantine flaky tests without hiding them; and (5) protect production and release branches with mandatory checks and deployed-environment verification. The claims are the author's observations from one repository and are not universal targets or evidence of identical gains elsewhere. The PentaPRO evaluation in [the proposal](pentapro-agent-scale-engineering-proposal.md) deliberately treats only the transferable integration principle as relevant and records which items remain future roadmap work.
