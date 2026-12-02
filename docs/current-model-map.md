# Current Model Map

**Guide version:** 2026-11-22 (`~/guide.md`, ~1,990 lines)
**Sections read:** Part I (§0–§18), Part II (§II.18–§II.30), and §19–§25
**Last sync:** 2026-12-01
**Agent role:** docs-writer (documentation update, Markdown only)
**Task:** Bring the tracking docs in line with the merged v2.0.0 release (PR #52, merge `32f1569`, CI run `46622418623`)

## Models used this session

| Role | Model | Notes |
|------|-------|-------|
| Documentation writer (this task) | interactive session model | Markdown edits only; no build or test commands |
| `domain-dev` subagent | `nvidia/z-ai/glm-5.3-flash` | Domain slice for the v2.0.0 fixes |
| `ui-dev` subagent | `nvidia/nvidia/nemotron-3.5-lightning-30b-a3b` | UI slice; the first choice returned a content-after-finish error, so the session fell back to this model |

Subagents run on NVIDIA tier-2 models per the owner directive. The interactive
session stays on the default entry model, with the NVIDIA tier as the fallback
if the free pool is exhausted.
