//! Pure, fail-fast status-panel reducer for pre-tokenized commands.
#[derive(Debug, PartialEq, Eq)]
enum PanelError<'a> {
    Underflow(usize),
    Full(usize),
    Unknown(usize, &'a str),
}

fn run_panel<'a>(tokens: &[&'a str]) -> Result<u8, PanelError<'a>> {
    let mut current = 0;
    for (index, &token) in tokens.iter().enumerate() {
        let pos = index + 1;
        match token {
            "inc" if current == 9 => return Err(PanelError::Full(pos)),
            "inc" => current += 1,
            "dec" if current == 0 => return Err(PanelError::Underflow(pos)),
            "dec" => current -= 1,
            "reset" => current = 0,
            _ => return Err(PanelError::Unknown(pos, token)),
        }
    }
    Ok(current)
}

fn report(result: Result<u8, PanelError<'_>>) -> String {
    match result {
        Ok(n) => format!("ok: {n}"),
        Err(PanelError::Underflow(pos)) => format!("error {pos}: underflow"),
        Err(PanelError::Full(pos)) => format!("error {pos}: full"),
        Err(PanelError::Unknown(pos, token)) => format!("error {pos}: unknown {token}"),
    }
}

fn main() {
    for tokens in [
        &["inc", "inc", "dec"][..],
        &["inc", "reset", "dec", "inc"],
        &["inc", "?", "reset"],
        &["inc"; 10],
    ] {
        println!("{}", report(run_panel(tokens)));
    }
}

#[cfg(test)]
mod checks {
    use super::*;

    #[test]
    fn empty_and_success() {
        assert_eq!(run_panel(&[]), Ok(0));
        assert_eq!(run_panel(&["inc", "inc", "dec"]), Ok(1));
    }

    #[test]
    fn underflow_stops_batch() {
        assert_eq!(run_panel(&["inc", "reset", "dec", "inc"]),
                   Err(PanelError::Underflow(3)));
    }

    #[test]
    fn unknown_stops_before_reset() {
        assert_eq!(run_panel(&["inc", "?", "reset"]),
                   Err(PanelError::Unknown(2, "?")));
    }

    #[test]
    fn capacity_and_reset() {
        assert_eq!(run_panel(&["inc"; 10]), Err(PanelError::Full(10)));
        let mut tokens = ["inc"; 10];
        tokens[9] = "reset";
        assert_eq!(run_panel(&tokens), Ok(0));
    }
}
