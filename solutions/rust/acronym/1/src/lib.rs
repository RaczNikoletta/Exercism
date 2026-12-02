pub fn abbreviate(phrase: &str) -> String {
    phrase
        // Split on whitespace and hyphens (ignore other punctuation like apostrophes/underscores)
        .split(|c: char| c.is_whitespace() || c == '-')
        .flat_map(|word| {
            // Strip leading/trailing punctuation like underscores
            let clean_word = word.trim_matches(|c: char| !c.is_alphabetic());
            
            clean_word.chars().enumerate().filter_map(move |(i, c)| {
                if i == 0 {
                    // Always take the first letter of a word
                    Some(c.to_ascii_uppercase())
                } else if c.is_uppercase() {
                    // Only take internal uppercase letters if the previous char wasn't uppercase
                    // (handles "HyperText" -> HT, while keeping "GNU" -> G)
                    let prev = clean_word.chars().nth(i - 1).unwrap_or(' ');
                    if !prev.is_uppercase() {
                        Some(c)
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
        })
        .collect()
}