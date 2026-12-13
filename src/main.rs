use std::env;
use std::fs;
use std::process;

#[derive(Debug, PartialEq, Eq)]
struct LongestLine {
    number: usize,
    length: usize,
    content: String,
}

fn longest_line(input: &str) -> Option<LongestLine> {
    input
        .lines()
        .enumerate()
        .map(|(index, content)| LongestLine {
            number: index + 1,
            length: content.chars().count(),
            content: content.to_owned(),
        })
        .reduce(|current, candidate| {
            if candidate.length > current.length {
                candidate
            } else {
                current
            }
        })
}

fn format_result(result: Option<&LongestLine>) -> String {
    match result {
        Some(line) => format!("{} {} {}", line.number, line.length, line.content),
        None => "longestline-rs: none".to_owned(),
    }
}

fn main() {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 2 {
        eprintln!("usage: longestline-rs <file>");
        process::exit(2);
    }

    let input = match fs::read_to_string(&args[1]) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("longestline-rs: could not read file: {error}");
            process::exit(1);
        }
    };

    println!("{}", format_result(longest_line(&input).as_ref()));
}

#[cfg(test)]
mod tests {
    use super::{format_result, longest_line, LongestLine};

    #[test]
    fn finds_basic_longest_line() {
        assert_eq!(
            longest_line("short\nlongest line\nmid"),
            Some(LongestLine {
                number: 2,
                length: 12,
                content: "longest line".to_owned(),
            })
        );
    }

    #[test]
    fn first_line_wins_a_tie() {
        assert_eq!(
            longest_line("same\nxxxx\nsame"),
            Some(LongestLine {
                number: 1,
                length: 4,
                content: "same".to_owned(),
            })
        );
    }

    #[test]
    fn handles_a_single_line() {
        assert_eq!(
            longest_line("single"),
            Some(LongestLine {
                number: 1,
                length: 6,
                content: "single".to_owned(),
            })
        );
    }

    #[test]
    fn blank_lines_count_as_zero_length_lines() {
        assert_eq!(
            longest_line("\nwide\n\n"),
            Some(LongestLine {
                number: 2,
                length: 4,
                content: "wide".to_owned(),
            })
        );
    }

    #[test]
    fn empty_file_has_no_lines() {
        assert_eq!(longest_line(""), None);
        assert_eq!(format_result(None), "longestline-rs: none");
    }

    #[test]
    fn final_line_without_newline_counts_normally() {
        assert_eq!(
            longest_line("first\nfinal line"),
            Some(LongestLine {
                number: 2,
                length: 10,
                content: "final line".to_owned(),
            })
        );
    }

    #[test]
    fn counts_unicode_characters_instead_of_bytes() {
        assert_eq!(
            longest_line("é🙂a\nxyz"),
            Some(LongestLine {
                number: 1,
                length: 3,
                content: "é🙂a".to_owned(),
            })
        );
    }

    #[test]
    fn trailing_newline_does_not_create_an_extra_blank_line() {
        assert_eq!(
            longest_line("last line\n"),
            Some(LongestLine {
                number: 1,
                length: 9,
                content: "last line".to_owned(),
            })
        );
    }

    #[test]
    fn formats_a_result_as_line_number_length_and_content() {
        let result = LongestLine {
            number: 3,
            length: 5,
            content: "hello".to_owned(),
        };
        assert_eq!(format_result(Some(&result)), "3 5 hello");
    }
}
