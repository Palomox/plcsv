use std::ffi::{OsStr, OsString};
use std::path::{ PathBuf};
use clap::{Parser, Subcommand};
use clap::error::ErrorKind;
use crate::error::PlcsvError;
use crate::parser::parse_csv;

#[derive(Parser, Debug)]
#[command(version,about, long_about = None, arg_required_else_help(true))]
pub struct Cli {
    #[command(subcommand)]
    /// Required action to be run.
    subcommand: Action
}
#[derive(Debug, Clone, Subcommand)]
pub enum Action {
    /// Parse a ProjectLibre XML file into a comma-separated CSV
    #[command(arg_required_else_help = true)]
    Parse {
        #[arg(short, long)]
        /// Optional output location path. If not specified, outputs to <INPUT>.csv in the current working dir
        output: Option<PathBuf>,
        /// Path of the ProjectLibre project in XML format to parse.
        #[clap(value_parser=clap::value_parser!(PathBuf))]
        input: PathBuf,
        /// Include this flag if you want the CLI to overwrite an existing output file
        #[arg(short, long)]
        force: bool
    }
}


impl Cli {
    pub async fn exec(&self) -> Result<(), PlcsvError> {
        match &self.subcommand {
            Action::Parse { output, input, force } => {
                // validation
                if input.is_dir() {
                    return Err(PlcsvError::new(ErrorKind::ValueValidation, "You need to provide an input file, not a directory"));
                }

                let output_path = match output {
                    Some(path) => {
                        // Validate provided output or add filename if a directory was provided
                        if path.is_dir() | path.as_os_str().as_encoded_bytes().last().is_some_and(|char| {(*char==b'\\') | (*char== b'/')}) { // Whether it is an existing dir, or the user has specified an output dir (trailing slash is understood to mean this)
                            println!("A directory has been provided as the output path. The output file will have the same name as the input");
                            let mut filename = OsString::from(&input.file_stem().unwrap_or(OsStr::new("output")));
                            filename.push(".csv");
                            let output_path = path.join(filename);
                            output_path
                        } else {
                            // Output file is specified (no trailing slash) but without extension. If the user is outputting something with an extension that is not .csv, the program does not change it
                            if let None = path.extension() {
                                PathBuf::from(path).with_added_extension("csv")
                            } else {
                                PathBuf::from(path)
                            }
                        }
                    },
                    None => {
                        if let None = input.parent() {
                            return Err(PlcsvError::new(ErrorKind::InvalidValue, "You need to provide an input file, not a directory"));
                        }

                        let mut output_path = PathBuf::from(input.parent().unwrap()); // Already checked there is a parent
                        let mut filename = OsString::from(&input.file_stem().unwrap_or(OsStr::new("output")));
                        filename.push(".csv");
                        output_path.push(filename);
                        output_path
                    }
                };
                parse_csv(&input,&output_path, force).await
            }
        }
    }
}