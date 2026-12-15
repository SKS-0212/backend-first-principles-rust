struct Score {
    team: String,
    runs: u32,
    wickets: u32,
}

fn parse_score(line: &str) -> Option<Score> {
    let mut parts = line.split(' ');
    let team = parts.next()?.to_string();
    let runs = parts.next()?.parse().ok()?;
    let wickets = parts.next()?.parse().ok()?;

    if parts.next().is_some() {
        return None;
    }

    Some(Score {
        team,
        runs,
        wickets,
    })
}

fn main() {
    for line in [
        "India 287 6",
        "India 287",
        "India many 6",
        "India 287 6 extra",
    ] {
        match parse_score(line) {
            Some(score) => println!("{} are {} for {}", score.team, score.runs, score.wickets),
            None => println!("can't parse {line:?}"),
        }
    }
}
