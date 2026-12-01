use std::{
    env,
    ffi::OsString,
    io::{self, IsTerminal},
    path::Path,
    process::{self, Command},
};

const STRUCTURE: &str = "GPU:CPU:Memory:Uptime:OS:Kernel:WM:DE";
const WINDOWS_LOGO: &str = include_str!("../windows 11.sh");

fn windows_logo(no_color: bool) -> String {
    if no_color {
        WINDOWS_LOGO.to_owned()
    } else {
        format!("\x1b[34m{WINDOWS_LOGO}\x1b[0m")
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Options {
    logo: Option<String>,
    no_color: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Help,
    Version,
    Run(Options),
}

fn parse_args(args: &[String]) -> Result<Action, ()> {
    if matches!(args.first().map(String::as_str), Some("-h" | "--help")) {
        return Ok(Action::Help);
    }
    if matches!(args.first().map(String::as_str), Some("-V" | "--version")) {
        return Ok(Action::Version);
    }

    let mut no_color = false;
    if args.first().is_some_and(|arg| arg == "logo") {
        let mut parts = Vec::new();
        for arg in &args[1..] {
            match arg.as_str() {
                "--no-color" => no_color = true,
                "-h" | "--help" => return Ok(Action::Help),
                _ if arg.starts_with('-') => return Err(()),
                _ => parts.push(arg.as_str()),
            }
        }
        if parts.is_empty() {
            return Err(());
        }
        return Ok(Action::Run(Options {
            logo: Some(parts.join(" ")),
            no_color,
        }));
    }

    for arg in args {
        match arg.as_str() {
            "--no-color" => no_color = true,
            "-h" | "--help" => return Ok(Action::Help),
            _ => return Err(()),
        }
    }

    Ok(Action::Run(Options {
        logo: None,
        no_color,
    }))
}

fn usage() {
    println!("Usage: 10fetch [--no-color]");
    println!("       10fetch logo <name-or-file> [--no-color]");
    println!("Aliases: 10f, hifetch");
}

fn launch_fastfetch(options: Options) -> i32 {
    let mut args: Vec<OsString> = vec!["--structure".into(), STRUCTURE.into()];
    let no_color = options.no_color
        || env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty())
        || !io::stdout().is_terminal();

    if let Some(logo) = options.logo {
        if logo.eq_ignore_ascii_case("windows 11") {
            args.extend(["--data-raw".into(), windows_logo(no_color).into()]);
        } else if Path::new(&logo).is_file() {
            args.extend(["--file".into(), logo.into()]);
        } else {
            args.extend(["--logo".into(), logo.into()]);
        }
    }

    if no_color {
        args.push("--pipe".into());
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;

        let error = Command::new("fastfetch").args(args).exec();
        if error.kind() == io::ErrorKind::NotFound {
            eprintln!("10fetch: Fastfetch was not found in PATH.");
        } else {
            eprintln!("10fetch: failed to start Fastfetch: {error}");
        }
        1
    }

    #[cfg(not(unix))]
    {
        match Command::new("fastfetch").args(args).status() {
            Ok(status) => status.code().unwrap_or(1),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                eprintln!("10fetch: Fastfetch was not found in PATH.");
                1
            }
            Err(error) => {
                eprintln!("10fetch: failed to start Fastfetch: {error}");
                1
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Action::Help) => usage(),
        Ok(Action::Version) => println!("10fetch {}", env!("CARGO_PKG_VERSION")),
        Ok(Action::Run(options)) => process::exit(launch_fastfetch(options)),
        Err(()) => {
            usage();
            process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_args, Action, Options};

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn joins_unquoted_logo_names_and_honors_no_color() {
        assert_eq!(
            parse_args(&args(&["logo", "windows", "11", "--no-color"])),
            Ok(Action::Run(Options {
                logo: Some("windows 11".to_owned()),
                no_color: true,
            }))
        );
    }

    #[test]
    fn keeps_quoted_logo_names_and_paths() {
        assert_eq!(
            parse_args(&args(&["logo", "custom logo.txt"])),
            Ok(Action::Run(Options {
                logo: Some("custom logo.txt".to_owned()),
                no_color: false,
            }))
        );
    }

    #[test]
    fn rejects_missing_logo_name() {
        assert_eq!(parse_args(&args(&["logo"])), Err(()));
    }

    #[test]
    fn windows_logo_is_blue_only_when_color_is_enabled() {
        assert!(super::windows_logo(false).starts_with("\x1b[34m"));
        assert!(super::windows_logo(false).ends_with("\x1b[0m"));
        assert_eq!(super::windows_logo(true), super::WINDOWS_LOGO);
    }
}
