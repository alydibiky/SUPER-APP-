//! Graphics-memory planner: before loading a model, decide which loaded models to unload.
//!
//! Rules (all exact, in whole megabytes):
//! 1. A model that is already loaded needs nothing.
//! 2. Keep `reserve_mb` free for the context cache and Windows.
//! 3. Never unload a pinned model (e.g. the manager/brain that must always answer).
//! 4. Unload the least recently used models first, and only as many as needed.
//! 5. If it can't fit even after that, say why instead of guessing.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loaded {
    pub id: String,
    pub size_mb: u64,
    pub pinned: bool,
    pub last_used: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Want {
    pub id: String,
    pub size_mb: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    /// Bigger than the whole usable budget, even with nothing else loaded.
    TooBig { need_mb: u64, usable_mb: u64 },
    /// Would fit, but pinned models take the space.
    PinnedInTheWay { need_mb: u64, free_after_unpinned_mb: u64 },
}

/// Returns the ids to unload, in order, or why it can't fit.
pub fn plan_load(budget_mb: u64, reserve_mb: u64, loaded: &[Loaded], want: &Want) -> Result<Vec<String>, PlanError> {
    if loaded.iter().any(|m| m.id == want.id) {
        return Ok(Vec::new());
    }
    let usable = budget_mb.saturating_sub(reserve_mb);
    if want.size_mb > usable {
        return Err(PlanError::TooBig { need_mb: want.size_mb, usable_mb: usable });
    }
    // Count what stays in use (not "what is free"): if the loaded models already exceed the budget,
    // "free" would be stuck at 0 and hide how far over we are.
    let mut used: u64 = loaded.iter().fold(0u64, |a, m| a.saturating_add(m.size_mb));
    let fits = |used: u64| used.saturating_add(want.size_mb) <= usable;
    if fits(used) {
        return Ok(Vec::new());
    }
    // Least recently used first; ties broken by id so the plan is always the same for the same input.
    let mut candidates: Vec<&Loaded> = loaded.iter().filter(|m| !m.pinned).collect();
    candidates.sort_by(|a, b| a.last_used.cmp(&b.last_used).then_with(|| a.id.cmp(&b.id)));
    let mut out = Vec::new();
    for m in candidates {
        if fits(used) {
            break;
        }
        used = used.saturating_sub(m.size_mb);
        out.push(m.id.clone());
    }
    if fits(used) {
        Ok(out)
    } else {
        Err(PlanError::PinnedInTheWay { need_mb: want.size_mb, free_after_unpinned_mb: usable.saturating_sub(used) })
    }
}
