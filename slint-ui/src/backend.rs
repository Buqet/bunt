//! Compatibility boundary between the Slint UI and the existing backend.
//!
//! The current Tauri implementation remains the source of truth.  This module
//! deliberately contains no Tauri types: a future Windows adapter can map
//! `CommandRequest` to Tauri `invoke` and forward the five existing events to
//! `EventSink` without changing Slint components.

use std::fmt;
use std::sync::{Arc, Mutex};

/// A command name and its JSON-compatible payload, kept opaque during the
/// first migration stages so all existing command contracts can be preserved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandRequest {
    pub name: String,
    pub payload: String,
}

impl CommandRequest {
    pub fn new(name: impl Into<String>, payload: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            payload: payload.into(),
        }
    }
}

/// Opaque command response. The adapter does not reinterpret backend JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandResponse {
    pub payload: String,
}

/// Events emitted by the existing backend and consumed by Slint pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendEvent {
    pub name: String,
    pub payload: String,
}

impl BackendEvent {
    pub fn new(name: impl Into<String>, payload: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            payload: payload.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendError {
    UnsupportedCommand(String),
    Transport(String),
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedCommand(name) => write!(f, "unsupported backend command: {name}"),
            Self::Transport(message) => write!(f, "backend transport error: {message}"),
        }
    }
}

impl std::error::Error for BackendError {}

/// UI-facing backend contract. Implementations may be Tauri-compatible,
/// Windows-native, or a test double; Slint code only depends on this trait.
pub trait BackendPort: Send + Sync {
    fn invoke(&self, request: CommandRequest) -> Result<CommandResponse, BackendError>;
    fn add_event_sink(&self, sink: EventSink) -> usize;
    fn remove_event_sink(&self, id: usize);
}

pub type EventSink = Arc<dyn Fn(BackendEvent) + Send + Sync + 'static>;

/// Transitional event hub used by the Slint shell while the real transport is
/// wired in. It is intentionally permissive: command forwarding is supplied by
/// the platform adapter, while event fan-out is shared by all pages.
pub struct CompatibilityBackend {
    sinks: Mutex<Vec<(usize, EventSink)>>,
    next_sink_id: Mutex<usize>,
}

impl CompatibilityBackend {
    pub fn new() -> Self {
        Self {
            sinks: Mutex::new(Vec::new()),
            next_sink_id: Mutex::new(1),
        }
    }

    pub fn emit(&self, event: BackendEvent) {
        let sinks = self.sinks.lock().expect("backend sinks poisoned").clone();
        for (_, sink) in sinks {
            sink(event.clone());
        }
    }
}

impl Default for CompatibilityBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl BackendPort for CompatibilityBackend {
    fn invoke(&self, request: CommandRequest) -> Result<CommandResponse, BackendError> {
        Err(BackendError::UnsupportedCommand(request.name))
    }

    fn add_event_sink(&self, sink: EventSink) -> usize {
        let mut next_id = self.next_sink_id.lock().expect("backend id poisoned");
        let id = *next_id;
        *next_id += 1;
        self.sinks
            .lock()
            .expect("backend sinks poisoned")
            .push((id, sink));
        id
    }

    fn remove_event_sink(&self, id: usize) {
        self.sinks
            .lock()
            .expect("backend sinks poisoned")
            .retain(|(sink_id, _)| *sink_id != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn event_hub_forwards_and_removes_sinks() {
        let backend = CompatibilityBackend::new();
        let received = Arc::new(Mutex::new(Vec::new()));
        let copy = Arc::clone(&received);
        let id = backend.add_event_sink(Arc::new(move |event| {
            copy.lock().unwrap().push(event.name);
        }));

        backend.emit(BackendEvent::new("module-progress", "{}"));
        assert_eq!(received.lock().unwrap().as_slice(), &["module-progress"]);

        backend.remove_event_sink(id);
        backend.emit(BackendEvent::new("navigate", "{}"));
        assert_eq!(received.lock().unwrap().as_slice(), &["module-progress"]);
    }
}
