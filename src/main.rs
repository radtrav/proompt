use clap::{ArgAction, Parser};
use dialoguer::{Input, Confirm, Select};
use arboard::Clipboard;
use owo_colors::OwoColorize;

/// PromptGen: Generate structured AI prompts
#[derive(Parser, Debug)]
#[command(name = "promptgen")]
#[command(about = "Generate structured AI prompts interactively or via flags.")]
struct Args {
    #[arg(short = 'r', long)]
    role: Option<String>,

    #[arg(short = 't', long)]
    task: Option<String>,

    #[arg(short = 'c', long)]
    constraints: Option<String>,

    #[arg(short = 'i', long)]
    inputs: Option<String>,

    #[arg(short = 'o', long)]
    output: Option<String>,

    #[arg(short = 'C', long, action = ArgAction::SetTrue)]
    copy: bool,

    #[arg(long, action = ArgAction::SetTrue)]
    interactive: bool,
}

fn prompt(label: &str, emoji: &str) -> String {
    Input::<String>::new()
        .with_prompt(format!("{} {}", emoji, label.bold()))
        .interact_text()
        .unwrap()
}

fn prompt_task_with_verbs(label: &str, verbs: &[&str]) -> String {
    let mut options: Vec<String> = verbs.iter().map(|v| format!("{} …", v)) .collect();
    options.push("Other…".to_string());

    let selection = Select::new()
        .with_prompt(format!("⚡ {}", label.bold().cyan()))
        .items(&options)
        .default(0)
        .interact()
        .unwrap();

    if selection == options.len() - 1 {
        prompt(label, "⚡")
    } else {
        let verb = verbs[selection];
        let rest = prompt(&format!("Enter rest of task for '{}'", verb), "✏️");
        format!("{} {}", verb, rest)
    }
}

fn validate_prompt(role: &str, task: &str, constraints: &str, inputs: &str, output: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if role.trim().is_empty() { errors.push("ROLE cannot be empty".into()); }
    if task.trim().is_empty() { errors.push("TASK cannot be empty".into()); }
    if constraints.trim().is_empty() { errors.push("CONSTRAINTS cannot be empty".into()); }
    if inputs.trim().is_empty() { errors.push("INPUTS cannot be empty".into()); }
    if output.trim().is_empty() { errors.push("OUTPUT cannot be empty".into()); }
    errors
}

fn main() {
    let args = Args::parse();

    let task_verbs = ["Implement", "Refactor", "Optimize", "Test", "Document"];

    let role = args.role.unwrap_or_else(|| prompt("ROLE", "👤"));
    let constraints = args.constraints.unwrap_or_else(|| prompt("CONSTRAINTS", "📏"));
    let inputs = args.inputs.unwrap_or_else(|| prompt("INPUTS", "📥"));
    let output = args.output.unwrap_or_else(|| prompt("OUTPUT", "📤"));

    let task = args.task.unwrap_or_else(|| {
        if args.interactive {
            prompt_task_with_verbs("TASK", &task_verbs)
        } else {
            prompt("TASK", "⚡")
        }
    });

    let errors = validate_prompt(&role, &task, &constraints, &inputs, &output);
    if !errors.is_empty() {
        eprintln!("{}", "❌ Validation errors:".red().bold());
        for error in errors {
            eprintln!("  {} {}", "⚠️".yellow(), error.yellow());
        }
        std::process::exit(1);
    }

    let full_prompt = format!(
        "{} {}\n{} {}\n{} {}\n{} {}\n{} {}",
        "👤".blue(), role,
        "⚡".blue(), task,
        "📏".blue(), constraints,
        "📥".blue(), inputs,
        "📤".blue(), output
    );

    // Preview
    if Confirm::new()
        .with_prompt("Preview prompt before proceeding?".cyan().bold().to_string())
        .default(true)
        .interact()
        .unwrap()
    {
        println!("\n{}", "=== Prompt Preview ===".green().bold());
        println!("{}", full_prompt);
        println!("{}", "======================".green().bold());

        if !Confirm::new()
            .with_prompt("Copy to clipboard?".cyan().to_string())
            .default(true)
            .interact()
            .unwrap()
        {
            println!("{}", "Prompt not copied — use --copy next time.".yellow());
            return;
        }
    }

    if args.copy {
        let mut clipboard = Clipboard::new().expect("Clipboard unavailable");
        clipboard.set_text(full_prompt.clone()).expect("Failed to copy.");
        println!("{}", "✔ Prompt copied to clipboard".green().bold());
    }
}
