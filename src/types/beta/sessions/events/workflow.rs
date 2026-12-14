// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

/// A workflow run was created. A workflow run is background work that the session's agent starts. Emitted
/// once per run, before the run's other `workflow_run.*` events.
///
/// On the wire: a JSON object with `"type": "workflow_run.created"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workflow_run.created")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunCreatedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Description that the agent gave the run, passed on as written, or `null` if it gave none.
    #[wire(required)]
    pub description: Option<String>,
    /// Name that the agent gave the run, passed on as written, or a name that the server assigned.
    pub name: String,
    /// The phases that the run's plan declares, in the plan's order. Can be empty.
    #[wire(lazy)]
    pub phases: Vec<BetaManagedAgentsWorkflowRunPhase>,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// Identifier of the run. The same value is on all of the run's `workflow_run.*` events.
    pub workflow_run_id: String,
    pub(crate) rest: Rest,
}

/// A workflow run met an error, or an error kept a run from being created. A run that ends with a `result.type`
/// of `error` emits this event before its `workflow_run.status_ended`, with the same `error`.
///
/// On the wire: a JSON object with `"type": "workflow_run.error"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workflow_run.error")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunErrorEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Why the run did not finish, or was not created.
    #[wire(lazy)]
    pub error: BetaManagedAgentsWorkflowRunErrorObject,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// Identifier of the run that met the error, or `null` when the error kept a run from being created.
    #[wire(required)]
    pub workflow_run_id: Option<String>,
    pub(crate) rest: Rest,
}

/// Why a workflow run did not finish, or was not created. More types may be added. On `workflow_run.status_ended`,
/// for a `type` you do not recognize, rely on the event's `result.type`.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsWorkflowRunErrorObject {
    /// The run reached its time limit.
    ///
    /// `"type": "timeout_error"`
    #[doc(alias = "timeout_error")]
    #[wire("timeout_error")]
    Timeout(BetaManagedAgentsTimeoutWorkflowRunErrorObject),
    /// The plan, a program that the agent wrote, failed, or the server refused it.
    ///
    /// `"type": "program_error"`
    #[doc(alias = "program_error")]
    #[wire("program_error")]
    Program(BetaManagedAgentsProgramWorkflowRunErrorObject),
    /// A failure that has no type of its own.
    ///
    /// `"type": "unknown_error"`
    #[wire("unknown_error")]
    UnknownError(BetaManagedAgentsUnknownWorkflowRunErrorObject),
    /// The run exceeded the limit on the number of threads that a run can create.
    ///
    /// `"type": "thread_limit_error"`
    #[doc(alias = "thread_limit_error")]
    #[wire("thread_limit_error")]
    ThreadLimit(BetaManagedAgentsThreadLimitWorkflowRunErrorObject),
    /// No run was created, because the session was at its limit of open workflow runs, which are runs
    /// that have not ended. Only `workflow_run.error` carries this type.
    ///
    /// `"type": "max_workflow_runs_error"`
    #[doc(alias = "max_workflow_runs_error")]
    #[wire("max_workflow_runs_error")]
    MaxWorkflowRuns(BetaManagedAgentsMaxWorkflowRunsWorkflowRunErrorObject),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsWorkflowRunErrorObject {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Timeout(_) => "timeout_error",
            Self::Program(_) => "program_error",
            Self::UnknownError(_) => "unknown_error",
            Self::ThreadLimit(_) => "thread_limit_error",
            Self::MaxWorkflowRuns(_) => "max_workflow_runs_error",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }

    /// Returns the variant's `message` field, or `None` if there is none.
    ///
    /// This works for `Unknown` too.
    #[must_use]
    #[inline]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Timeout(value) => Some(value.message.as_str()),
            Self::Program(value) => Some(value.message.as_str()),
            Self::UnknownError(value) => Some(value.message.as_str()),
            Self::ThreadLimit(value) => Some(value.message.as_str()),
            Self::MaxWorkflowRuns(value) => Some(value.message.as_str()),
            Self::Unknown(value) => value.as_json()["message"].as_str(),
        }
    }
}

impl From<BetaManagedAgentsTimeoutWorkflowRunErrorObject>
    for BetaManagedAgentsWorkflowRunErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsTimeoutWorkflowRunErrorObject) -> Self {
        Self::Timeout(value)
    }
}

impl From<BetaManagedAgentsProgramWorkflowRunErrorObject>
    for BetaManagedAgentsWorkflowRunErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsProgramWorkflowRunErrorObject) -> Self {
        Self::Program(value)
    }
}

impl From<BetaManagedAgentsUnknownWorkflowRunErrorObject>
    for BetaManagedAgentsWorkflowRunErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsUnknownWorkflowRunErrorObject) -> Self {
        Self::UnknownError(value)
    }
}

impl From<BetaManagedAgentsThreadLimitWorkflowRunErrorObject>
    for BetaManagedAgentsWorkflowRunErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsThreadLimitWorkflowRunErrorObject) -> Self {
        Self::ThreadLimit(value)
    }
}

impl From<BetaManagedAgentsMaxWorkflowRunsWorkflowRunErrorObject>
    for BetaManagedAgentsWorkflowRunErrorObject
{
    #[inline]
    fn from(value: BetaManagedAgentsMaxWorkflowRunsWorkflowRunErrorObject) -> Self {
        Self::MaxWorkflowRuns(value)
    }
}

/// A phase that a workflow run's plan declares.
#[derive(Clone, Object)]
#[wire(reply)]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunPhase {
    /// Unique identifier for the phase.
    pub id: String,
    /// Description that the agent gave the phase, passed on as written, or `null` if it gave none.
    #[wire(required)]
    pub description: Option<String>,
    /// Name that the agent gave the phase, passed on as written.
    pub name: String,
    pub(crate) rest: Rest,
}

/// A workflow run's plan left a phase, or the run's end closed it. Emitted once for every `workflow_run.phase_started`
/// event, before the run's `workflow_run.status_ended` event. The event does not say whether the plan
/// finished the phase's work, or why it left.
///
/// On the wire: a JSON object with `"type": "workflow_run.phase_ended"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workflow_run.phase_ended")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunPhaseEndedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Identifier of the `workflow_run.phase_started` event that opened the phase.
    pub phase_started_id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// Identifier of the run. The same value is on all of the run's `workflow_run.*` events.
    pub workflow_run_id: String,
    /// Identifier of the phase, as in `phases` on the run's `workflow_run.created` event.
    pub workflow_run_phase_id: String,
    pub(crate) rest: Rest,
}

/// A workflow run's plan entered a phase.
///
/// On the wire: a JSON object with `"type": "workflow_run.phase_started"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workflow_run.phase_started")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunPhaseStartedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// Identifier of the run. The same value is on all of the run's `workflow_run.*` events.
    pub workflow_run_id: String,
    /// Identifier of the phase, as in `phases` on the run's `workflow_run.created` event.
    pub workflow_run_phase_id: String,
    pub(crate) rest: Rest,
}

/// How a workflow run ended.
#[derive(Clone, Debug, PartialEq, Union)]
#[wire(reply, by = "type")]
#[non_exhaustive]
pub enum BetaManagedAgentsWorkflowRunResult {
    /// The run's plan, a program that the agent wrote, finished. This does not say whether the work succeeded.
    ///
    /// `"type": "completed"`
    #[wire("completed")]
    Completed(BetaManagedAgentsWorkflowRunResultCompleted),
    /// The run failed or reached its time limit.
    ///
    /// `"type": "error"`
    #[wire("error")]
    Error(BetaManagedAgentsWorkflowRunResultErrorObject),
    /// The agent stopped the run.
    ///
    /// `"type": "stopped"`
    #[wire("stopped")]
    Stopped(BetaManagedAgentsWorkflowRunResultStopped),
    /// A value that this version of the SDK has no variant for. In a `match`, use `_` instead
    /// of `Unknown`, because a later version may add a variant for the value.
    Unknown(UnknownVariant),
}

impl BetaManagedAgentsWorkflowRunResult {
    /// Returns the `type` of the variant. For `Unknown`, returns the `type` field of the JSON, or `""`
    /// if it is missing or not a string.
    #[inline]
    #[must_use]
    pub fn kind(&self) -> &str {
        match self {
            Self::Completed(_) => "completed",
            Self::Error(_) => "error",
            Self::Stopped(_) => "stopped",
            Self::Unknown(value) => value.as_json()["type"].as_str().unwrap_or_default(),
        }
    }
}

impl From<BetaManagedAgentsWorkflowRunResultCompleted> for BetaManagedAgentsWorkflowRunResult {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunResultCompleted) -> Self {
        Self::Completed(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunResultErrorObject> for BetaManagedAgentsWorkflowRunResult {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunResultErrorObject) -> Self {
        Self::Error(value)
    }
}

impl From<BetaManagedAgentsWorkflowRunResultStopped> for BetaManagedAgentsWorkflowRunResult {
    #[inline]
    fn from(value: BetaManagedAgentsWorkflowRunResultStopped) -> Self {
        Self::Stopped(value)
    }
}

/// The run's plan, a program that the agent wrote, finished. This does not say whether the work succeeded.
///
/// On the wire: a JSON object with `"type": "completed"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "completed")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunResultCompleted {
    pub(crate) rest: Rest,
}

/// The run failed or reached its time limit.
///
/// On the wire: a JSON object with `"type": "error"`.
#[derive(Clone, Object)]
#[wire(reply, fixed_tag = "error")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunResultErrorObject {
    /// Why the run did not finish.
    #[wire(lazy)]
    pub error: BetaManagedAgentsWorkflowRunErrorObject,
    pub(crate) rest: Rest,
}

/// The agent stopped the run.
///
/// On the wire: a JSON object with `"type": "stopped"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "stopped")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunResultStopped {
    pub(crate) rest: Rest,
}

/// A workflow run ended. Emitted once per run, as the last of the run's `workflow_run.*` events.
///
/// On the wire: a JSON object with `"type": "workflow_run.status_ended"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workflow_run.status_ended")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunStatusEndedEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// How the run ended.
    #[wire(lazy)]
    pub result: BetaManagedAgentsWorkflowRunResult,
    /// Identifier of the run. The same value is on all of the run's `workflow_run.*` events.
    pub workflow_run_id: String,
    pub(crate) rest: Rest,
}

/// A workflow run is idle. Emitted each time the run goes idle, whatever the cause. If the run ends while
/// idle, no `workflow_run.status_running` comes between this event and its `workflow_run.status_ended`.
///
/// On the wire: a JSON object with `"type": "workflow_run.status_idle"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workflow_run.status_idle")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunStatusIdleEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// Identifier of the run. The same value is on all of the run's `workflow_run.*` events.
    pub workflow_run_id: String,
    pub(crate) rest: Rest,
}

/// A workflow run is running. Emitted when the run starts to execute, and each time it resumes after
/// being idle. A run that starts idle emits `workflow_run.status_idle` first.
///
/// On the wire: a JSON object with `"type": "workflow_run.status_running"`.
#[derive(Clone, Object)]
#[wire(reply, tag = "workflow_run.status_running")]
#[non_exhaustive]
pub struct BetaManagedAgentsWorkflowRunStatusRunningEvent {
    /// Unique identifier for this event.
    pub id: String,
    /// Timestamp when this event was processed.
    pub processed_at: Option<Timestamp>,
    /// Identifier of the run. The same value is on all of the run's `workflow_run.*` events.
    pub workflow_run_id: String,
    pub(crate) rest: Rest,
}
