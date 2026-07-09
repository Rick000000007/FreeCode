use super::engine::AgentStatus;
use std::collections::HashMap;

/// Tracks agent execution state
#[derive(Debug, Clone)]
pub struct AgentState {
    pub status: AgentStatus,
    pub iterations: usize,
    pub tool_calls_executed: usize,
    pub current_step: Option<String>,
    pub error: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
}

impl AgentState {
    pub fn new() -> Self {
        Self {
            status: AgentStatus::Idle,
            iterations: 0,
            tool_calls_executed: 0,
            current_step: None,
            error: None,
            metadata: HashMap::new(),
            start_time: None,
            end_time: None,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
        self.start_time = Some(chrono::Utc::now());
    }

    pub fn is_active(&self) -> bool {
        matches!(self.status, AgentStatus::Running)
    }

    pub fn duration(&self) -> Option<chrono::Duration> {
        match (self.start_time, self.end_time) {
            (Some(start), Some(end)) => Some(end.signed_duration_since(start)),
            (Some(start), None) => Some(chrono::Utc::now().signed_duration_since(start)),
            _ => None,
        }
    }

    pub fn to_summary(&self) -> String {
        let mut summary = format!("Status: {:?}\n", self.status);
        summary.push_str(&format!("Iterations: {}\n", self.iterations));
        summary.push_str(&format!("Tool calls: {}\n", self.tool_calls_executed));
        
        if let Some(step) = &self.current_step {
            summary.push_str(&format!("Current step: {}\n", step));
        }
        
        if let Some(duration) = self.duration() {
            summary.push_str(&format!("Duration: {}s\n", duration.num_seconds()));
        }
        
        if let Some(error) = &self.error {
            summary.push_str(&format!("Error: {}\n", error));
        }
        
        summary
    }
}

impl Default for AgentState {
    fn default() -> Self {
        Self::new()
    }
}
