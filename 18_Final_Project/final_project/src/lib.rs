use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

#[derive(Debug)]
pub enum TaskError {
    Io(io::Error),
    Format(String),
    NotFound(u32),
    EmptyTitle,
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::Io(e) => write!(f, "io error: {e}"),
            TaskError::Format(msg) => write!(f, "format error: {msg}"),
            TaskError::NotFound(id) => write!(f, "task id={id} tidak ditemukan"),
            TaskError::EmptyTitle => write!(f, "judul tidak boleh kosong"),
        }
    }
}

impl std::error::Error for TaskError {}

impl From<io::Error> for TaskError {
    fn from(e: io::Error) -> Self {
        TaskError::Io(e)
    }
}

#[derive(Debug)]
pub struct TaskStore {
    tasks: Vec<Task>,
    next_id: u32,
    path: Option<PathBuf>,
}

impl Default for TaskStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskStore {
    pub fn new() -> Self {
        Self { tasks: Vec::new(), next_id: 1, path: None }
    }

    /// Load dari file; kalau file belum ada, mulai kosong.
    pub fn load(path: impl Into<PathBuf>) -> Result<Self, TaskError> {
        let path = path.into();
        let mut store = Self { tasks: Vec::new(), next_id: 1, path: Some(path.clone()) };
        match fs::read_to_string(&path) {
            Ok(content) => store.parse(&content)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(TaskError::Io(e)),
        }
        Ok(store)
    }

    fn parse(&mut self, content: &str) -> Result<(), TaskError> {
        let mut tasks = Vec::new();
        for (line_no, line) in content.lines().enumerate() {
            if line.trim().is_empty() { continue; }
            let mut parts = line.splitn(3, '\t');
            let id_str = parts.next().unwrap();
            let done_str = parts.next().ok_or_else(|| TaskError::Format(format!("baris {}: kolom done kurang", line_no + 1)))?;
            let title = parts.next().ok_or_else(|| TaskError::Format(format!("baris {}: judul kurang", line_no + 1)))?;
            let id = id_str.parse::<u32>().map_err(|_| TaskError::Format(format!("baris {}: id tidak valid", line_no + 1)))?;
            let done = match done_str {
                "true" => true,
                "false" => false,
                _ => return Err(TaskError::Format(format!("baris {}: done tidak valid", line_no + 1))),
            };
            if title.is_empty() { return Err(TaskError::Format(format!("baris {}: judul kosong", line_no + 1))); }
            tasks.push(Task { id, title: title.to_string(), done });
        }
        self.next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.tasks = tasks;
        Ok(())
    }

    pub fn save(&self) -> Result<(), TaskError> {
        let Some(path) = &self.path else { return Ok(()); };
        let mut out = String::new();
        for t in &self.tasks {
            out.push_str(&t.id.to_string());
            out.push('\t');
            out.push_str(if t.done { "true" } else { "false" });
            out.push('\t');
            out.push_str(&t.title);
            out.push('\n');
        }
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() { fs::create_dir_all(parent)?; }
        }
        fs::write(path, out)?;
        Ok(())
    }

    pub fn add(&mut self, title: &str) -> Result<u32, TaskError> {
        let title = title.trim();
        if title.is_empty() { return Err(TaskError::EmptyTitle); }
        if title.contains('\n') || title.contains('\t') {
            return Err(TaskError::Format("judul tidak boleh berisi newline atau tab".to_string()));
        }
        let id = self.next_id;
        self.tasks.push(Task { id, title: title.to_string(), done: false });
        self.next_id += 1;
        Ok(id)
    }

    pub fn complete(&mut self, id: u32) -> Result<(), TaskError> {
        let task = self.tasks.iter_mut().find(|t| t.id == id).ok_or(TaskError::NotFound(id))?;
        task.done = true;
        Ok(())
    }

    pub fn remove(&mut self, id: u32) -> Result<(), TaskError> {
        let len_before = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        if self.tasks.len() == len_before { return Err(TaskError::NotFound(id)); }
        Ok(())
    }

    pub fn clear_done(&mut self) -> usize {
        let len_before = self.tasks.len();
        self.tasks.retain(|t| !t.done);
        len_before - self.tasks.len()
    }

    pub fn list(&self) -> &[Task] { &self.tasks }

    pub fn stats(&self) -> (usize, usize) {
        let done = self.tasks.iter().filter(|t| t.done).count();
        (done, self.tasks.len())
    }
}
