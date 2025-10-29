use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter};
use std::path::Path;

const DATA_FILE: &str = "habits.json";

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Habit {
    id: u32,
    user: String,
    task: String,
    note: String,
    done: bool,
}

#[derive(Parser)]
#[command(author, version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        user: String,
        task: String,
        note: String,
    },
    Edit {
        id: u32,
        user: String,
        task: String,
        note: String,
    },
    Done {
        id: u32,
    },
    List,
}

fn main() {
    let cli = Cli::parse();
    let mut habits = load_habits();

    match cli.command {
        Commands::Add { user, task, note } => {
            let id = next_id(&habits);
            habits.push(Habit {
                id,
                user: user.clone(),
                task: task.clone(),
                note: note.clone(),
                done: false,
            });
            println!("Added habit (ID: {}) for user '{}'", id, user);
        }

        Commands::Edit { id, user, task, note } => {
            if let Some(h) = habits.iter_mut().find(|h| h.id == id) {
                h.user = user.clone();
                h.task = task.clone();
                h.note = note.clone();
                println!("Edited habit ID {}", id);
            } else {
                println!("Habit with ID {} not found", id);
            }
        }

        Commands::Done { id } => {
            if let Some(h) = habits.iter_mut().find(|h| h.id == id) {
                h.done = true;
                println!("Marked habit ID {} as done", id);
            } else {
                println!("Habit with ID {} not found", id);
            }
        }

        Commands::List => {
            if habits.is_empty() {
                println!("No habits found.");
            } else {
                println!("\nHabit List:");
                for h in &habits {
                    println!(
                        "[{}] ID: {} | User: {} | Task: {} | Note: {}",
                        if h.done { "Done" } else { "Pending" },
                        h.id,
                        h.user,
                        h.task,
                        h.note
                    );
                }
            }
        }
    }

    save_habits(&habits);
}

fn load_habits() -> Vec<Habit> {
    if !Path::new(DATA_FILE).exists() {
        return vec![];
    }

    let file = File::open(DATA_FILE).expect("Unable to open data file");
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).unwrap_or_else(|_| vec![])
}

fn save_habits(habits: &[Habit]) {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(DATA_FILE)
        .expect("Unable to open data file");
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, habits).expect("Unable to write data");
}

fn next_id(habits: &[Habit]) -> u32 {
    habits.iter().map(|h| h.id).max().unwrap_or(0) + 1
}
