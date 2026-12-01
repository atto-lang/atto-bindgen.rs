use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}

use std::collections::BTreeSet;
fn ty(s: &str) -> bool {
    matches!(s, "u32" | "i32" | "u64" | "i64")
}
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut out = String::from("unsafe extern \"C\" {\n");
    let mut names = BTreeSet::new();
    for (line, f) in rows(input) {
        let [name, args, result] = f.as_slice() else {
            return Err(format!("line {line}: invalid symbol record"));
        };
        let mut bytes = name.bytes();
        let ok = bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if !ok || !names.insert(*name) {
            return Err(format!("line {line}: invalid or repeated symbol"));
        }
        let params = if *args == "-" {
            vec![]
        } else {
            args.split(',').collect::<Vec<_>>()
        };
        if params.iter().any(|p| !ty(p)) || (*result != "void" && !ty(result)) {
            return Err(format!("line {line}: unsupported type"));
        }
        let signature = params
            .iter()
            .enumerate()
            .map(|(i, t)| format!("arg{i}: {t}"))
            .collect::<Vec<_>>()
            .join(", ");
        let returns = if *result == "void" {
            String::new()
        } else {
            format!(" -> {result}")
        };
        out.push_str(&format!(
            "    #[link_name = \"{name}\"]\n    pub fn wire_{name}({signature}){returns};\n"
        ));
    }
    out.push_str("}\n");
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(run(include_str!("../examples/input.txt"), &[]).unwrap(), "unsafe extern \"C\" {\n    #[link_name = \"counter_read\"]\n    pub fn wire_counter_read(arg0: u64) -> i64;\n    #[link_name = \"counter_reset\"]\n    pub fn wire_counter_reset();\n}\n");
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("symbol i32,void i64", &[]).is_err());
    }
}
