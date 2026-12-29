extern crate chrono;
use std::collections::HashMap;

use chrono::{Local, NaiveDate};
use ratatui::widgets::ListState;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Default)]
pub struct Tasks {
    pub tasks: Vec<Task>,
    pub filter: Filter,
    pub state: ListState,
    pub tasks_with_children: HashMap<String, u16>,
    pub display_tasks: Vec<usize>,
}

#[derive(Debug)]
pub enum SortCriterion {
    Priority,
    Date,
}

impl Tasks {
    pub fn new(items: Vec<Task>) -> Tasks {
        Tasks {
            tasks: items,
            filter: Filter::Today,
            state: ListState::default(),
            tasks_with_children: HashMap::new(),
            display_tasks: Vec::new(),
        }
    }

    pub fn find_tasks_with_children(&mut self) {
        for task in &self.tasks {
            if let Some(parent_id) = &task.parent_id {
                *self
                    .tasks_with_children
                    .entry(parent_id.clone())
                    .or_insert(0) += 1;
            }
        }
    }

    pub fn sort_tasks(&mut self, criterion: SortCriterion) {
        match criterion {
            SortCriterion::Priority => {
                self.display_tasks.sort_by(|a, b| {
                    let task_a = &self.tasks[*a];
                    let task_b = &self.tasks[*b];
                    task_b.priority.cmp(&task_a.priority)
                });
            }
            SortCriterion::Date => {
                self.display_tasks.sort_by(|a, b| {
                    let task_a = &self.tasks[*a];
                    let task_b = &self.tasks[*b];
                    match (&task_a.due, &task_b.due) {
                        (Some(due_a), Some(due_b)) => due_a.date.cmp(&due_b.date),
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => std::cmp::Ordering::Equal,
                    }
                });
            }
        }
    }

    pub fn filter_task_list(&mut self) {
        self.state = ListState::default();
        self.display_tasks = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            if let Some(_) = task.parent_id {
                continue;
            }
            match &self.filter {
                Filter::All => {
                    self.display_tasks.push(index);
                }
                Filter::Today => {
                    let today = Local::now().date_naive();
                    if let Some(due) = &task.due {
                        if due.date == today {
                            self.display_tasks.push(index);
                        }
                    }
                }
                Filter::ProjectId(project_id) => {
                    if task.project_id == *project_id {
                        self.display_tasks.push(index);
                    }
                }
                Filter::Overdue => {
                    let today = Local::now().date_naive();
                    if let Some(due) = &task.due {
                        if due.date < today {
                            self.display_tasks.push(index);
                        }
                    }
                }
            }
        }
    }

    pub fn next(&mut self) {
        if self.display_tasks.len() == 0 {
            self.state.select(None);
            return;
        }
        let i = match self.state.selected() {
            Some(i) => {
                if i >= self.display_tasks.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn previous(&mut self) {
        if self.display_tasks.len() == 0 {
            self.state.select(None);
            return;
        }
        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 {
                    self.display_tasks.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn unselect(&mut self) {
        let offset = self.state.offset();
        self.state.select(None);
        *self.state.offset_mut() = offset;
    }
}

#[derive(Debug, Default)]
pub enum Filter {
    #[default]
    All,
    Today,
    Overdue,
    ProjectId(String),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub project_id: String,
    pub section_id: Option<String>,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub is_completed: bool,
    #[serde(default)]
    pub labels: Vec<String>,
    pub parent_id: Option<String>,
    #[serde(default)]
    pub order: i32,
    #[serde(default)]
    pub priority: u8,
    pub due: Option<Due>,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub comment_count: u16,
    #[serde(skip_serializing, default)]
    pub created_at: String,
    #[serde(skip_serializing, default)]
    pub creator_id: String,
    pub assignee_id: Option<String>,
    pub assigner_id: Option<String>,
    pub duration: Option<Duration>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Due {
    pub string: String,
    #[serde(with = "date_format")]
    pub date: NaiveDate,
    pub is_recurring: bool,
    pub datetime: Option<String>,
    pub timezone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Duration {
    amount: u32,
    unit: String,
}

pub mod date_format {
    use super::*;

    pub fn serialize<S>(date: &NaiveDate, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let s = format!("{}", date.format("%Y-%m-%d"));
        serializer.serialize_str(&s)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<NaiveDate, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        if let Ok(date) = NaiveDate::parse_from_str(&s, "%Y-%m-%d") {
            return Ok(date);
        }
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&s) {
            return Ok(dt.date_naive());
        }
        if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(&s, "%Y-%m-%dT%H:%M:%S%.f") {
            return Ok(dt.date());
        }
        Err(serde::de::Error::custom(format!(
            "invalid Todoist due date: {s}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_due_with_plain_date() {
        let json = r#"{
            "string": "Mar 15",
            "date": "2024-03-15",
            "is_recurring": false,
            "datetime": null,
            "timezone": null
        }"#;
        let due: Due = serde_json::from_str(json).expect("plain date should deserialize");
        assert_eq!(due.date, NaiveDate::from_ymd_opt(2024, 3, 15).unwrap());
    }

    #[test]
    fn deserialize_due_with_rfc3339_utc_datetime() {
        let json = r#"{
            "string": "Mar 15 12:00",
            "date": "2024-03-15T12:00:00Z",
            "is_recurring": false,
            "datetime": "2024-03-15T12:00:00Z",
            "timezone": "UTC"
        }"#;
        let due: Due = serde_json::from_str(json).expect("RFC3339 UTC datetime should deserialize");
        assert_eq!(due.date, NaiveDate::from_ymd_opt(2024, 3, 15).unwrap());
    }

    #[test]
    fn deserialize_due_with_naive_datetime() {
        let json = r#"{
            "string": "Mar 15 12:00",
            "date": "2024-03-15T12:00:00",
            "is_recurring": false,
            "datetime": "2024-03-15T12:00:00",
            "timezone": null
        }"#;
        let due: Due = serde_json::from_str(json).expect("naive datetime should deserialize");
        assert_eq!(due.date, NaiveDate::from_ymd_opt(2024, 3, 15).unwrap());
    }

    #[test]
    fn deserialize_due_with_fractional_utc_datetime() {
        let json = r#"{
            "string": "Mar 15 12:00",
            "date": "2024-03-15T12:00:00.000000Z",
            "is_recurring": false,
            "datetime": "2024-03-15T12:00:00.000000Z",
            "timezone": "UTC"
        }"#;
        let due: Due = serde_json::from_str(json).expect("fractional RFC3339 UTC datetime should deserialize");
        assert_eq!(due.date, NaiveDate::from_ymd_opt(2024, 3, 15).unwrap());
    }

    #[test]
    fn deserialize_due_rejects_invalid_date() {
        let json = r#"{
            "string": "invalid",
            "date": "not-a-date",
            "is_recurring": false,
            "datetime": null,
            "timezone": null
        }"#;
        let res: Result<Due, _> = serde_json::from_str(json);
        assert!(res.is_err());
    }

    #[test]
    fn deserialize_due_with_offset_datetime() {
        let json = r#"{
            "string": "Mar 15 12:00",
            "date": "2024-03-15T12:00:00+02:00",
            "is_recurring": false,
            "datetime": "2024-03-15T12:00:00+02:00",
            "timezone": "Europe/Berlin"
        }"#;
        let due: Due = serde_json::from_str(json).expect("offset datetime should deserialize");
        assert_eq!(due.date, NaiveDate::from_ymd_opt(2024, 3, 15).unwrap());
    }
}
