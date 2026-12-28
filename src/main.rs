fn main() {
    let mut string = String::from("MATMEX LUCHSHE VSEH");
    println!("{}", process(&mut string));
}

fn process(_text: &mut String) -> &str {
    let start = _text
        .char_indices()
        .find(|&(_, c)| !c.is_whitespace())
        .map(|(i, _)| i)
        .unwrap_or(_text.len());
    let end = _text[start..]
        .char_indices()
        .find(|&(_, c)| c.is_whitespace())
        .map(|(i, _)| start + i)
        .unwrap_or(_text.len());
    _text.push('!');
    &_text[start..end]
}

#[cfg(test)]
#[path = "../tests/unit/process.rs"]
mod process_tests;
