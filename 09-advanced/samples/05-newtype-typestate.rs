// 05 - Newtype + typestate: validasi dan state di level tipe
use std::marker::PhantomData;

struct TaskId(u64);

impl TaskId {
    fn new(value: u64) -> Self {
        TaskId(value)
    }
}

struct Title(String);

impl Title {
    fn new(value: &str) -> Result<Self, String> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err("judul tidak boleh kosong".to_string());
        }
        if trimmed.len() > 100 {
            return Err("judul terlalu panjang".to_string());
        }
        Ok(Title(trimmed.to_string()))
    }
}

struct New;
struct Valid;

struct Task<S> {
    id: TaskId,
    title: Title,
    done: bool,
    _state: PhantomData<S>,
}

impl Task<New> {
    fn new(id: u64, title: &str) -> Result<Self, String> {
        Ok(Task {
            id: TaskId::new(id),
            title: Title::new(title)?,
            done: false,
            _state: PhantomData,
        })
    }

    fn validate(self) -> Result<Task<Valid>, String> {
        // Validasi tambahan bisa ditambahkan di sini sebelum pindah state
        Ok(Task {
            id: self.id,
            title: self.title,
            done: false,
            _state: PhantomData,
        })
    }
}

impl Task<Valid> {
    fn complete(mut self) -> Self {
        self.done = true;
        self
    }

    fn show(&self) -> String {
        let mark = if self.done { "x" } else { " " };
        format!("[{}] {} {}", mark, self.id.0, self.title.0)
    }
}

fn main() {
    let task = match Task::new(1, " belajar rust ").and_then(|t| t.validate()) {
        Ok(task) => task,
        Err(error) => {
            println!("error: {error}");
            return;
        }
    };
    println!("{}", task.show());

    let done = task.complete();
    println!("{}", done.show());

    match Task::new(2, "   ").and_then(|t| t.validate()) {
        Ok(task) => println!("{}", task.show()),
        Err(error) => println!("error: {error}"),
    }
}
