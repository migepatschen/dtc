use clap::{Arg, Command};
use dtc_core::{DoubleTransposition, normalize_plaintext};
use std::error::Error;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

fn build_cli() -> Command {
    Command::new("dtc-cli")
        .about("Double Transposition Cipher CLI using dtc-core")
        .arg(
            Arg::new("mode")
                .short('m')
                .long("mode")
                .help("Mode: encrypt or decrypt")
                .required(true)
                .value_parser(["encrypt", "decrypt"]),
        )
        .arg(
            Arg::new("key1")
                .short('k')
                .long("key1")
                .help("First keyword (columns)")
                .required(true)
                .num_args(1),
        )
        .arg(
            Arg::new("key2")
                .short('K')
                .long("key2")
                .help("Second keyword (rows)")
                .required(true)
                .num_args(1),
        )
        .arg(
            Arg::new("text")
                .short('t')
                .long("text")
                .help("Text to encrypt/decrypt. If omitted, read from stdin")
                .required(false)
                .num_args(1),
        )
        .arg(
            Arg::new("input-file")
                .short('i')
                .long("input-file")
                .help("Path to input text file (when set, output will be written to a file)")
                .required(false)
                .num_args(1),
        )
        .arg(
            Arg::new("output-file")
                .short('o')
                .long("output-file")
                .help("Path to write output when using --input-file. If omitted a default <input-stem>_output.txt will be used")
                .required(false)
                .num_args(1),
        )
}

fn read_input_text(
    opt_text: Option<&String>,
    opt_input_file: Option<&String>,
) -> io::Result<(String, Option<String>)> {
    if let Some(f) = opt_input_file {
        // Read from file and return the file path as indicator
        let contents = fs::read_to_string(f)?;
        Ok((contents, Some(f.clone())))
    } else if let Some(s) = opt_text {
        Ok((s.clone(), None))
    } else {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        Ok((buf, None))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let matches = build_cli().get_matches();

    let mode = matches.get_one::<String>("mode");
    let key1 = matches.get_one::<String>("key1");
    let key2 = matches.get_one::<String>("key2");
    let text_arg = matches.get_one::<String>("text");
    let input_file_arg = matches.get_one::<String>("input-file");
    let output_file_arg = matches.get_one::<String>("output-file");

    // clap will enforce required keys; unwrap is safe here
    let mode = mode.unwrap().as_str();
    let key1 = key1.unwrap().clone();
    let key2 = key2.unwrap().clone();

    let (text, used_input_file) = read_input_text(text_arg, input_file_arg)?;
    let text = text.trim_end_matches('\n').to_string();

    // Normalization is mandatory for encrypt
    let input_text = if mode == "encrypt" {
        normalize_plaintext(&text)
    } else {
        text.clone()
    };

    let dt = DoubleTransposition::new();

    // Helper to compute default output path when input file was used
    let compute_default_output = |input_path: &str| {
        let p = Path::new(input_path);
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("output");
        let default_name = format!("{}_output.txt", stem);
        if let Some(parent) = p.parent() {
            parent.join(default_name)
        } else {
            std::path::PathBuf::from(default_name)
        }
    };

    match mode {
        "encrypt" => match dt.encrypt(&input_text, &key1, &key2) {
            Ok(ct) => {
                if let Some(infile) = used_input_file {
                    let out_path = if let Some(of) = output_file_arg {
                        std::path::PathBuf::from(of.clone())
                    } else {
                        compute_default_output(&infile)
                    };
                    fs::write(out_path, ct.as_bytes())?;
                } else {
                    // canonical cipher-only output to stdout
                    println!("{}", ct);
                }
            }
            Err(e) => {
                eprintln!("encrypt error: {:?}", e);
                return Err(Box::<dyn Error>::from(format!("encrypt failed: {:?}", e)));
            }
        },
        "decrypt" => match dt.decrypt(&input_text, &key1, &key2) {
            Ok(pt) => {
                if let Some(infile) = used_input_file {
                    let out_path = if let Some(of) = output_file_arg {
                        std::path::PathBuf::from(of.clone())
                    } else {
                        compute_default_output(&infile)
                    };
                    fs::write(out_path, pt.as_bytes())?;
                } else {
                    // canonical plaintext-only output to stdout
                    println!("{}", pt);
                }
            }
            Err(e) => {
                eprintln!("decrypt error: {:?}", e);
                return Err(Box::<dyn Error>::from(format!("decrypt failed: {:?}", e)));
            }
        },
        _ => unreachable!(),
    }

    Ok(())
}
