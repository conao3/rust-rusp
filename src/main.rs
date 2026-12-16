use std::io::{self, Write};

use anyhow::Context;
use rusp::types;
use rusp::{core, reader::Reader};

fn repl() -> anyhow::Result<()> {
    let mut rl = rustyline::DefaultEditor::new()?;
    let xdg_dirs = xdg::BaseDirectories::with_prefix("rusp");
    let history_file = xdg_dirs
        .place_config_file("history.txt")
        .context("Failed to get history file path")?;
    let history_file_path = history_file.as_path();
    _ = rl.load_history(history_file_path);

    let mut env = core::default_env();

    loop {
        let line = rl.readline("rusp> ");
        match line {
            Ok(line) => {
                rl.add_history_entry(line.as_str())?;
                let res = core::rep(&line, &mut env);

                match res {
                    Ok(res) => println!("{}", res),
                    Err(e) => {
                        if let Some(types::RuspErr::ReplEmptyError) = e.downcast_ref() {
                            continue;
                        }
                        eprintln!("{:#?}", e);
                    }
                }
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("CTRL-C");
                break;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("CTRL-D");
                break;
            }
            Err(err) => {
                println!("Error: {:?}", err);
                break;
            }
        };
    }
    rl.save_history(history_file_path).with_context(|| {
        format!(
            "Failed to save history file: {}",
            history_file_path.display()
        )
    })?;
    Ok(())
}

fn eval_sources(sources: &[String], mut output: impl Write) -> anyhow::Result<()> {
    let mut env = core::default_env();
    for (index, source) in sources.iter().enumerate() {
        let mut reader = Reader::new(source);
        let mut form_number = 1;
        loop {
            let label = || format!("--eval argument {}, form {form_number}", index + 1);
            let Some(form) = reader.read_next().with_context(label)? else {
                break;
            };
            let value = core::eval(&form, &mut env).with_context(label)?;
            writeln!(output, "{value}")?;
            form_number += 1;
        }
    }
    Ok(())
}

fn print_usage(program: &str, opts: getopts::Options) {
    let brief = format!("Usage: {} [options]", program);
    print!("{}", opts.usage(&brief));
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let program = args[0].clone();

    let mut opts = getopts::Options::new();
    opts.optflag("h", "help", "print this help menu");
    opts.optflag("v", "verbose", "print extra information");
    opts.optmulti(
        "e",
        "eval",
        "evaluate forms without starting the REPL",
        "FORM",
    );
    let matches = opts.parse(&args[1..])?;

    if matches.opt_present("h") {
        print_usage(&program, opts);
        return Ok(());
    }

    anyhow::ensure!(
        matches.free.is_empty(),
        "Unexpected positional argument: {} (use --eval for Lisp input)",
        matches.free.first().map_or("", String::as_str)
    );

    let sources = matches.opt_strs("e");
    if sources.is_empty() {
        repl()
    } else {
        eval_sources(&sources, io::stdout().lock())
    }
}
