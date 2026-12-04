mod todo;
mod storage;

use clap::{Parser, Subcommand};
use crate::todo::{Priority, Todo, TodoStore};

#[derive(Parser)]
#[command(name = "todo", about = "A simple To-Do CLI")]
struct Cli {
    #[command(subcommand)]
    subcommand: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Tambah tugas baru
    Add {
        /// Judul tugas
        title: String,
        /// Priority: high, medium, atau low
        #[arg(short, long, default_value = "medium")]
        priority: String,
    },
    /// Daftar tugas
    List {
        /// Filter: all, open, done
        #[arg(short, long, default_value = "all")]
        status: String,
    },
    /// Tandai selesai
    Done {
        /// ID tugas
        id: String,
    },
    /// Hapus tugas
    Delete {
        /// ID tugas
        id: String,
    },
}

fn main() {
    let cli = Cli::parse();
    let path = "todos.json";
    let mut store = TodoStore::load(path).unwrap_or_default();

    match cli.subcommand {
        Commands::Add { title, priority } => {
            let p = match priority.as_str() {
                "high" => Priority::High,
                "low" => Priority::Low,
                _ => Priority::Medium,
            };
            let todo = Todo::new(title, p);
            store.add(todo.clone());
            store.save(path).unwrap();
            println!("tambah: {:?} [{}]", todo.id, priority);
        }
        Commands::List { status } => {
            let items = store.filter(&status);
            if items.is_empty() {
                println!("tidak ada tugas {status}");
            } else {
                for t in items {
                    println!(
                        "[{}] {} [{}]",
                        if t.done { "x" } else { " " },
                        t.title,
                        t.priority
                    );
                }
            }
        }
        Commands::Done { id } => match store.find_mut(&id) {
            Some(t) => {
                t.toggle();
                store.save(path).unwrap();
                println!("selesai: {}", id);
            }
            None => println!("tidak ditemukan: {}", id),
        },
        Commands::Delete { id } => {
            if store.delete(&id).is_some() {
                store.save(path).unwrap();
                println!("hapus: {}", id);
            } else {
                println!("tidak ditemukan: {}", id);
            }
        }
    }
}
