use std::fs;
use std::error::Error;
use std::env;

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config{
    pub fn build(
        mut args: impl Iterator<Item = String>,
    ) -> Result<Config, &'static str>{
        args.next(); // 跳过程序名
    let query = args.next() {
        Some(arg) => arg,
        None => return Err("Didn't get a query string"),
    };
    let file_path = args.next() {
        Some(arg) => arg,
        None => return Err("Didn't get a file path"),
    };
    
    let ignore_case = env::var("IGNORE_CASE").is_ok();
    Ok(Config{
        query,
        file_path,
        ignore_case,
        })
    }
}

pub fn run(config:Config) -> Result<(),Box<dyn Error>>{
    let contents = fs::read_to_string(config.file_path)
        .expect("Should have been able to read the file");
    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };
    for line in results{
        println!("With text:\n{line}");
    }

    Ok(())
}
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\n
Rust:
safe, fast, productive.\n
Pick three.
Duct tape.
\n";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\n
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(vec!["Rust:", "Trust me."],
        search_case_insensitive(query, contents));
    }
}
