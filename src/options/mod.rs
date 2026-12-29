use crate::args::{CliArgs, HashingAlgo};
use libbruteforce::symbols;

#[derive(Debug)]
pub struct ProgramOptions {
    pub value_to_crack: String,
    pub min_len: u32,
    pub max_len: u32,
    pub alphabet: Box<[char]>,
    pub hashing_algo: HashingAlgo,
    pub fair_mode: bool,
}

impl From<&CliArgs> for ProgramOptions {
    fn from(args: &CliArgs) -> Self {
        Self {
            value_to_crack: args.input_to_crack.clone(),
            min_len: args.min_len,
            max_len: args.max_len,
            alphabet: Self::build_alphabet(args),
            hashing_algo: args.hashing_algo,
            fair_mode: args.flag_fair_mode,
        }
    }
}

impl ProgramOptions {
    fn build_alphabet(args: &CliArgs) -> Box<[char]> {
        if let Some(ca) = &args.custom_alphabet {
            ca.chars().collect::<Vec<_>>().into_boxed_slice()
        } else {
            let mut builder = symbols::Builder::new();
            if args.flag_lowercase_letters {
                builder = builder.with_lc_letters();
            }
            if args.flag_uppercase_letters {
                builder = builder.with_uc_letters();
            }
            if args.flag_digits {
                builder = builder.with_digits();
            }
            if args.flag_lowercase_umlauts {
                builder = builder.with_lc_umlauts();
            }
            if args.flag_uppercase_umlauts {
                builder = builder.with_uc_umlauts();
            }
            if args.flag_common_special_chars {
                builder = builder.with_common_special_chars();
            }
            if args.flag_all_special_chars {
                builder = builder.with_all_special_chars();
            }

            // No options are set is equal to all are set
            if builder.is_empty() {
                builder = builder.full();
            }

            builder.build()
        }
    }
}
