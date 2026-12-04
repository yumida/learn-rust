use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Priority { High, Medium, Low }

impl std::fmt::Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::High => write!(f, "high"),
            Self::Medium => write!(f, "medium"),
            Self::Low => write!(f, "low"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub priority: Priority,
    pub created_at: String,
}

impl Todo {
    pub fn new(title: String, priority: Priority) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            done: false,
            priority,
            created_at: Utc::now().to_rfc3339(),
        }
    }

    pub fn toggle(&mut self) { self.done = !self.done; }
}

#[derive(Default)]
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct TodoStore { pub todos: HashMap<String, Todo> }

impl TodoStore {
    pub fn add(&mut self, todo: Todo) { self.todos.insert(todo.id.clone(), todo); }
    pub fn find_mut(&mut self, id: &str) -> Option<&mut Todo> { self.todos.get_mut(id) }
    pub fn delete(&mut self, id: &str) -> Option<Todo> { self.todos.remove(id) }
    pub fn filter(&self, status: &str) -> Vec<&Todo> {
        self.todos.values().filter(|t| match status {
            "done" => t.done,
            "open" => !t.done,
            _ => true,
        }).collect()
    }
    pub fn load(path: &str) -> Result<Self, String> {
        let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).map_err(|e| e.to_string())
    }
    pub fn save(&self, path: &str) -> Result<(), String> {
        let data = serde_json::to_string_pretty(&self).map_err(|e| e.to_string())?;
        std::fs::write(path, data).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_new_todo() {
        let t = Todo::new("test".into(), Priority::Medium);
        assert_eq!(t.title, "test");
        assert!(!t.done);
        assert!(!t.id.is_empty());
    }
    #[test]
    fn test_toggle() {
        let mut t = Todo::new("t".into(), Priority::High);
        t.toggle();
        assert!(t.done);
        t.toggle();
        assert!(!t.done);
    }
}
