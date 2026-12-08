use std::{error::Error, fs};

fn main() {
    let (seed, start, length) = parse_input("input.txt").unwrap();
    println!("{}", day8::part1(&seed, start, length));
}

fn parse_input(filename: &str) -> Result<(String, usize, usize), Box<dyn Error>> {
    let content = fs::read_to_string(filename)?;
    let mut fields = Vec::new();

    for line in content.lines() {
        fields.push(
            line.split(": ")
                .skip(1)
                .next()
                .ok_or(format!("missing fields"))?,
        );
    }

    Ok((
        String::from(*fields.get(0).ok_or(format!("missing first field"))?),
        fields
            .get(1)
            .ok_or(format!("missing second field"))?
            .parse()?,
        fields
            .get(2)
            .ok_or(format!("missing third field"))?
            .parse()?,
    ))
}
