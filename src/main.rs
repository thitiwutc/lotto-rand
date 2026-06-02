use std::{
    collections::HashMap,
    io::{self, IsTerminal},
};

use clap::Parser;
use rand::{Rng, seq::SliceRandom};
use terminal_size::{Width, terminal_size};

const MAXIMUM_LOTTO_NUM_PER_LINE: u8 = 25;

#[derive(Parser, Debug)]
#[command(version, long_about = None)]
struct Args {
    /// Number of lottery to be generated.
    #[arg(default_value_t = 10)]
    num_of_lottos: u8,

    /// Number of lottery digits.
    #[arg(short='d', default_value_t = 6, value_parser = clap::value_parser!(u8).range(1..=19))]
    num_of_digits: u8,
}

fn main() {
    let args = Args::parse();

    let mut rng = rand::rng();
    let mut lotto_nums: Vec<String>;

    // For smaller n_digits, shuffle
    if args.num_of_digits <= 6 {
        let mut all_possible_nums =
            (0..(10_u32.pow(args.num_of_digits.into()))).collect::<Vec<u32>>();

        all_possible_nums.shuffle(&mut rng);

        lotto_nums = all_possible_nums[0..(args.num_of_lottos.into())]
            .to_vec()
            .iter()
            .map(|val| format!("{val:0width$}", width = args.num_of_digits.into()))
            .collect::<Vec<String>>();
    } else {
        // For bigger n_digits use hash map.
        let mut generated: HashMap<u64, bool> = HashMap::new();

        // Max number of random to prevent possible but unlikely perpetual loop.
        let max_rand_times = (f32::from(args.num_of_lottos) * 1.5).round() as i32;
        let mut rand_times = 0;

        while generated.len() < args.num_of_lottos.into() && rand_times < max_rand_times {
            let rand_num = rng.random_range(0..=(10_u64.pow(args.num_of_digits.into())));
            generated.insert(rand_num, true);

            rand_times += 1;
        }

        lotto_nums = generated
            .keys()
            .map(|val| format!("{val:0width$}", width = args.num_of_digits.into()))
            .collect::<Vec<String>>();
    }

    lotto_nums.sort();

    let stdout = io::stdout();
    if stdout.is_terminal()
        && let Some((Width(w), _)) = terminal_size()
    {
        // Calculate number of lotto num per line but not greater than the maximum.
        let items_per_line = ((Into::<f32>::into(w / Into::<u16>::into(args.num_of_digits)) * 0.6)
            .ceil() as usize)
            .min(MAXIMUM_LOTTO_NUM_PER_LINE.into());

        // Create string with capacity of lottery numbers, spaces, and newlines.
        let mut sb = String::with_capacity(
            Into::<usize>::into(args.num_of_lottos as u16 * args.num_of_digits as u16) // Lotto number count.
                + Into::<usize>::into(args.num_of_lottos - 1), // Space count and new line.
        );

        for (i, lotto_num) in lotto_nums.iter().enumerate() {
            if i > 0 {
                // Add newline to before the first lotto num of each line.
                if i % items_per_line == 0 {
                    sb.push('\n');
                } else {
                    // Add space after each lotto num.
                    sb.push(' ');
                }
            }

            sb.push_str(&lotto_num);
        }

        println!("{sb}")
    } else {
        println!("{}", lotto_nums.join("\n"))
    }
}
