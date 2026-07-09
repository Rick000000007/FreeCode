use tracing::{debug, info};

/// Plans multi-step tasks for the agent
pub struct Planner;

#[derive(Debug, Clone)]
pub struct Plan {
    pub steps: Vec<PlanStep>,
    pub estimated_tokens: usize,
}

#[derive(Debug, Clone)]
pub struct PlanStep {
    pub id: usize,
    pub description: String,
    pub tool: Option<String>,
    pub depends_on: Vec<usize>,
    pub status: StepStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
}

impl Planner {
    /// Create a simple plan from a task description
    pub fn plan(task: &str) -> Plan {
        info!("Creating plan for task: {}", task);

        // Simple heuristic-based planning
        let task_lower = task.to_lowercase();
        let mut steps = Vec::new();
        let mut step_id = 0;

        // Add initial analysis step
        steps.push(PlanStep {
            id: step_id,
            description: "Analyze the task and repository context".to_string(),
            tool: None,
            depends_on: vec![],
            status: StepStatus::Pending,
        });
        step_id += 1;

        // Check if task involves reading
        if task_lower.contains("read") || task_lower.contains("show") || task_lower.contains("find") {
            steps.push(PlanStep {
                id: step_id,
                description: "Read relevant files".to_string(),
                tool: Some("read_file".to_string()),
                depends_on: vec![0],
                status: StepStatus::Pending,
            });
            step_id += 1;
        }

        // Check if task involves searching
        if task_lower.contains("search") || task_lower.contains("find") {
            steps.push(PlanStep {
                id: step_id,
                description: "Search codebase for relevant code".to_string(),
                tool: Some("search_files".to_string()),
                depends_on: vec![0],
                status: StepStatus::Pending,
            });
            step_id += 1;
        }

        // Check if task involves editing
        if task_lower.contains("edit") || task_lower.contains("fix") || task_lower.contains("change") {
            steps.push(PlanStep {
                id: step_id,
                description: "Read files that need modification".to_string(),
                tool: Some("read_file".to_string()),
                depends_on: vec![0],
                status: StepStatus::Pending,
            });
            step_id += 1;

            steps.push(PlanStep {
                id: step_id,
                description: "Apply targeted edits".to_string(),
                tool: Some("edit_file".to_string()),
                depends_on: vec![step_id - 1],
                status: StepStatus::Pending,
            });
            step_id += 1;
        }

        // Check if task involves writing
        if task_lower.contains("write") || task_lower.contains("create") || task_lower.contains("add") {
            steps.push(PlanStep {
                id: step_id,
                description: "Create or write files".to_string(),
                tool: Some("write_file".to_string()),
                depends_on: vec![0],
                status: StepStatus::Pending,
            });
            step_id += 1;
        }

        // Check if task involves testing
        if task_lower.contains("test") || task_lower.contains("run") {
            steps.push(PlanStep {
                id: step_id,
                description: "Run tests or commands".to_string(),
                tool: Some("execute_command".to_string()),
                depends_on: vec![],
                status: StepStatus::Pending,
            });
            step_id += 1;
        }

        // Add final verification step
        steps.push(PlanStep {
            id: step_id,
            description: "Verify changes and provide summary".to_string(),
            tool: None,
            depends_on: (0..step_id).collect(),
            status: StepStatus::Pending,
        });

        Plan {
            steps,
            estimated_tokens: 1000 * step_id,
        }
    }

    /// Get next ready steps (all dependencies completed)
    pub fn get_ready_steps(plan: &Plan) -> Vec<&PlanStep> {
        plan.steps
            .iter()
            .filter(|s| {
                s.status == StepStatus::Pending
                    && s.depends_on.iter().all(|dep_id| {
                        plan.steps
                            .iter()
                            .find(|s| &s.id == dep_id)
                            .map(|s| s.status == StepStatus::Completed)
                            .unwrap_or(true)
                    })
            })
            .collect()
    }

    /// Check if plan is complete
    pub fn is_complete(plan: &Plan) -> bool {
        plan.steps.iter().all(|s| {
            s.status == StepStatus::Completed || s.status == StepStatus::Failed
        })
    }

    /// Get plan summary
    pub fn summarize(plan: &Plan) -> String {
        let total = plan.steps.len();
        let completed = plan.steps.iter().filter(|s| s.status == StepStatus::Completed).count();
        let pending = plan.steps.iter().filter(|s| s.status == StepStatus::Pending).count();
        let failed = plan.steps.iter().filter(|s| s.status == StepStatus::Failed).count();

        format!("Plan: {}/{} steps completed, {} pending, {} failed", completed, total, pending, failed)
    }
}
