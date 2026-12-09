//! OpenSpec-compatible `feedback` refusal (I9 S8).
//!
//! I9-D-03: feedback never performs a network request, opens a browser, spawns
//! a process or stores the message. The refusal names the supported route.

pub fn cli(args: &[String]) -> i32 {
    let mut message: Option<&str> = None;
    let mut body: Option<&str> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--body" => {
                if index + 1 >= args.len() {
                    eprintln!("error: option '--body <text>' argument missing");
                    return 1;
                }
                body = Some(&args[index + 1]);
                index += 1;
            }
            value if value.starts_with("--body=") => {
                body = Some(&value["--body=".len()..]);
            }
            "-h" | "--help" => {
                println!("Usage: pentapro compat openspec feedback [options] <message>");
                println!();
                println!("Submit feedback about OpenSpec");
                println!();
                println!("Options:");
                println!("  --body <text>  Detailed description for the feedback");
                println!("  -h, --help     display help for command");
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("error: unknown option '{other}'");
                return 1;
            }
            other => {
                if message.is_some() {
                    eprintln!("error: too many arguments");
                    return 1;
                }
                message = Some(other);
            }
        }
        index += 1;
    }
    let Some(message) = message else {
        eprintln!("error: missing required argument 'message'");
        return 1;
    };
    let _ = (message, body);
    eprintln!(
        "\u{1b}[31m\u{2716}\u{1b}[39m Error: Feedback submission requires a network request, which this offline engine does not perform."
    );
    eprintln!(
        "Fix: Open an issue at https://github.com/Fission-AI/OpenSpec/issues with your message; no feedback body was sent or stored."
    );
    1
}
