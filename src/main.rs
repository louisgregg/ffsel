use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::{env, fs};

use clap::Parser;
use lazy_static::lazy_static;
use regex::Regex;
use skim::prelude::{
    Arc, Skim, SkimItem, SkimItemReceiver, SkimItemSender, SkimOptionsBuilder, SkimOutput,
    unbounded,
};

fn get_profiles_ini_path() -> Result<PathBuf, String> {
    let home_path: PathBuf = env::home_dir().ok_or("Could not find home directory")?;
    let possible_locations = [
        home_path.join(".mozilla/firefox/profiles.ini"),
        home_path.join(".config/mozilla/firefox/profiles.ini"),
    ];
    possible_locations
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| "No profiles.ini file found".to_string())
}

fn get_firefox_profiles() -> Result<Vec<String>, String> {
    let firefox_config_path = get_profiles_ini_path()?;
    let contents: String =
        fs::read_to_string(firefox_config_path).expect("Should have been able to read the file");

    lazy_static! {
        static ref RE: Regex = Regex::new(r"(?m)^Name=(?P<profile_name>.*)\r?$").unwrap();
    }
    let mut profile_names: Vec<String> = RE
        .captures_iter(&contents)
        .map(|x| x["profile_name"].to_owned())
        .collect();
    profile_names.sort();
    Ok(profile_names)
}

fn get_user_selection(profile_names: Vec<String>) -> Result<Option<String>, String> {
    let options = SkimOptionsBuilder::default()
        .height("50%")
        .multi(false)
        .prompt("Firefox profile: ")
        .build()
        .map_err(|e| e.to_string())?;

    let (tx, rx): (SkimItemSender, SkimItemReceiver) = unbounded();

    let items: Vec<Arc<dyn SkimItem>> = profile_names
        .into_iter()
        .map(|name| Arc::new(name) as Arc<dyn SkimItem>)
        .collect();

    tx.send(items).map_err(|e| e.to_string())?;
    drop(tx);

    let output: SkimOutput = Skim::run_with(options, Some(rx)).map_err(|e| e.to_string())?;
    if output.is_abort {
        return Ok(None);
    }
    let selected_items = output.selected_items;

    // Ensure the Vector has one and only one element.
    // Shouldn't be strictly necessary bc options created with .multi(false)
    match selected_items.as_slice() {
        [text] => Ok(Some(text.output().into_owned())),
        [] => Err("Vec selected_items should not be empty".to_string()),
        _ => Err("expected exactly one element in Vec selected_items".to_string()),
    }
}

fn run_firefox_with_profile(
    profile_name: &str,
    user_specified_firefox_args: &Vec<String>,
) -> Result<u32, std::io::Error> {
    let firefox_binary: String = "firefox".to_string();
    let mut firefox_args: Vec<&str> = vec!["--new-instance", "-P", profile_name];
    firefox_args.extend(user_specified_firefox_args.iter().map(|x| x.as_str()));
    println!("Executing {} with args {:?}", firefox_binary, firefox_args);
    let child = Command::new(&firefox_binary)
        .args(&firefox_args)
        .stdin(Stdio::null()) // firefox shouldn't take input from stdin
        .stdout(Stdio::null()) // silence output & warnings from firefox
        .stderr(Stdio::null())
        .spawn()?;
    Ok(child.id())
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[arg(trailing_var_arg = true)]
    firefox_args: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let vector_of_profile_names: Vec<String> = match get_firefox_profiles() {
        Ok(profile_names) if !profile_names.is_empty() => profile_names,
        Ok(_) => {
            eprintln!("ffsel: no profiles found in profiles.ini");
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln! {"ffsel: {e}"};
            return ExitCode::FAILURE;
        }
    };
    let selected_profile: String = match get_user_selection(vector_of_profile_names) {
        Ok(Some(profile)) => profile,
        Ok(None) => return ExitCode::from(130),
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::FAILURE;
        }
    };
    match run_firefox_with_profile(&selected_profile, &cli.firefox_args) {
        Ok(pid) => {
            eprintln!("started firefox profile {selected_profile} with PID {pid}");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("ffsel failed to start firefox: {e}");
            return ExitCode::FAILURE;
        }
    };
}
