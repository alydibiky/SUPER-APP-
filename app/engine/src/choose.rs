//! The automatic model chooser (Models screen U1–U2, `docs/MODELS_SCREEN.md`).
//!
//! The manager model says WHICH JOB a message is (fuzzy: the model decides). This code then decides
//! exactly WHICH MODEL does it and WHAT TO UNLOAD (exact: code decides):
//! 1. Ali's own pick ("Use a model yourself") wins if it is downloaded. If it can't fit, say why:
//!    never swap his pick for another without telling him.
//! 2. Otherwise the job's models in preference order, then the Brain's (general) list as a fallback.
//!    The first one that is downloaded AND fits (the memory planner may unload others) is used.
//! 3. If the job's best model isn't downloaded, suggest downloading it (the screen asks first).

use crate::memory::{plan_load, Loaded, PlanError, Want};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Job {
    General,
    EgyptianArabic,
    Coding,
    Search,
    Photos,
    SecondOpinion,
}

pub const ALL_JOBS: [Job; 6] = [Job::General, Job::EgyptianArabic, Job::Coding, Job::Search, Job::Photos, Job::SecondOpinion];

/// The team: for each job, model ids in order of preference.
pub type Team = Vec<(Job, Vec<String>)>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// Ali picked it himself.
    Manual,
    /// The job's first choice.
    Best,
    /// Not the first choice: the better ones are not downloaded or don't fit.
    Fallback,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub model: String,
    pub why: Why,
    /// Unload these first, in this order (from the memory planner).
    pub unload: Vec<String>,
    /// The job's first choice is not downloaded: offer it (ask first).
    pub suggest_download: Option<String>,
    /// Ali picked a model that is not downloaded; the automatic choice was used instead.
    pub manual_missing: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChooseError {
    /// No model for this job (or the Brain) is downloaded.
    NothingDownloaded,
    /// Ali's own pick can't fit in memory, even after unloading what may be unloaded.
    ManualDoesNotFit { model: String, why: PlanError },
    /// Downloaded models exist, but none fits (pinned models take the space).
    NothingFits { tried: Vec<String> },
}

fn prefs(team: &Team, job: Job) -> Vec<String> {
    team.iter().filter(|(j, _)| *j == job).flat_map(|(_, ids)| ids.iter().cloned()).collect()
}

/// `installed`: downloaded models and their size in MB. `loaded`: what is in memory now.
pub fn decide(
    job: Job,
    team: &Team,
    installed: &[(String, u64)],
    manual: Option<&str>,
    loaded: &[Loaded],
    budget_mb: u64,
    reserve_mb: u64,
) -> Result<Decision, ChooseError> {
    let size_of = |id: &str| installed.iter().find(|(i, _)| i == id).map(|(_, s)| *s);
    let mut manual_missing = None;
    if let Some(m) = manual {
        match size_of(m) {
            Some(size) => {
                let want = Want { id: m.to_string(), size_mb: size };
                return match plan_load(budget_mb, reserve_mb, loaded, &want) {
                    Ok(unload) => Ok(Decision { model: m.to_string(), why: Why::Manual, unload, suggest_download: None, manual_missing: None }),
                    Err(why) => Err(ChooseError::ManualDoesNotFit { model: m.to_string(), why }),
                };
            }
            None => manual_missing = Some(m.to_string()),
        }
    }
    let own = prefs(team, job);
    let suggest_download = own.first().filter(|id| size_of(id).is_none()).cloned();
    let mut order: Vec<String> = Vec::new();
    for id in own.iter().chain(prefs(team, Job::General).iter()) {
        if !order.contains(id) {
            order.push(id.clone());
        }
    }
    let mut tried = Vec::new();
    for id in &order {
        let Some(size) = size_of(id) else { continue };
        tried.push(id.clone());
        if let Ok(unload) = plan_load(budget_mb, reserve_mb, loaded, &Want { id: id.clone(), size_mb: size }) {
            let why = if own.first() == Some(id) { Why::Best } else { Why::Fallback };
            return Ok(Decision { model: id.clone(), why, unload, suggest_download, manual_missing });
        }
    }
    if tried.is_empty() { Err(ChooseError::NothingDownloaded) } else { Err(ChooseError::NothingFits { tried }) }
}
