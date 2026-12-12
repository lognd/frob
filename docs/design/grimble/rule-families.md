# Rule families: NEAT, COH, CI and DK

> **Status:** draft | **Owner:** grimble | **Decisions:** D59, D60, D118, D120, D121 | **Audience:** rule author

The grimble rule families that judge code and repository structure, each
stated once under one template: Purpose (what it judges and why),
Rules (the catalogue), Knobs (configuration and implementation
status), Decided and Open. NEAT lives in `grimble-lints`, COH beside it
(they judge code structure, not work accounting; docs/design/shared/charter.md section 1)
and CI and DK in `grimble-ci`; frob runs them only through the sibling
protocol (grmb-spec.md 20.2) and `[[check.tool]]` stages. This file
replaces neatness.md, cohesion.md and cicd.md. Type
precision (D119, formerly cohesion section 2) is in
[shared/universal-model.md](../shared/universal-model.md) section 10. Decision text is
in [decisions.toml](../../decisions/decisions.toml); the headings at the
end are its anchors.

Depends on shared/universal-model.md (answer lattice, polarity, capabilities,
section 4.6 annotate-or-opaque) and shared/rules.md. Evidence:
notes/research/neatness.md (NEAT), notes/research/lint-catalogue-2026-10-08
(ranking), notes/research/cicd-survey.md (CI and DK, 1069 repositories),
notes/review/formal-review-2026-10-08.md (COH).

## Contents

Normative: sections marked normative state the language or its checks; informative sections explain or record. Implementation status is per file (implemented, partial, planned).

| Sections | File | Purpose | Implementation |
|---|---|---|---|
| 1 | [rule-families-neat.md](rule-families-neat.md) | NEAT purpose, rules, knobs, decided, open | partial |
| 2 | [rule-families-coh.md](rule-families-coh.md) | COH001-COH004 purpose, rules, knobs, decided, open | implemented |
| 3 | [rule-families-ci.md](rule-families-ci.md) | CI/CD and deployment-language rules over GitHub Actions workflows and Dockerfiles | partial |

## Decision records

The decisions homed here. The index is [docs/decisions/README.md](../../decisions/README.md), generated from decisions.toml.

### D59

NEAT rule family (rule-families.md section 1): honesty with a grimble:effects vocabulary (spelled frob:effects when accepted; D120) and native markers, verified/contradicted/unverified claims where unverified is never clean; one level of abstraction (raw loops, section comments, dispatchers that own logic); caller-friendly signatures; thin hooks; never penalizes small functions; command-query separation off by default; existing linters bound where better per language; first ten rules named (accepted 2026-10-04 on the owner's instruction to resume implementation after review)

### D60

CI/CD (rule-families.md section 3): bind zizmor, actionlint, hadolint, checkov, tflint, kube-linter and ansible-lint through tool stages with JSON parsers; frob owns policy and CI-to-repository consistency rules (CI001-015, DK001-004) over GitHub Actions and Dockerfile adapters in U; infrastructure languages bound only; this repository adopts the zizmor and actionlint bindings first (accepted 2026-10-04 on the owner's instruction to resume implementation after review)

### D118

One job per function: COH001 output-slice groups over the data and control dependence graph with lo/hi bounds, COH002 decision with effects, COH003 mixed abstraction levels, COH004 vocabularies (Advisory); owned by grimble

### D120

Directive admission: a directive must be not derivable, not an exception in disguise, and consumed by two rules or verified; directives are namespaced by consumer (frob: accounting, grimble: design claims, crunk: design verdicts); frob:effects, grimble:effect, frob:pure, frob:honest merge into grimble:effects; core, shell, calls move to grimble:; dispatcher, trusted, idempotent, hook dropped

### D121

Purity and honesty are inferred from effects Bounds; NEAT037 ratchets inferred classes against the base without annotation; grimble:effects claims are for opaque boundaries and public contracts, and answers that rely on an unverified claim are conditional (reason assumed:claim), clean in CI, Unresolved at release

## Section map

Each numbered section below lives in the file named under it; the numbers are the citation numbers of this document ("rule-families.md section N").

## 1 NEAT: neatness
In [rule-families-neat.md](rule-families-neat.md#1-neat-neatness).

### 1.2 Rules
In [rule-families-neat.md](rule-families-neat.md#12-rules).

## 2 COH: function cohesion
In [rule-families-coh.md](rule-families-coh.md#2-coh-function-cohesion).

### 2.2 Rules
In [rule-families-coh.md](rule-families-coh.md#22-rules).

### 2.3 Knobs
In [rule-families-coh.md](rule-families-coh.md#23-knobs).

### 2.4 Decided
In [rule-families-coh.md](rule-families-coh.md#24-decided).

## 3 CI and DK: CI/CD and deployment languages
In [rule-families-ci.md](rule-families-ci.md#3-ci-and-dk-cicd-and-deployment-languages).

### 3.2 Rules
In [rule-families-ci.md](rule-families-ci.md#32-rules).

### 3.5 Open
In [rule-families-ci.md](rule-families-ci.md#35-open).

## 5 Reporting
In [rule-families-ci.md](rule-families-ci.md#51-one-report-per-rule-and-file-tool-versus-native).

### 5.1 One report per rule and file (tool versus native)
In [rule-families-ci.md](rule-families-ci.md#51-one-report-per-rule-and-file-tool-versus-native).
