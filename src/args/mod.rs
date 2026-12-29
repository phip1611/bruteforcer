use clap::{Parser, ValueEnum};
use libbruteforce::symbols::{
    ALL_OTHER_SPECIAL_CHARS, COMMON_SPECIAL_CHARS, LC_UMLAUTS, UC_UMLAUTS,
};

/// Supported hashing algorithms applied to each candidate during brute-forcing.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum HashingAlgo {
    /// Plain text comparison without hashing.
    #[default]
    Identity,
    /// MD5 hashing algorithm.
    Md5,
    /// SHA-1 hashing algorithm.
    Sha1,
    /// SHA-256 hashing algorithm.
    Sha256,
}

fn build_after_help() -> String {
    format!(
        "Umlauts lower case:\n{LC_UMLAUTS:?}\n\
         Umlauts upper case:\n{UC_UMLAUTS:?}\n\
         Common special chars:\n{COMMON_SPECIAL_CHARS:?}\n\
         All other special chars:\n{ALL_OTHER_SPECIAL_CHARS:?}"
    )
}

/// Struct that represents every possible value/flag you can pass to the program.
#[derive(Debug, Parser)]
#[command(
    version,
    about = "A CLI program written in Rust to brute force hashes using libbruteforce",
    after_help = build_after_help()
)]
pub struct CliArgs {
    /// Target hash or plain text string to crack.
    #[arg(value_name = "INPUT_TO_CRACK")]
    pub input_to_crack: String,

    /// Hashing algorithm applied to every candidate before comparing to the target.
    #[arg(
        value_enum,
        ignore_case = true,
        default_value_t = HashingAlgo::Identity,
        value_name = "HASHING_ALGO"
    )]
    pub hashing_algo: HashingAlgo,

    /// Maximum length of the password.
    #[arg(default_value_t = 8, value_name = "MAX_LEN")]
    pub max_len: u32,

    /// Minimum length of the password.
    #[arg(default_value_t = 0, value_name = "MIN_LEN")]
    pub min_len: u32,

    /// Custom alphabet with all characters to use (if set, other character flags are ignored).
    #[arg(
        short = 'A',
        long = "alphabet",
        value_name = "CHARACTERS",
        allow_hyphen_values = true,
        value_parser = clap::builder::NonEmptyStringValueParser::new()
    )]
    pub custom_alphabet: Option<String>,

    /// Use lower case letters (a-z).
    #[arg(short = 'l', long = "lowercase-letters")]
    pub flag_lowercase_letters: bool,

    /// Use capital letters (A-Z).
    #[arg(short = 'L', long = "uppercase-letters")]
    pub flag_uppercase_letters: bool,

    /// Use lower case umlauts (ä-ü).
    #[arg(short = 'u', long = "lowercase-umlauts")]
    pub flag_lowercase_umlauts: bool,

    /// Use capital umlauts (Ä-Ü).
    #[arg(short = 'U', long = "uppercase-umlauts")]
    pub flag_uppercase_umlauts: bool,

    /// Use digits (0-9).
    #[arg(short = 'd', long = "digits")]
    pub flag_digits: bool,

    /// Use common special chars on QWERTZ keyboards.
    #[arg(short = 's', long = "common-special-chars")]
    pub flag_common_special_chars: bool,

    /// Use all special chars on QWERTZ keyboards.
    #[arg(short = 'S', long = "all-special-chars")]
    pub flag_all_special_chars: bool,

    /// Fair mode (use n-1 threads).
    #[arg(short = 'f', long = "fair-mode")]
    pub flag_fair_mode: bool,
}
