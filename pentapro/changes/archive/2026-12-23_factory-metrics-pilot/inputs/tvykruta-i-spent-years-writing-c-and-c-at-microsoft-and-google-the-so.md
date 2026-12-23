---
title: "I spent years writing C and C++ at Microsoft and Google. The software process…"
author: "Tomas Vykruta (@tvykruta)"
source: "https://x.com/tvykruta/status/2135051134892912721"
published: 2026-12-21
saved: 2026-12-23
type: post
tags: [x, post]
---

# I spent years writing C and C++ at Microsoft and Google. The software process…

**Author:** Tomas Vykruta ([@tvykruta](https://x.com/tvykruta))
**Date:** December 21, 2026 at 01:33 PM
**Source:** https://x.com/tvykruta/status/2135051134892912721

---

I spent years writing C and C++ at Microsoft and Google. The software process we spent 30 years perfecting was built for humans typing at human speed.

It is dead.

In the last 8 weeks my coding agents merged 2,508 PRs into one repo.
First 4 weeks: 1,037 merged.
Last 4 weeks: 1,471 merged.
At Google the median engineer landed about 3 changes a week.
2,508 PRs is 16 years of a Google engineer's career, compressed into 8 weeks.
BOOKMARK this. Every engineering team on earth is about to hit this wall. Below is the real data on what explodes when you cross it, and the exact 5-step recipe you can copy and implement on your own repo.

Peak day: 107 PRs merged.
Peak hour: 31 merges, with 20 agents shipping side by side.
On my main dev branch, a new PR lands every 11 minutes on average. Nearly 1 in 3 land within 5 minutes of the last one. Nearly 1 in 10 land within 60 seconds. Some landed 1 second apart.
Here is what explodes at that speed:

Branches go stale before CI finishes. Merges land every 11 minutes while tests take 20 to 35 minutes. In my last 200 PRs, 29% had to pull develop back in just to stay alive, and 16 did it 2 to 3 times.

CI turns into a bonfire. In 2 weeks, 914 merged PRs triggered 15,250 CI runs. Over a quarter (26.7% in a 3-day sample) were killed mid-flight as new commits landed. One shared helper quietly forced 1,382 extra tests onto every PR, turning 270-test changes into 3,000-test runs.
Green PRs still break your repo. Two agents passed CI independently, created the exact same database migration (0370), and merged 37 seconds apart. Instant broken deploys. A 2026 study of 33,596 agent PRs proves this is structural: 79.4% overlap another open agent PR, with a 41.7% conflict rate across agents: http://arxiv.org/html
OpenAI's Codex team (3 to 7 engineers shipping ~1,500 PRs) put it best: corrections are cheap, waiting is expensive.
http://openai.com/index/harness-engineering

Here is the exact 5-step recipe to replace the human-paced SDLC:

Step 1: Turn on GitHub Merge Queue + auto-merge on develop.
Set batch size to 2 to 3 PRs with up to 3 parallel builds. Stop clicking merge by hand and let the queue test combined branches before landing. GitHub cut wait-to-ship 33% across 2,500 PRs a month doing this:
http://blog.github.com/engineering/engineering-principles/how-github-uses-merge-queue-to-ship-hundreds-of-changes-every-day
Step 2: Split CI into two tiers (pre-merge fast, post-merge full).
Pre-merge gate (90 to 120s target): run only fast tests tied to changed files plus lint, design-doc, and migration checks. Post-merge on develop: run browser tests and the full suite automatically, with instant rollback and alerts if anything breaks. This is Google's two-tier CI model:
http://xgwang.me/google-ci

Step 3: Fix selective test execution.
Map each test to the files it actually reads and strip shared-setup helpers that taint every test, so small PRs run 20 to 300 tests instead of 3,000 (Stripe's model: ~5% of tests on average, under 10% of full-suite cost):
http://stripe.dev/blog
Step 4: End migration collisions and flaky reruns permanently.
Derive database migration order from git history instead of manual numbers (Mergify's alembic-git-revisions) and quarantine flaky tests so they still report without blocking merges (Trunk's model):
http://julien.danjou.info/blog/fixing-alembics-multiple-heads-problem-with-git
http://docs.trunk.io/flaky-tests/quarantining

Step 5: Keep production 100% locked down.
Ship main only through frozen release/* branches where every check is mandatory, plus an automated diff comparing every live public page on DEV against PROD so nothing silently breaks.
What you gain from this setup:
Dev merge wait drops from 20 to 35 minutes toward a 2 minute target.

Far fewer cancelled CI runs and rebase loops because PRs test once in the queue.
No more dual-migration deploy outages or 20 minute flaky reruns blocking merges.

Agents spend their time shipping features and checks instead of sitting idle waiting on CI or human clicks.

No giant Bazel rewrite, no paid merge-queue vendor, and zero weakening of production.
Most teams still worship human code review as their safety net. At 100 PRs a day, a human clicking merge is not quality control. It is a bottleneck from a dead era.
The future of software engineering isn't faster humans reviewing PRs. It's an architecture built to absorb 100x the speed.

Tags: @dhh @GergelyOrosz @steipete
