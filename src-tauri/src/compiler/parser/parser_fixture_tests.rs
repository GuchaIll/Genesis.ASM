use crate::compiler::lexer::lexer::Lexer;
use crate::compiler::parser::parser::parse;
use crate::compiler::semantic::resolver::resolve_program;

const FIXTURES: &str = include_str!("../../../tests/fixtures/parser/isa_short_snippets.asm");

#[test]
fn parser_and_resolver_match_fixture_expectations() {
    for (name, snippet) in fixture_cases(FIXTURES) {
        let mut lexer = Lexer::new();
        let tokens = lexer.tokenize(&snippet);

        let mut parse_result = parse(&tokens);
        let resolution = resolve_program(&mut parse_result.program);

        let mut all_errors = Vec::new();
        all_errors.extend(lexer.diagnostics.iter().map(|d| d.message.clone()));
        all_errors.extend(parse_result.errors.iter().map(|d| d.message.clone()));
        all_errors.extend(resolution.errors.iter().map(|d| d.message.clone()));

        if name.starts_with("malformed_") {
            assert!(
                !all_errors.is_empty(),
                "fixture case '{name}' was expected to fail but had no diagnostics"
            );
        } else {
            assert!(
                all_errors.is_empty(),
                "fixture case '{name}' was expected to succeed, got diagnostics: {:?}",
                all_errors
            );
        }
    }
}

fn fixture_cases(source: &str) -> Vec<(String, String)> {
    // A new case begins only at a line whose first non-whitespace text is "; CASE:".
    // (A naive substring split would also fire on prose that merely mentions the
    // marker, e.g. the header comment.)
    let mut cases: Vec<(String, String)> = Vec::new();
    let mut current: Option<(String, Vec<&str>)> = None;

    for line in source.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("; CASE:") {
            if let Some((name, body)) = current.take() {
                cases.push((name, format!("{}\n", body.join("\n"))));
            }
            current = Some((rest.trim().to_string(), Vec::new()));
        } else if let Some((_, body)) = current.as_mut() {
            body.push(line);
        }
    }

    if let Some((name, body)) = current.take() {
        cases.push((name, format!("{}\n", body.join("\n"))));
    }

    cases
}
