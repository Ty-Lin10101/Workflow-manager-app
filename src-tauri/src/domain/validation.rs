const WORKFLOW_NAME_MAX_CHARS: usize = 100;
const TASK_TOPIC_MAX_CHARS: usize = 200;
const TASK_DESCRIPTION_MAX_CHARS: usize = 5000;
const EPOCH_MILLIS_MAX: i64 = 253_402_300_799_999;

pub fn validate_workflow_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("Workflow name is required".to_string());
    }
    if name.chars().count() > WORKFLOW_NAME_MAX_CHARS {
        return Err(format!(
            "Workflow name must be at most {WORKFLOW_NAME_MAX_CHARS} characters"
        ));
    }
    Ok(())
}

pub fn validate_task_topic(topic: &str) -> Result<(), String> {
    if topic.trim().is_empty() {
        return Err("Task topic is required".to_string());
    }
    if topic.chars().count() > TASK_TOPIC_MAX_CHARS {
        return Err(format!(
            "Task topic must be at most {TASK_TOPIC_MAX_CHARS} characters"
        ));
    }
    Ok(())
}

pub fn validate_task_description(description: &str) -> Result<(), String> {
    if description.chars().count() > TASK_DESCRIPTION_MAX_CHARS {
        return Err(format!(
            "Task description must be at most {TASK_DESCRIPTION_MAX_CHARS} characters"
        ));
    }
    Ok(())
}

pub fn validate_due_at(due_at: i64) -> Result<(), String> {
    if due_at <= 0 {
        return Err("Due date must be a positive epoch-milliseconds value".to_string());
    }
    if due_at > EPOCH_MILLIS_MAX {
        return Err("Due date is outside the supported epoch-milliseconds range".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal_workflow_name() {
        assert_eq!(validate_workflow_name("Inbox"), Ok(()));
    }

    #[test]
    fn rejects_empty_and_whitespace_workflow_name() {
        assert!(validate_workflow_name("").is_err());
        assert!(validate_workflow_name("   ").is_err());
    }

    #[test]
    fn rejects_overlong_workflow_name() {
        assert_eq!(validate_workflow_name(&"x".repeat(101)), Err("Workflow name must be at most 100 characters".to_string()));
        assert!(validate_workflow_name(&"x".repeat(100)).is_ok());
    }

    #[test]
    fn accepts_normal_task_topic() {
        assert_eq!(validate_task_topic("Write spec"), Ok(()));
    }

    #[test]
    fn rejects_empty_and_whitespace_task_topic() {
        assert!(validate_task_topic("").is_err());
        assert!(validate_task_topic(" \t ").is_err());
    }

    #[test]
    fn rejects_overlong_task_topic() {
        assert!(validate_task_topic(&"y".repeat(201)).is_err());
        assert!(validate_task_topic(&"y".repeat(200)).is_ok());
    }

    #[test]
    fn accepts_empty_and_rejects_overlong_description() {
        assert!(validate_task_description("").is_ok());
        assert!(validate_task_description(&"z".repeat(5000)).is_ok());
        assert!(validate_task_description(&"z".repeat(5001)).is_err());
    }

    #[test]
    fn rejects_insane_due_at_values() {
        assert!(validate_due_at(0).is_err());
        assert!(validate_due_at(-1).is_err());
        assert!(validate_due_at(253_402_300_800_000).is_err());
        assert!(validate_due_at(1_750_000_000_000).is_ok());
        assert!(validate_due_at(253_402_300_799_999).is_ok());
    }
}
